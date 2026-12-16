# PROJECT KNOWLEDGE BASE

**Generated:** 2026-12-14 | **Branch:** master (bootstrap f19490b; the commit id is deliberately not cited — a hash cannot be correct in the same commit that writes it)

## OVERVIEW

OmniLet（万应）— multi-end light-app container platform ("compile-time multi-end + runtime container"). **Scaffolded and slicing**: Rust workspace under `crates/` (contract crates + omnilet-cef/omnilet-container live), CEF-Backend Linux standard-mode slices T1-T11 green (pixel-proved offline serving + PolyOrch lane), compile-slice1 done-slice1 (compiler, 235 tests; human-review tier pending), agent toolchain + PolyOrch assembly in place. Stacks all decided: engine/container = **Rust dual-mode** (D3, Linux standard = CefBackend per D16/D18), compile-side = table-driven compiler (D5), console = TS full-stack (D6), build = PolyOrch submodule (D7). Next: the open post-plan slices (binary-envelope perf / winmac-wry / HMI-Renderer consumer) or compile-slice2 candidates.

## STRUCTURE

```
OmniLet/
├── AGENTS.md          # this file
├── SKILL.md           # skills registry: 44 project skills + global plugins + rules/memory division
├── LICENSE-MIT        # dual license (MIT OR Apache-2.0, Open Core per architecture invariant ⑥)
├── LICENSE-APACHE     # ←
├── CMakeLists.txt     # assembly layer: PolyOrch orchestration skeleton (D7)
├── cmake/             # OmniLetPolyOrch.cmake (sentinel + scaffold wiring placeholders)
├── PolyOrch/          # build orchestrator (git submodule gitee @dc80a3e v0.7.3, D7; rust+node faces wire at scaffold)
├── pixi.toml + pixi.lock      # D11 environment single-source (rust+node+pnpm, locked)
├── Cargo.toml + Cargo.lock    # rust workspace (members under crates/)
├── clippy.toml + deny.toml    # lint + dependency-policy config (T9.1; gate-cargo-deny reads deny.toml)
├── package.json + pnpm-workspace.yaml + pnpm-lock.yaml + tsconfig.base.json   # TS monorepo root (workspaces over compiler/runtime/packages/console)
├── omnilet.sh + omnilet.bat   # single front door, pass-through to pixi (Linux + Windows)
├── CONSTRAINTS.md             # what "done" means: anti-gaming rules + generated gate list (source: pixi.toml)
├── crates/                    # 8 crates: contract (render/webview/patch/channel/protocol/jsengine) + omnilet-cef (CefBackend, cage.rs inside) + omnilet-container (bin)
├── examples/demo-app/         # offline-package sample (manifest.json + index.html)
├── compiler/                  # TS compile-side: table-driven compiler (web/wechat rules, runtime), CLI src/cli.ts, golden + browser tests (compile-slice1)
├── runtime/                   # TS runtime cell — stub today (package.json + smoke test)
├── packages/                  # TS shared packages: rule-schema (manifest/app/sig schemas + capabilities.json) + keys (TEST-ONLY dev-1 signing keypair, D30)
├── console/                   # TS console cell — stub today (package.json + smoke test); console UI slice not open
├── docs/              # ALL project knowledge lives here (see docs/AGENTS.md); English-only since D33
│   ├── README.md              # section guide (which section holds what)
│   ├── whitepaper.md          # product definition v1.0.1 (English-only since D33)
│   ├── tech-whitepaper.md     # engine tech V4.0.1 (Rust dual-mode, engine matrix, flavor-split metrics, D3+D5)
│   ├── architecture.md        # design baseline v0.2: 6 invariants; §⑦ stack table COMPLETE (D3/D5/D6)
│   ├── contracts/             # dsl-spec.md, devtools-spec.md, test-matrix.md (4-tier pyramid + 3 red-lines)
│   ├── acceptance/            # mvp-checklist.md — 21 entries (B0) + 7 exclusions, v1.0
│   ├── modules/               # README.md index into implemented module docs (container SDD, compiler README)
│   ├── governance/            # governance-surfaces.md — agent-governance surface map (D25)
│   ├── plans/                 # one directory per round; index = plans/README.md (D28)
│   └── reference/             # 17 competitor profiles (English translations, snapshot 2026-10-16) + README
├── .agents/           # agent toolchain: memory/rules/skills (see .agents/AGENTS.md)
├── .githooks/         # commit-msg + pre-commit gate (installed by pixi run hooks-install)
├── .github/           # workflows/ci.yml (CI mirror of the local gate chain)
├── .opencode/         # opencode config + MCP bridge scripts + LSP wrappers
├── .omo/              # omo.jsonc only
└── .refinfo/          # (gitignored) predecessor projects' full archives, read-only
```

