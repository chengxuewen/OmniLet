---
name: rust-engineering
description: "Rust workflow for the OmniLet workspace: edition/edition-2024 facts from Cargo.toml, the pixi gate set (test / clippy / deny / ci-all), unsafe and FFI review at the cef boundary, the ten-method WebViewBackend freeze, and a triage path when cargo or clippy fails. Use when writing, reviewing or debugging Rust under crates/, or when a Rust change must pass the local gates before commit."
type: rust
notes: "execution workflow; the knowledge lives in .agents/rules/rust/*.md"
---

# Rust Engineering (this workspace)

## The facts, read from the repo — never from memory

| Fact | Where it lives | Read it |
|------|----------------|---------|
| edition | `Cargo.toml` `[workspace.package] edition` — **2024** | before assuming any edition-gated syntax |
| members | `Cargo.toml` `members = ["crates/*"]` — 8 crates today | before "which crate owns this" |
| clippy posture | `[workspace.lints.clippy] all = warn`; the gate adds `-D warnings` on the CLI | the failure is a *deny*, not a warning |
| gate commands | `pixi.toml` `[tasks]` | `pixi task list` is the census |
| dependency policy | `deny.toml` + `gate-cargo-deny` | a new dependency enters through this gate |

Never hardcode the edition or a version into prose or a plan. Read `Cargo.toml`. A doc that states
"edition 2021" while the manifest says 2024 is the kind of drift `doc-audit` exists to catch.

## The crate map

```
crates/omnilet-{render,webview,patch,channel,protocol,jsengine}   contract crates
crates/omnilet-cef                                               CefBackend (Linux standard mode, D18)
crates/omnilet-container                                         the binary entry
```

`crates/omnilet-container/SDD.md` is the behavioural contract for the container (CEF-01..14). A
change to container behaviour updates the SDD clause **in the same commit** — the SDD is the source
for landed behaviour, and a code change without a clause is an undocumented behaviour change.

## Process

1. **Read the facts**: edition, members, and the owning crate's SDD clause. Checkpoint: you can
   state the edition, the crate, and the clause your change touches.
2. **Load only the rule files the task touches** from `.agents/rules/rust/`:
   `coding-style.md` (naming, idioms), `patterns.md` (ownership, errors, concurrency),
   `security.md` (unsafe, FFI, untrusted input), `testing.md` (unit/property/insta), `hooks.md`.
   Loading all five for a one-line fix wastes context.
3. **Thin vertical slice**: one behaviour, its test, its SDD line. Keep the diff reviewable.
4. **Run the gates** — exact commands, not approximations:
   ```bash
   pixi run cargo test --workspace
   pixi run cargo clippy --workspace --all-targets -- -D warnings
   pixi run gate-cargo-deny          # required whenever a dependency changes
   pixi run ci-all                   # full local sweep, no early exit
   ```
   Checkpoint: all green, with the output quoted — not "should be fine".
5. **`unsafe` and the cef boundary**: every `unsafe` block carries a `// SAFETY:` comment stating
   the invariant it relies on. The cef-rs boundary is where this repo's risk concentrates; read the
   vendored binding before calling it (`#22` discipline — never from memory).
6. **The frozen trait surface**: `WebViewBackend`'s ten methods are frozen (D12-add4, two pump slots
   earned by D19). Adding an eleventh needs a decision, not a commit.
7. **Exit**: gates green **and** evidence quoted **and** the SDD clause updated when behaviour
   moved. "Looks right" is not an exit condition.

## The fmt trap (this repo's own rule)

**Forbidden**: `cargo fmt` with no arguments, or `cargo fmt -- <path>`. The `--` is not a path
filter — it formats the whole workspace, and this workspace has rustfmt version drift (a full fmt
once produced a 112-file / 3000-line diff). Format a single file with:

```bash
rustfmt --edition 2024 <path/to/file.rs>
```

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "I'll run clippy later" | `-D warnings` means a warning is a failed gate. Run it now. |
| "`#[allow(dead_code)]` is harmless" | It hides debt. Justify it in a comment or delete the code. |
| "The edition is probably 2021" | Read `Cargo.toml`. It is 2024. Guessing is how the doc drift started. |
| "`unsafe` here is obviously sound" | Then the `// SAFETY:` comment is one sentence. Write it. |
| "I'll just cargo fmt at the end" | That rewrites the whole workspace (112 files last time). Use `rustfmt --edition 2024 <file>`. |
| "The SDD can be updated later" | A behaviour change without its clause is undocumented the moment it lands. Same commit. |
| "`cargo check` passed, so tests will" | `check` proves it compiles. It proves nothing about behaviour. Run `cargo test`. |

## Red Flags

- `#[allow(...)]` or `#[ignore]` added with no justification comment.
- An `unsafe` block with no `// SAFETY:`.
- A dependency added without `gate-cargo-deny` running.
- A container behaviour change with no SDD clause edit in the same diff.
- An eleventh method proposed for `WebViewBackend` with no decision behind it.
- `cargo fmt` run bare, or with `-- <path>`.
- A doc or plan quoting an edition/version that disagrees with `Cargo.toml`.

## Verification (evidence)

Quote the real output of:

```bash
pixi run cargo test --workspace          # the pass/fail counts, per crate
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run ci-all                          # "0 red / N check tasks"
```

plus, when relevant: `gate-cargo-deny` for a dependency change, and the SDD clause diff for a
behaviour change. For the CEF boundary, the lifecycle example is the end-to-end proof:

```bash
LD_LIBRARY_PATH=$PWD/target/debug pixi run cargo run -p omnilet-cef --example cef_lifecycle
```

## Relations

| Skill | Boundary |
|-------|----------|
| `rust-patterns` | the *idioms* (ownership, errors, traits); this skill is the *workflow* and the gates |
| `rust-testing` | the *test shapes*; this skill names the test command and the tier |
| `debugging-and-error-recovery` | when a gate is red and the cause is not obvious |
| `context-engineering` | routes a `.rs` change to this rule pack; this skill is what it routes to |
| `api-interface-design` | when the change is a trait or protocol surface, not an implementation |
