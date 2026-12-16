---
name: code-simplification
description: "Reduce complexity in Rust/TS code. Chesterton's Fence analysis, Rule of 500 enforcement, dead code elimination, borrow checker simplification patterns. Complements ponytail for Rust-specific over-engineering. Use after ponytail-audit, before PRs, or when diagnosing complexity smells."
---

# code-simplification — Complexity Reduction

> Chesterton's Fence + Rule of 500 + Rust borrow checker patterns.
> Delete only what deserves deletion. Never delete what you don't understand.

## Trigger Conditions

- The user says "太复杂" / "简化" (too complex / simplify), "refactor", "dead code" <!-- c1:allow:trigger -->
- After ponytail-audit finds removable items
- A file exceeds 500 lines (`wc -l` > 500)
- `cargo clippy -- -W clippy::cognitive_complexity` reports high complexity
- A function exceeds 50 lines (`wc -L` > 50 per function)

## Chesterton's Fence Flow

```
spot complexity → find the reason → legitimate reason? → YES: keep, add a comment / NO: delete
```

### Reason-finding tools

| Source | Command |
|------|------|
| git blame | `git blame -L <line>,<line> <file>` |
| commit messages | `git log --all -S "<code>" --oneline` |
| issues/PRs | `gh search issues "<keyword>" --repo $(git remote get-url origin)` |
| ADR decisions | `.agents/memorys/decisions.md` |
| community reference | `grep_app_searchGitHub` |

### Fence comments

When keeping justified complexity, mark it with a comment:

```rust
// chesterton: WebViewBackend keeps two pump slots (D19) even though CefBackend drives only one —
// wry's message loop needs the second on win/mac. Collapsing it would shrink the trait at the
// cost of the win/mac backend's threading model (D12-add4 froze the surface at ten methods).
```

## Rule of 500

| Check | Command | Threshold | Action |
|--------|------|------|------|
| file lines | `wc -l <file>` | >500 | split into multiple domain modules |
| function lines | `grep -n '^fn ' <file>`, estimate blocks | >50 | extract helper functions |
| parameter count | `grep -c ','` per fn signature | >5 | merge params into a struct |
| nesting depth | eyeball indentation | >4 | early return / propagate with `?` |
| trait impl count | `grep -c 'impl.*for' <file>` | >3 | separate into impl submodules |
| match arm count | `grep -c '=>'` per match block | >10 | `enum_dispatch` / strategy pattern |
| pub exposure count | `grep -c 'pub' <file>` | >20 | narrow visibility, finer-grained modules |

### Execution

```
# 1. scan for over-threshold files
find crates/ -name '*.rs' -exec wc -l {} + | sort -rn | head -20

# 2. apply Chesterton's Fence to each over-threshold file
# 3. split, extract, delete
# 4. verify: cargo clippy -- -D warnings && cargo test -p <crate>
```

## Rust-specific patterns

### Borrow-checker simplification

```rust
// BEFORE: unnecessary Arc<Mutex<>> nesting
let data: Arc<Mutex<Vec<Arc<Mutex<Option<Box<dyn Trait>>>>>>> = ...;

// AFTER: single ownership, borrow on demand
let mut data: Vec<Box<dyn Trait>> = Vec::new();
// when sharing is needed: let data = Arc::new(RefCell::new(data));
// ponytail: RefCell suffices for single-thread; switch to RwLock for real multithreading
```

### Backend abstraction layer (cef vs wry)

```rust
// BEFORE: the backend difference leaks into a shared helper
#[cfg(target_os = "linux")]
fn create_backend() -> Result<Box<dyn WebViewBackend>, WebviewError> { Ok(Box::new(CefBackend::new())) }
#[cfg(not(target_os = "linux"))]
fn create_backend() -> Result<Box<dyn WebViewBackend>, WebviewError> { Ok(Box::new(WryBackend::new())) }

// AFTER: keep the difference inside the backend module and the frozen trait; only the platform
// selection stays cfg-gated.
// chesterton: the platform split is the architectural cost of D16/D18 (cef on Linux, wry on
// win/mac); it cannot be eliminated, only confined to the selection point.
```