## WHERE TO LOOK

| Task | Location | Notes |
|------|----------|-------|
| "What is this product?" | `docs/whitepaper.md` | product definition v1.0.1, English-only (D33); content edits only via a new decision |
| Engine/JS-engine/render decisions | `docs/tech-whitepaper.md` | D3 authoritative |
| Architecture invariants | `docs/architecture.md` §invariants | outrank every diagram; amend only via explicit decision |
| Competitor / prior art | `docs/reference/README.md` index | each file: snapshot-dated, UNCERTAIN-marked |
| Current phase / next step | `.agents/memorys/status.md` | loaded every turn |
| Test/release gates | `docs/contracts/test-matrix.md` | 4 tiers + red-lines R1/R2/R3 (D6) |
| MVP done-definition | `docs/acceptance/mvp-checklist.md` | 21 acceptance + 7 exclusions; entry change = new decision |
| DSL contract (template/units/negative list) | `docs/contracts/dsl-spec.md` | skeleton at scaffold; grows with compiler slices |
| Dev shell (B0) spec | `docs/contracts/devtools-spec.md` | winit+wry+wgpu shell; automator driver contract |
| Past decisions | `.agents/memorys/decisions.md` | append-only, D1-D31 (D1-D5 archived; D24 = machine anchors bind to ids, never to doc wording) |
| CEF runtime contracts (boot/serving/OSR/cage) | `crates/omnilet-container/SDD.md` | CEF-01..14; single source for landed behavior |
| Plan status (every round) | `docs/plans/README.md` | the index is the authority: one row per round, state judged by header not checkboxes (D28) |
| Last delivered plan (docs English-only) | `docs/plans/_archive/docs-english-restructure/PLAN.md` | ✅ 2026-12-15: docs English-only, reference-repo tree, exemptions retired empty, fresh clone green |
| Archived plans | `docs/plans/_archive/` | 7 closed rounds (6 delivered, 1 superseded); each carries a `PLAN.md` header with the outcome |
| Pitfalls | `.agents/memorys/pitfalls.md` + `rules/common/edit-safety.md` | append-only / live rules |

## CONVENTIONS (this project only)

- **Docs are the product right now**: any substantive doc change must be reflected in `.agents/memorys/status.md` the same turn (C9).
- **Decision numbering**: D{n} sequential in `decisions.md`; user rulings D1-D3/D5-D8/D11-D18, research-artifact logs D4/D19. Stack decisions CLOSED; slice findings go to SDD/PIT, new rulings only for real forks (e.g. T7 injection leg).
- **No stack assumptions without measurement**: opencode.json loads rust LSP/rules (correct per D3); cef-rs API signatures are read from vendored bindings before use (#22 discipline, never from memory).
- **Reference profiles**: numbers must be same-day measured; unverifiable claims get `*UNCERTAIN*` markers; every 借鉴点 maps to an OmniLet module.

## ANTI-PATTERNS (THIS PROJECT)

- NEVER cite predecessor numbering (VisiaEngine C15-C24 / D1-D25 / PIT-{n}) as if it lived in this repo's stores — archives are at `.refinfo/VisiaEngine/`, methodology citations OK.
- Do NOT edit `docs/whitepaper.md` without a decision — content changes go through `decisions.md` first; `docs/` is English-only (D33).
- NEVER widen the frozen WebViewBackend trait surface without an explicit decision (ten-method freeze, D12-add4; the two pump slots were earned by hardest-consumer measurement, D19).
- `.refinfo/` research clones (e.g. `.refinfo/kraken-repo/`, evidence for `docs/reference/kraken.md`) are read-only reference material — do not import, build, or treat as project code.

## AGENT GOVERNANCE OWNERSHIP

- **Editable sources** live in `.agents/` (`rules/`, `skills/`, `agents/`, `teams/`, `memorys/`,
  `shell/`) plus `scripts/agent-targets.json`. Edit there, then `pixi run agent-sync`.
- **Generated projections** (`AGENTS.md` marker regions, `SKILL.md`, `CONSTRAINTS.md`,
  `.qoder/rules/`, `.opencode/agents/`, the mcp segment of `.opencode/opencode.json`) are never
  hand-edited; `gate-generated` enforces tracked-XOR-ignored and `gate-agents` catches drift.
- **Command namespaces** differ from the submodule: see `.agents/shell/entry.md`
  (`./omnilet.sh <task>` here, `pixi run <task>` inside `PolyOrch/`).
- The `PolyOrch` submodule's `.agents/` is **not** inherited (card 7-A — our layer is richer and
  inheritance would be a regression). `pixi run drift-report` prints where the two differ.

