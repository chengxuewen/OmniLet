---
name: rust-testing
description: "Rust testing for this workspace: the RED-GREEN-REFACTOR cycle, module-level unit tests, Result and panic assertions, integration tests under tests/, async where the crate already uses it, hand-rolled test fixtures (this repo has no proptest/insta/rstest/mockall), and which of the four tiers a test belongs to. Use when writing Rust tests, deciding a test's shape, or reporting what a green run actually proves."
type: rust
notes: "the test shapes; rust-engineering names the commands, docs/contracts/test-matrix.md names the tier"
---

# Rust Testing (this workspace)

> `.agents/rules/rust/testing.md` cites this skill. The workspace has **no** third-party test crates
> — no `proptest`, `insta`, `rstest`, `mockall`, `criterion` in `Cargo.lock`. Every pattern here is
> built on `std` and what is already in the lock. Adding a test crate is a dependency decision that
> goes through `gate-cargo-deny`, not a reflex.

## When to use

- Writing a test for new Rust behaviour — start here before writing the assertion.
- A bug fix that needs a regression guard.
- Deciding a test's tier: is this unit, integration, end-to-end, or manual?
- Reporting a green run and needing to say honestly what it proves.

## The cycle

1. **RED**: write the test, run it, watch it fail **for the right reason**. A test that fails because
   it does not compile has not proven anything yet.
2. **GREEN**: the minimal implementation that passes. Not the general one.
3. **REFACTOR**: clean up under the gates (`clippy -D warnings`, `test`). Behaviour does not move.

## Unit tests (module level)

Live in the same file, in a `#[cfg(test)] mod tests` block, with `use super::*;`.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_well_signed_package_verifies() {
        let (dir, key, _) = signed_package(&[("index.html", b"<b>hi</b>")]);
        assert!(verify_with_key(dir.path(), &key).is_ok());
    }
}
```

**Test names are sentences about behaviour**, not about the function: `a_tampered_file_is_refused`,
not `test_verify_2`. The workspace does the former — read any existing test module and match it.

## Fixtures without tempfile

There is no `tempfile` crate here. The established shape is a tiny hand-rolled temp dir with `Drop`
cleanup (see `crates/omnilet-container/src/verify.rs`):

```rust
mod tempdir {
    use std::path::{Path, PathBuf};
    pub struct TempDir(PathBuf);
    impl TempDir {
        pub fn new() -> Self {
            let base = std::env::temp_dir();
            let n = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
            let p = base.join(format!("omnilet-verify-{n}"));
            std::fs::create_dir_all(&p).unwrap();
            TempDir(p)
        }
        pub fn path(&self) -> &Path { &self.0 }
    }
    impl Drop for TempDir {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }
}
```

Copy that shape; do not add a dependency for it.

## Asserting on Results and panics

```rust
// a Result: assert on the error content, not just is_err()
let err = verify_with_key(dir.path(), &other).unwrap_err();
assert!(err.contains("signature"), "{err}");

// a panic: name the message
let result = std::panic::catch_unwind(|| parse_schema(b"{}"));
assert!(result.is_err());
```

An `assert!(x.is_err())` with no message inspection passes when the *wrong* error is returned. This
workspace's verify tests assert on the error text for exactly that reason.

## Integration tests

Under `crates/<crate>/tests/*.rs`, importing the crate as an external consumer would. Use them when
the unit is the crate's public surface, not an internal function. The container's `--dir` behaviour
and the browser tier are integration-shaped; `crates/omnilet-channel/Cargo.toml` is the one crate
with a `[dev-dependencies]` block today — check it before adding another.

## Async

Only where the crate already has a runtime. None of the contract crates does today. Do not add
`tokio` to prove one test; use a blocking harness.

## Determinism (this repo's hard rule)

- **No assertions on `HashMap`/`HashSet` iteration order.** Green in one run, red in a full sweep.
  Assert on counts and contents, never order. Re-run a flaky-suspect test ~5x before committing.
- Time-based tests: inject the clock or assert on a bound, never on "it took exactly N ms".
- File-system tests: unique temp dirs (the fixture above), never a shared path.

## Which tier does this test belong to?

`docs/contracts/test-matrix.md` is the authority (D6). Read it; do not guess. The four tiers:

| Tier | Runs | What it proves |
|------|------|----------------|
| T1 unit | every commit | a function behaves |
| T2 integration | every PR | crates compose |
| T3 end-to-end | pre-release | the real path works |
| T4 real-device / manual | manual, pre-release | a human saw it work |

Plus three release red-lines (any red = no release). A test that needs CEF booted is not a T1 unit
test wearing a disguise — put it where the matrix says.

## Reporting honestly

- **Name the tier.** "235 compiler tests pass" is T1. "the container loaded a signed package and
  printed `probe=OK`" is T3. They are not interchangeable.
- **A green unit suite says nothing about an interaction or a visual surface.** If no automated test
  covers it, report it as **not verified** — never let green unit tests imply coverage they do not
  have (PIT-5: jsdom-green is not device-green).
- **A gate that greps must be proven to bite.** Run a new check once against a known-positive sample;
  a pattern that never matches is a permanently green false gate.

## Commands

```bash
pixi run cargo test --workspace                    # the tier-1 floor
pixi run cargo test -p omnilet-container           # one crate
pixi run cargo test -p omnilet-container verify    # one module by name
pixi run cargo clippy --workspace --all-targets -- -D warnings
```

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "The test passes locally, it's fine" | Run it 5x if it touches a map/set or time. Order-dependent tests pass once and red in CI. |
| "I'll write the test after the implementation" | Then you cannot watch it fail for the right reason, and you do not know it tests anything. RED first. |
| "`assert!(result.is_err())` is enough" | It passes on the wrong error. Assert the message. |
| "It works in jsdom/browser, so it works" | Different globals. A leaner runtime needs its own leg (PIT-5). |
| "I'll add `tempfile`/`proptest` for this one test" | A dependency is a decision. The hand-rolled shape above already exists in the repo. |
| "Green unit tests mean the feature works" | They mean the units work. Name the tier; label the unverified surface. |

## Red Flags

- A test asserting on `HashMap`/`HashSet` order.
- A new test crate in `Cargo.toml` with no `gate-cargo-deny` run.
- `#[ignore]` added to make a sweep green.
- A "test" that only asserts `is_ok()` / `is_err()` with no message check on an error path.
- A green report that does not name the tier.
- A visual or interaction surface claimed covered by unit tests.

## Verification (evidence)

- `pixi run cargo test --workspace` output, quoted, with the pass count per crate.
- The new test observed RED before GREEN (state what the failure said).
- For a flaky-suspect test: the 5-run result.
- The tier named explicitly in the report.

## Relations

| Skill | Boundary |
|-------|----------|
| `rust-engineering` | the workspace gates and commands; this skill is the test shape |
| `rust-patterns` | the code shape being tested |
| `test-driven-development` | the project-wide RED-GREEN-REFACTOR discipline; this skill is its Rust face |
| `test-harness` | generates skeletons from specs; this skill writes the assertions |
| `debugging-and-error-recovery` | when a test fails and the cause is not obvious |
