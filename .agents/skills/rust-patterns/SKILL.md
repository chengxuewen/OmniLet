---
name: rust-patterns
description: "Idiomatic Rust for this workspace: ownership and borrowing, error handling with thiserror/anyhow, enums vs trait objects, the newtype and builder patterns, iterator style, concurrency at the contract boundary, and what makes an unsafe block acceptable. Use when writing or reviewing Rust and the question is how the code should be shaped, not which gate it must pass."
type: rust
notes: "the knowledge layer; rust-engineering is the workflow over it"
---

# Rust Patterns (this workspace)

> `.agents/rules/rust/*.md` cites this skill from three places (`coding-style.md`, `security.md`,
> `patterns.md`). This is the idioms layer; `rust-engineering` is the gate workflow that runs over
> it. Where the two overlap, the rule file wins — it loads every turn, this does not.

## When to use

- Writing new Rust and the shape of the code is the open question.
- Reviewing a diff and deciding whether a construct is idiomatic or merely compiles.
- A borrow-checker fight where the fix is a data-model change, not a `clone()`.
- Deciding between `enum` and `trait`, `&str` and `String`, `Result` and panic.

## Ownership and borrowing

- **Borrow by default.** `&T` / `&str` / `&[T]` in parameters; take ownership only to store or
  consume.
- **Never `clone()` to silence the borrow checker.** A clone that exists because the borrow checker
  said so is hiding a design problem. Find out what owns the data; usually a signature or a struct
  boundary is wrong.

```rust
// GOOD — borrows when ownership is not needed
fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

// GOOD — takes ownership in a constructor via Into
fn new(name: impl Into<String>) -> Self {
    Self { name: name.into() }
}

// BAD — takes String when &str suffices
fn word_count_bad(text: String) -> usize {
    text.split_whitespace().count()
}
```

- **`Cow<'_, T>` when a function may or may not need to allocate** — return borrowed on the common
  path, owned only when a change is required.

## Error handling

- **`Result` and `?`, never `unwrap()` in production code.** Reserve `unwrap()` / `expect()` for
  tests and states the type system cannot express but the code guarantees.
- **Libraries: `thiserror`.** Typed errors a caller can match on.
- **Applications: `anyhow` with `Context`.** A message that names the operation and the input.

```rust
#[derive(Debug, thiserror::Error)]
pub enum VerifyError {
    #[error("no manifest.sig (offline package must carry one; D30)")]
    MissingSignature,
    #[error("hash mismatch for {path} (tampered package)")]
    HashMismatch { path: String },
}

// application side
let content = std::fs::read_to_string(path)
    .with_context(|| format!("failed to read {path}"))?;
```

- An error message a user reads must name **what** failed and **why it matters**. "invalid input"
  is a bug report waiting to happen; "unsupported schemaVersion: 2 (D8-1)" is a fix waiting to happen.
- **Do not retry what is not transient.** `cargo check` failing is not a network hiccup; retrying
  it just hides the cause. Build-tool failures are never wrapped in retry logic here.

## Enums vs traits

- **Model states as enums.** A `struct` with `is_loading: bool, is_error: bool, data: Option<T>`
  permits states that cannot exist; an enum makes them unrepresentable.
- **Exhaustive matching — no catch-all `_ =>` for business logic.** A `_` arm on a domain enum
  silently swallows the next variant someone adds.
- **Traits for behaviour, enums for data.** When the set of implementors is closed and known, an
  enum is simpler and cheaper. The `WebViewBackend` trait is the studied exception: its implementors
  are open (cef today, wry for win/mac) and its surface is deliberately frozen at ten methods
  (D12-add4).

```rust
// Trait objects when dispatch is genuinely dynamic
let backends: Vec<Box<dyn WebViewBackend>> = vec![Box::new(cef), Box::new(wry)];
```

## Type safety

- **Newtype for meaning.** `struct AppId(String)` and `struct KeyId(String)` cannot be swapped by
  accident; two `String`s can.
- **Builder for complex construction** — but only when there are more than ~4 fields. A 3-field
  struct takes a literal.
- **Accept generics, return concrete.** `impl AsRef<Path>` in, `Result<Manifest, Error>` out.

## Iterators over loops

Prefer a declarative chain for a transformation; keep the loop for complex control flow with early
returns.

```rust
let hashes: Vec<String> = manifest.files.iter()
    .map(|f| format!("sha256:{}", hex(&f.hash)))
    .collect();
```

## Concurrency

- **`Arc<Mutex<T>>` for shared mutable state**, `mpsc` channels for message passing. Pick one per
  boundary and state which in a comment.
- **The pump model is this repo's contract.** `WebViewBackend` carries two pump slots (D19) because
  CEF's message loop must be driven from the thread that owns it. Concurrency at that boundary is
  not a free choice — it is the frozen shape.
- Async: only where the crate already uses it. Do not introduce a runtime into a crate that has
  none.

## Unsafe

**Acceptable** when the safety argument is short enough to write in one comment:

```rust
// SAFETY: `ptr` came from `Box::into_raw` in this module and is only freed here, once.
let boxed = unsafe { Box::from_raw(ptr) };
```

**Not acceptable** to silence a lint, to skip a bounds check "for speed" with no measurement, or to
call a vendored binding whose signature was not read this session (`#22`). Every `unsafe` block in
this repo needs its `// SAFETY:` line, and `rust-engineering` treats a missing one as a red flag.

## Modules and visibility

- **Organize by domain, not by type** (`auth/`, not `models/` + `handlers/`).
- **Private by default, `pub(crate)` for internal sharing, `pub` only for the crate's real API.**
- Re-export the intended public surface from `lib.rs`.

## Anti-patterns

| Anti-pattern | Cost |
|--------------|------|
| `clone()` to satisfy the borrow checker | hides an ownership bug; grows with the data |
| `unwrap()` in a path a user can reach | turns a recoverable error into a panic |
| catch-all `_ =>` on a domain enum | the next variant compiles and is silently ignored |
| `#[allow(...)]` with no justification | the lint was right and is now off |
| `struct` with boolean state flags | impossible states become representable |
| `String` where `&str` would do | needless allocation at every call site |
| a new runtime or a new test crate for one test | dependency cost with no measured benefit |

## Verification

- `grep -rn "unwrap()" --include="*.rs" crates/ | grep -v test` returns only justified hits.
- `pixi run cargo clippy --workspace --all-targets -- -D warnings` is clean.
- Every `unsafe` block has a `// SAFETY:` line: `grep -rn "unsafe" crates/` and read each one.

## Relations

| Skill | Boundary |
|-------|----------|
| `rust-engineering` | the gate workflow and the workspace facts; this skill is the shaping knowledge |
| `rust-testing` | how to prove the pattern behaves |
| `code-simplification` | when the idiom in place is already too clever |
| `api-interface-design` | when the shape is a public trait or protocol, not an internal type |