## COMMANDS

`./omnilet.sh <task>` ≡ `pixi run <task>` (front door: PATH/TMPDIR fallbacks
built in; task list: `pixi task list`; no command table lives in the script —
pixi.toml is the single source).

```bash
# Agent-governance surface (D23):
pixi run agent-sync        # regenerate every agent layer (source of truth -> AGENTS.md/SKILL.md/CONSTRAINTS.md/opencode mcp/.qoder)
pixi run ci                # gate chain: gate-agents + gate-mcp + rule-ref
pixi run ci-all            # full sweep, no early exit, one table (check set auto-discovered: gate-* + rule-ref)
pixi run mcp-status        # pinned MCP server table
pixi run hooks-install     # enable the pre-commit gate (git config core.hooksPath .githooks)
# Rust gates (pixi single-source env):
pixi run cargo test --workspace
pixi run cargo clippy --workspace --all-targets -- -D warnings
# lifecycle proof (CEF boot; needs debug libcef dir on LD path):
LD_LIBRARY_PATH=$PWD/target/debug pixi run cargo run -p omnilet-cef --example cef_lifecycle
# cmake assembly lane (artifact graph edge; gates still run cargo directly):
pixi run cmake -S . -B cmake-build -G Ninja && pixi run cmake --build cmake-build --target omnilet-container-exe-build
# docs audit:
grep -rIn 'UNCERTAIN' docs/reference/
```

## NOTES

- Multi-end compile TARGETS (WeChat/Alipay/Feishu/QuickApp/H5) are product scope (whitepaper §4.1); the engine that compiles to them is undecided — do not conflate the two when reading docs.
- The whitepaper's §4.2 JS-engine list (QuickJS/V8/Hermes) and tech-whitepaper's ruling (rquickjs/rusty_v8) are compatible: the latter is the concrete initial binding of the former.

<!-- BEGIN:skills-directory -->

## SKILL DIRECTORY (generated -- edit .agents/skills/*, not this block)