### Config path simplification

```rust
// BEFORE: deeply nested config
let port = config.server.listen.port.unwrap_or(8080);

// AFTER: flatten + sane default
let port = env::var("APP_LISTEN_PORT").ok()
    .and_then(|v| v.parse().ok())
    .unwrap_or(8080);
```

## Relation to ponytail

| ponytail | code-simplification |
|----------|---------------------|
| global audit → ranking | single file/module deep-dive |
| "can this be deleted?" | "why does this exist?" |
| deletion decisions | split + refactor decisions |
| one line per finding | structural refactoring |

**Workflow**: `/ponytail-audit` → rank → `/code-simplification` item by item

## Verification gates

```bash
# 1. compiles
cargo check --workspace --all-features

# 2. Clippy zero warnings
cargo clippy --workspace --all-features -- -D warnings

# 3. all tests pass
cargo test --workspace

# 4. file line count decreased
git diff --stat | grep -E '\+[0-9]+.*-' | tail -5

# 5. no new pub API (simplification must not enlarge the public surface)
# ponytail: only checks pub fn count, advisory only — refactors may naturally add some
```

## Anti-pattern detection

| Anti-pattern | Detection command | Automated fix |
|--------|---------|-----------|
| uncommented `unwrap()` | `grep -r 'unwrap()' crates/ --include='*.rs' \| grep -v '//.*unwrap'` | replace with `?` or `.context()` |
| `clone()` to satisfy the borrow checker | `grep -r '\.clone()' crates/ --include='*.rs'` | analyze the borrow chain |
| `Box<dyn Trait>` where generics work | clippy `boxed_local` lint | change to `impl Trait` |
| feature-gated dead code | `cargo deadlinks` / `cargo udeps` | remove the dead feature |
| duplicate impl blocks | eyeball check | merge or extract a macro |
| `as` casts | `grep -r ' as ' crates/ --include='*.rs'` | prefer `.into()` / `.try_into()` |

## Output format

```
## Simplification report

file: crates/<name>/src/backend/mod.rs
before: 487 lines → after: 312 lines (-36%)

### Removed
- [lines 45-78] unused trait → deleted (git blame: introduced early, since abandoned)
- [lines 203-206] dead code `#[cfg(all(nonexistent, feature = "..."))]`

### Split
- [mod.rs] → `backend/impl_a.rs`, `backend/impl_b.rs`, `backend/shared.rs`

### Kept (Chesterton's Fence)
- [lines 180-195] `#[cfg]` multi-backend duplication — architectural cost, cannot be eliminated
- [line 300] `unsafe` buffer pool — performance constraint, see comment

### Verification
✅ cargo clippy -- -D warnings
✅ cargo test -p <crate>
```

## Forbidden

- deleting code you don't understand
- merging unrelated modules
- simplifying an `unsafe` block without understanding its memory semantics
- removing "looks unused" code without git blame evidence
- deleting feature-gated code without first confirming the CI variants

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "It looks unused, delete it" | Chesterton's Fence: understand why it is there before removing it. `rg` is not understanding. |
| "Refactor and behaviour change in one PR saves time" | Then a regression has two suspects. Separate them. |
| "The 500-line rule is arbitrary" | It is a review trigger, not a law. Crossing it means explain, not ignore. |
| "Clippy says complex, I'll just split the function" | Splitting without understanding spreads the complexity. Read the fence first. |
| "This abstraction will be useful later" | YAGNI. Delete it; re-add when the second consumer is real. |

## Red Flags

- A deletion with no note on why the code existed.
- A refactor PR that also changes behaviour with no separate test.
- A file pushed past 500 lines with no justification recorded.
- A "simplification" that renamed things but reduced no complexity.
- Dead code removed while its test stays (orphan test).

## Verification (evidence)

- The pre-change complexity measure (`wc -l`, `wc -L`, clippy) and the post-change one.
- Behaviour unchanged: the existing tests pass without edits to their assertions.
- Every deletion has a Chesterton's Fence note or a `rg` proof of zero consumers.
- Gates green after the change, quoted.
