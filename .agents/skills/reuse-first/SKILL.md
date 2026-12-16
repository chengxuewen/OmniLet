---
name: reuse-first
description: "Borrow before build: prove the existing face cannot take it BEFORE writing any new mechanism (a task, a script verb, a wrapper, a generator, a config block). Four-step evidence chain — face inventory scan, NOTE reading, command-body verification, waiver declaration. Use when about to write a new X, or when a review finds a suspected duplicate. Methodology ported from the upstream charter; this file is the operational protocol here."
---

> **Ported** from the same-lineage upstream governance repo (`.refinfo/MediaServo`, MIT).
> Mechanism kept; product-specific content adapted to this repo. Where a command or a path
> below is generic, treat it as an example — the authority is this repo's own rules and
> `AGENTS.md` COMMANDS (`pixi run <task>`, `./omnilet.sh <task>`).

# Reuse-First — Borrow Before Build

> The question is never "can I build it" — it is "can the existing face take it". Answer that in the open, with receipts, before the first line lands.

## Trigger Conditions

- About to write any NEW mechanism: a CMake target/function, a script verb, a wrapper, a generator, a config block
- A review or the user asks "doesn't this already exist?" / "这不已经有了吗" <!-- c1:allow:trigger -->
- 用户说「复用优先 / 借先于造 / 别自造」 <!-- c1:allow:trigger -->

## Why — this workspace's own scars (every rule has a receipt)

| Scar | What happened | The step that closes it |
|---|---|---|
| an upstream case + an upstream convention | claimed "no infrastructure exists" after one directory-scoped grep; the 82 `polyorch_*` function inventory was never listed | Step 1: existence-claims need the inventory attached |
| an upstream case | one round, three traps: a display-only mount used as a build handle; a per-bin lane on a multi-bin crate (1 of 8 bins); hand-rolled cargo missing the face's an upstream case env bridge | Steps 2+3: read the NOTE, verify the COMMAND body |
| an upstream convention | the bindings callsite rode the shared AppTree choreography against the R6 NOTE → stillborn button (registered, never clickable) | Step 2 + first-click proof |
| deploy C+ round 2026-11-05 | a separate `-goods` helper target where one inline COMMAND sufficed (user: "ugly") — mechanism for mechanism's sake | Step 4: minimal form needs a waiver, not a new target |

## The Decision Ladder (charter §1.2)

1. **Supplier face** (PolyOrch cmake faces / this repo's `pixi` tasks and `scripts/` verbs) — parameterize and reuse
2. **Consumer-repo common layer** — share inside the repo
3. **Minimal self-build + waiver declaration** — last resort

Two-branch rule (charter §1.1): a supplier face already exists → **MUST use it, zero elasticity**. No abstraction exists yet → the 2nd occurrence may stay duplicated but must be registered; the 3rd forces abstraction and folds 1-2 back in (Rule of Three).

## The Four-Step Evidence Chain

Every step leaves evidence **in the conversation** — reading a file is not judging it; finding a candidate is not proving it fits (the agent-utils-reuse lesson).

### Step 1 — Face inventory scan

```bash
pixi task list | wc -l                                  # task surface
grep -n 'def run' scripts/*.py                          # generator faces
./omnilet.sh --help 2>/dev/null; pixi task list         # verbs
```

A failed search reports **"not found"** — never **"does not exist"**. The claim "no infrastructure exists" is admissible only with the inventory and the test-suite listing attached in the same message (an upstream case).

### Step 2 — NOTE reading

The selected shared face's header NOTE / design note must be read and quoted before riding it (an upstream convention — the R6 NOTE said "bindings does NOT ride this shape" and the callsite missed it). A CLI verb with the same semantics → **mirror its invocation shape** (the C+ fresh-goods leg mirrors `build host` cargo-for-cargo — that parity is what made it reviewable).

### Step 3 — Command-body verification

Reusing a target/handle only after its COMMAND body is verified — names lie:

```bash
grep -c cargo <build-tree>/CMakeFiles/<handle>.dir/build.make   # 0 = display-only shell (an upstream case)
grep -c '\[\[bin\]\]' <crate>/Cargo.toml                        # multi-bin crate: one lane builds 1 of N
```

### Step 4 — Waiver declaration (self-build only)

When the ladder truly bottoms out, the reply carries one line: **why no existing face takes it** + the reclaim path ("when X lands, fold this back"). Going off the paved road is allowed — silently is not.

## Closure — registered ≠ working

A newly registered button/target/verb is exercised once before the task is called done: full run `[100%]` and landed artifacts non-empty (an upstream convention — the bindings button was stillborn for weeks because nobody clicked it). Registration completes at first proof, not at first commit.

## Anti-Patterns

| Anti-pattern | Correct behavior |
|---|---|
| "I searched one directory, it doesn't exist" — then hand-writes a replacement | Inventory + test-suite listing attached, or say only "not found" |
| Picking a target by name shape (`-build` suffix) | Verify the COMMAND body in the generated build.make |
| Hand-rolling a cargo/env invocation next to a face that owns one | Mirror the face's own bridge (an upstream case) — copy from its generated build.make |
| New helper target where one inline COMMAND fits | Prefer the sequence-flat form; waiver + reclaim path if truly separate |
| Registering a face and moving on | First-click proof before "done" |

## Relations

- `think-before-act` — the approval gate (whether to act); this skill sits **before** it (build vs borrow)
- `source-driven-development` — external/upstream docs; this skill is the in-repo counterpart
- `code-simplification` / ponytail — post-hoc pruning; this skill is pre-hoc prevention
- **Normative source**: `docs/governance/reuse-first-consumer.md` (the charter itself was consumed into the consumer projection; no separate charter file exists -- audit Full#2 correction) · ledger `an upstream convention` · CI lint = conditional (graduates only after 2 more human-side misses)
- `mechanism-porting` — consumes this evidence chain when a ruled adoption needs the reuse check (added 2026-11-19 audit)

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "I searched one directory, it doesn't exist" | A failed search reports "not found", never "does not exist". Attach the inventory. |
| "The target name has `-build`, it must build" | Names lie. Read the COMMAND body in the generated build.make. |
| "A new helper target is cleaner" | An inline COMMAND is usually enough. A separate face needs a waiver line. |
| "Registering it is enough, it'll be exercised later" | Registered is not working. First proof before done. |
| "Two occurrences, time to abstract" | Once more and it's three. Two may stay duplicated if registered (Rule of Three). |

## Red Flags

- "No infrastructure exists" with no inventory attached.
- Riding a shared face without reading its NOTE.
- A new mechanism written where a `pixi` task or `scripts/` verb already does it.
- A registered face that was never once exercised end to end.
- A self-build with no waiver line naming why no existing face takes it.

## Verification (evidence)

- The Step 1 inventory output (task list count, `grep 'def run' scripts/*.py`) is in the reply.
- The NOTE of the reused face is quoted.
- The COMMAND body check output (`grep -c ...`) is shown.
- For a self-build: the one-line waiver with its reclaim path.
- First-run proof for any newly registered face.