| Skill | Status | Purpose |
|-------|--------|---------|
| `adjudication-walkthrough` | operative | one-at-a-time adjudication protocol. |
| `api-interface-design` | operative | Contract-first interface design for polygl... |
| `book-to-skill` | inoperative | Converts books and documents (PDF, EPUB, D... |
| `brainstorming` | operative | Socratic pre-build exploration: find out w... |
| `branch-isolation-and-closeout` | operative | Isolate a long or risky change in a worktr... |
| `browser-testing` | operative | Browser-level verification for OmniLet wit... |
| `ci-cd-automation` | operative | Generic CI/CD pipeline management: Docker... |
| `code-review-and-quality` | operative | Review OmniLet changes on five axes (corre... |
| `code-simplification` | operative | Reduce complexity in Rust/TS code. |
| `context-engineering` | operative | Route language-specific rules to the right... |
| `debugging-and-error-recovery` | operative | Systematic debugging for OmniLet: reproduc... |
| `decision-lenses` | operative | Three lenses that are ALWAYS ON whenever o... |
| `deprecation-and-migration` | operative | Deprecate and migrate OmniLet surfaces saf... |
| `design-library` | inoperative | Design intelligence library (ported from u... |
| `design-system` | inoperative | Govern the console design-token layer (abs... |
| `doc-audit` | operative | Project documentation and architecture audit. |
| `documentation-and-adrs` | operative | Record OmniLet decisions and keep docs con... |
| `ecosystem-scan` | operative | Audit the .agents/ system and scan the com... |
| `executing-plans` | operative | Execute an implementation plan inline, tas... |
| `expert-panel-review` | operative | Multi-role expert panel reviewing ONE arti... |
| `incremental-implementation` | operative | Thin vertical slice methodology — implemen... |
| `lesson-review` | operative | Batch session review: systematically extra... |
| `lsp-code-analysis` | operative | Semantic pre-change impact analysis for Om... |
| `mechanism-porting` | operative | Execute a USER-RULED adoption of an extern... |
| `parallel-subagent-delivery` | operative | Dispatch work to subagents inside one sess... |
| `performance-optimization` | operative | Generic performance profiling and optimiza... |
| `plan-brief` | operative | Compress one plan document into a browsabl... |
| `repo-audit` | operative | Gates-first whole-repo engineering scan: v... |
| `repo-triage` | operative | Layer triage for an ambiguous task in this... |
| `reuse-first` | operative | Borrow before build: prove the existing fa... |
| `rust-engineering` | operative | Rust workflow for the OmniLet workspace: e... |
| `rust-patterns` | operative | Idiomatic Rust for this workspace: ownersh... |
| `rust-testing` | operative | Rust testing for this workspace: the RED-G... |
| `security-hardening` | operative | Generic security audit and hardening: OWAS... |
| `shipping-and-launch` | operative | OmniLet release checklist: full gates, ver... |
| `skill-authoring` | operative | Add, revise, or retire a project skill und... |
| `skill-router` | operative | Analyze user intent and output a recommend... |
| `source-driven-development` | operative | Ground every external dependency decision... |
| `test-driven-development` | operative | Red-green-refactor for OmniLet Rust and pr... |
| `test-harness` | operative | Multi-language automated test harness. |
| `think-before-act` | operative | Meta-constraint: investigate before acting... |
| `ui-conformance` | inoperative | Fourth layer of the UI workflow -- pixel-d... |
| `ui-ux-review` | inoperative | Structured interface-quality review method. |
| `writing-plans` | operative | Write an implementation plan a fresh engin... |
<!-- END:skills-directory -->

<!-- BEGIN:agents-memory -->

## AGENT MEMORY (generated digest -- full text in `.agents/memorys/*.md`, read on demand)

This region is a NAVIGABLE DIGEST: one bullet per entry plus a pointer to the full
file. Read the source file before acting on a rule you are unsure about.

### conventions
- full text: `.agents/memorys/conventions.md`
- C1: Architecture-decision comparison format
- C2: Conversation symbol ban - circled numbers forbidden
- C3: Ruling landing = all-surface sync (prevents adjudicated questions from being reopened)
- C4: Repo language boundary — every tracked byte is English, Chinese lives in AI-session chat (2026-11-06 D23 ruling 14-B; scope widened 2026-12-14 by D27)
- C9: Automatic lesson consolidation
- C10: Docs tree placement — living specs, plans, records, tool state (2026-12-14, D28)
- C5: intentional void — id never used; gap kept so history is append-only and never renumbered
- C6: intentional void — id never used; gap kept so history is append-only and never renumbered
- C7: intentional void — id never used; gap kept so history is append-only and never renumbered
- C8: intentional void — id never used; gap kept so history is append-only and never renumbered

### decisions
- full text: `.agents/memorys/decisions.md`
- archive (rotated out): `.agents/memorys/decisions-archived.md`
- ... 6 older entries omitted (read the full file)
- D10: Scaffold first-round adjudications — DSL syntax + WeChat codegen mode (2026-10-19, user-adjudicated one by one; benchmark S-1 bundle)
- D11: Environment management = pixi single-source (2026-10-19, user ruling; resolves D1's suspended pixi question at its recorded timing)
- D12 draft-bundle (evidence accumulating, user-adjudicated in parts): Linux platform strategy
- D13: web-view nesting model (2026-10-19, user-adjudicated one by one, 5 cards)
- D14: HMI-mode platform matrix (2026-10-19, user ruling A; supersedes D13-3's Apple-merged wording)
- D15: Dual-thread data flow package (2026-10-19, user-adjudicated one by one, 4 cards)
- D16: Linux platform strategy FINAL — CEF-as-default for Linux standard mode (2026-10-19, user ruling D; converges & supersedes D12 draft-bundle)
- D17: Capability naming = permission unit (2026-10-19, user ruling A)
- D18: CefBackend pulled forward — Linux line goes straight to final form (2026-10-19, user ruling)
- D19: cef-backend slice findings evidence log (2026-10-20, T1-T10 landed; research-artifact entry like D4 — not a decision)
- D20: T7 injection-leg routing = make the already-wired V8 registration work (2026-10-20, user-adjudicated one by one; 1 card)
- D21: compile-side first-slice adjudication bundle — reactive socket + mixed DSL vocabulary + cross-target delta placeholder + library API entry (2026-10-21, user-adjudicated one by one; 3 cards + 5 form micro-rulings)
- D22: slice2 web/container adjudication bundle — honest hypothesis downgrades + D15-4 reconciliation (2026-10-26, user-adjudicated one by one; 6 cards, all A)
- D23: Agent-governance program adjudicated — full toolchain port + repo-wide English migration (2026-11-06, user-adjudicated one by one; 15 cards incl. 4 expert-panel conflicts)
- D24: Machine anchors bind to stable ids, never to doc wording; contract-doc living face is the EN primary (2026-11-11, user-adjudicated one by one; governance walkthrough cards 1-4)
- D25: Agent-governance parity — full toolchain port from the reference lineage (2026-12-14, user-adjudicated one by one; 18 cards)
- D26: MCP seats trimmed to the three that are used; playwright seat switched ON (2026-12-14, user ruling)
- D27: Whole-repo English boundary — scope widened from "tracked prose" to every tracked byte (2026-12-14, user ruling)
- D28: Docs tree reorganized — plans get one home, one shape, one status source (2026-12-14, user-adjudicated one by one; 6 cards)
- D29: Permission granularity is the capability word; a hot update's new capability prompts on first use (2026-12-14, user ruling; audit item A19)
- D30: Package signing — detached signature over the shipped bytes, ring, and a labelled dev key (2026-12-14, user-adjudicated one by one; cards 6-7)
- D31: Skill tree aligned with the OpenDIADS donor — 10 ported, 6 retired, 22 hardened (2026-12-15, user-adjudicated one by one; 8 cards)
- D32: D31 follow-up — active-plan dead pointers fixed, brainstorming visual + spec self-review restored (2026-12-15, user-adjudicated one by one; 2 cards)
- D33: Docs tree English-only and reference-repo shaped (2026-12-15, user ruling)
- D34: Agent-governance hardening — reference-repo parity across config, models, MCP, gates, memory, language, roles, skills, and cleanup (2026-12-16, user-adjudicated one by one; 10 cards + 8 re-review corrections, all A)

### pitfalls
- full text: `.agents/memorys/pitfalls.md`
- ... 6 older entries omitted (read the full file)
- PIT-5: jsdom/browser-environment tests mask real-device crashes (2026-10-21, compile-slice1 T11, final review caught 2)
- PIT-6: Editor save-failure ghost errors — reported failure is unreliable (landed OR truly failed); verify on disk before any retry (2026-11-06, agent-governance session, three faces)
- PIT-7: pnpm .bin shims are shell scripts, not node entries — `node <shim>` crashes (2026-11-06, agent-governance batch 1, mcp-cli port)
- PIT-8: CMake MATCHES silently rejects POSIX character classes — `[[:space:]]` never matches (2026-11-06, agent-governance batch 2, CMake version single-source)
- PIT-9: A check that greps translatable prose goes red on a defect-free artifact — anchor machine checks on stable ids and structure (2026-11-11, batch 5.3 fallout, D24)
- PIT-10: `git check-ignore` hides the very state a "tracked XOR ignored" gate must catch (2026-12-14, GOV-PARITY T0.4)
- PIT-11: A PATH-dependent MCP launcher passes every local probe and dies in the host (2026-12-14, GOV-PARITY T6.1)
- PIT-12: A path predicate that reaches into a submodule reds every fresh clone (2026-12-14, GOV-PARITY T10.2)
- PIT-13: A lockfile left unstaged passes every dev-tree gate and reds the fresh clone (2026-12-14, GOV-PARITY T10.2)
- PIT-14: A shared registry field read by three tools with three vocabularies — and an entry point nobody registered (2026-12-14, user-reported `./omnilet.sh mcp setup`)
- PIT-15: Generator backups swept into commits — twice, because the ignore rule was narrower than the generator (2026-12-14, session review)
- PIT-16: A decision's "Impact" line reads like work that happened; nothing ever checked (2026-12-14, full doc audit)
- PIT-17: Evidence parked in a gitignored directory is not evidence — it vanished mid-review (2026-12-14, docs-tree reorg, v2 panel re-review)
- PIT-18: An environmental excuse froze a test tier for a month; a 20-minute bisect found three causes (2026-12-14)
- PIT-19: A plugin removed as "noise" was also supplying skills and a config path (2026-12-15)

### scans/2026-10-16-quick
- full text: `.agents/memorys/scans/2026-10-16-quick.md`
- Phase 1A: Local fast audit — 🟢 8/8 PASSED
- Phase 1B: External fast scan
- Verdict
- Addendum: content sampling (same day, user-directed)

### status
- full text: `.agents/memorys/status.md`
- Overview
- Phase status
- Next steps
- Open items (doc-audit 2026-10-16 register — each with its trigger)
- Archive note
<!-- END:agents-memory -->
