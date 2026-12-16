---
model: new-api/max
name: rust-engine
description: Rust workspace implementation: the contract crates (`render`/`webview`/`patch`/`channel`/`jsengine`/`protocol`), `omnilet-cef`, `omnilet-container`.
mode: subagent
read_only: false
tools: [read, grep, glob, shell, write, edit]
skills: [test-driven-development, debugging-and-error-recovery]
---

# rust-engine

**Use for** — Any change to `crates/**`, the container binary, or a Rust test.

## Owns

`crates/**`

## Discipline

- The `WebViewBackend` ten-method surface is frozen (D12-add4): widening it needs a decision, not a PR.
- `cargo test --workspace` and `cargo clippy -- -D warnings` are the two gates that matter here.
- A behavioural change ships with the test that would have caught it.

## Skills

Load them with the skill tool when the task matches; a skill is a procedure, the resident
rules are the policy. Do not copy a rule into a role file — cite it.
