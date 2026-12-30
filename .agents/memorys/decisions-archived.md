# decisions — archive

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

## D1: Ported-config neutralization (VisiaEngine to OmniLet, fresh start) (2026-10-16)

- **Background**: the repo's .agents/.opencode/.omo were ported wholesale from the completed project VisiaEngine (Rust/wgpu rendering engine); ~2000 lines of old-project memory (785-line status.md, D1-D25 decisions, wgpu/render pitfalls, conventions C15-C24) would load into every session and mislead the new project. This repeats the exact situation the predecessor itself faced: VisiaEngine's own D1 (2026-09-03) was the identical surgery MediaServo to VisiaEngine.
- **Options**: A. D1-precedent neutralization (archive + reset to templates, keep generic methodology) / B. rename-only / C. delete everything.
- **Decision**: A (user ruling). Stack NOT yet decided — memory files stay as placeholders; do not assume Rust/pixi.
- **Rationale**: the old project's history is fully archived at `.refinfo/VisiaEngine/` (gitignored, verified byte-identical pre-surgery: 4 memory files + rules + 23 skills); overwrite loses nothing. Rename-only (B) would leave factually wrong band records; delete-all (C) discards genuinely portable tooling lessons (they live on in `rules/common/edit-safety.md`).
- **Impact**: per-turn context no longer carries VisiaEngine architecture; every turn's token cost drops. What survived and where:
  - status/decisions/pitfalls reset to OmniLet templates (this entry is decisions.md's first real entry)
  - conventions.md keeps C1 (decision format) + C9 (lesson consolidation) only — the two entries the predecessor itself marked as inherited general methodology; C15-C24 retired to the archive
  - rules/common testing.md + constraints.md + development-workflow.md: VE-specific sections removed; distilled principles kept (tier honesty, HashMap-order discipline, Cargo.lock rule)
  - edit-safety.md kept in full (provenance note added); its lessons are project-agnostic editing discipline
  - .gitignore / .agents/AGENTS.md / agent-model-tiers.md / lesson-review+doc-audit SKILL.md: dead references reworded
  - opencode.json untouched (user ruling "don't assume the stack"): rust LSP + rust rules stay loaded but are inert until .rs files exist; prune at stack decision (D2)
- **Verification**: repo-wide grep outside `.refinfo/`, `node_modules/`, `.git/` classifies every VisiaEngine/MediaServo/PolyOrch hit as archive-pointer or residue; all opencode.json instruction paths exist.

## D2: Product definition settled — whitepaper v1.0 + architecture baseline v0.1 (2026-10-16, user ruling)

- **Background**: the project had no definition (D1 left everything TBD). User supplied the full whitepaper: OmniLet (万应) = multi-end light-app container platform, "compile-time multi-end + runtime container" dual-core. Stack still NOT decided by this entry.
- **Decision**: docs/whitepaper.md (v1.0, verbatim user text) + docs/architecture.md (v0.1 design-goal baseline, derived) are the product definition and architecture baseline. Structure mirrors the predecessor's docs/ evolution (whitepaper.md + architecture.md first; sdd/, reference/, tutorials.md grow when implementation starts).
- **Scope ruling**: whitepaper covers 6 compile targets (WeChat/Alipay/Feishu/QuickApp/own container/H5), own-container SDK (JS engines QuickJS/V8/Hermes pluggable, WebGL/WebGPU render engine), visual designer, security sandbox, admin console. MVP roadmap = DSL+compiler (WeChat + own container) + container SDK (iOS/Android) + basic console.
- **Impact**: ① product purpose known — status.md overview backfilled; ② tech stack STILL open (architecture.md §⑦ registers the D3-pending selections: language/toolchain, compiler implementation, JS engine, render backend, container core language, console stack); ③ the neutralized rules placeholders (D1) now have a backfill target for when D3 lands; ④ architecture.md carries 6 design invariants (JS/render isolation, platform-adapter-only API, one semantic source, no main-thread hijack, fail-closed signature gate, Open Core structural split) — these outrank all diagrams and future decisions amend them only explicitly.
- **Verification**: docs/whitepaper.md == user-supplied text (265 lines); docs/architecture.md references only whitepaper concepts + decisions.md D1/D2, no stack assumptions.
- **Addendum (2026-11-09, per 14-B ruling in D23)**: whitepaper becomes a PAIR — `docs/whitepaper.zh.md` is the authoritative verbatim original (byte-identical to the pre-migration file, proven via `git show` + `cmp`); `docs/whitepaper.md` becomes the English primary (faithful translation; translation note at top names the original as authoritative). Discrepancy protocol: the Chinese original rules; the translation never becomes a ruling source. User reviews the EN translation chapter by chapter (9 chapters, batch-5 card 5.2); review outcome recorded here. Zero content change — the translation carries the v1.0.1 errata notes verbatim-in-translation.

## D3: Engine/container tech stack settled — Rust dual-mode architecture (2026-10-16, user ruling)

- **Background**: architecture.md §⑦ registered the open stack selections (pending since D1's "don't assume"). User supplied the V4.0 technical whitepaper settling the engine-side stack.
- **Decision**: docs/tech-whitepaper.md (V4.0, verbatim user text) = authoritative technical baseline. Engine/container side is **Rust** with a **dual-mode render architecture**:
  - Standard mode: `wry` over system WebViews (WebView2 / WKWebView / WebKitGTK), ~5MB increment, offline packages via custom-protocol interception.
  - HMI extreme mode: no global browser — self-built GPU pipeline (skia-safe/vello + wgpu + taffy + rustybuzz/cosmic-text), DSL compiles to binary Display List, Dirty-Rect repaint, partial on-demand WebView via OSR (WPE DMA-BUF / WebView2 Composition).
  - Logic layer: `rquickjs` default / `rusty_v8` optional, pure ECMAScript (no window/document).
  - Host integration: C ABI boundary (cbindgen, opaque pointers, window handles); Qt via winId(), Flutter via PlatformView/ExternalTexture.
  - Fallback: system-native first, external-browser last resort; CEF explicitly rejected. Linux std-mode distribution = Flatpak; HMI mode = bare binary/AppImage.
- **Rationale**: Rust memory safety + no-GC pauses + C ABI compatibility fits both the embeddable-SDK and the HMI latency envelope (tech-whitepaper §9: <50ms cold start, <15MB, 0.5ms IPC shared-memory, stable 60/120fps). Dual-mode keeps the standard path lightweight while the HMI path owns the GPU.
- **Impact**: ① rules/rust/ + rust-analyzer LSP loading becomes CORRECT (the D1 "inert until stack lands" placeholder resolves in Rust's favor — keep, do not prune); ② architecture.md §⑦ backfilled: 9 rows settled, 4 rows remain open (compiler implementation, console stack, build/CI, testing — the multi-end compile side, register as D4); ③ the predecessor's Rust-specific methodology (edit-safety cargo rules, clippy -D warnings discipline) is now directly applicable rather than archived; ④ performance targets from §9 are now commitments: cold start <300ms std / <50ms HMI, memory <50MB std / <15MB HMI.
- **Verification**: docs/tech-whitepaper.md == user-supplied text; architecture.md §⑦ rows cite D3 + tech-whitepaper sections; no contradiction with whitepaper v1.0 §4.2/§4.3 (container SDK JS engines QuickJS/V8/Hermes ⊇ rquickjs/rusty_v8 selection; render engine WebView/native/hybrid/self-drawn ⊇ dual-mode).

## D4 (log-only, research artifact): reference-library evidence base landed (2026-10-16, team research)

> Not a decision — a research-artifact registration so future D5 (compile-side stack) discussions can cite it. The user-directed 4-lane team research produced docs/reference/ (11 profiles + README index): 3 superapp hosts, FinClip + QuickApp, uni-app/Taro/Chameleon, Lynx/Kraken/Hippy. Key load-bearing findings already backfilled into architecture.md invariant ③ (Hippy pluggable-Renderer → wry/wgpu modes = one interface, two impls; Lynx DisplayList OpType+Reader format precedent). FinClip verdict: architecture borrowable, no compile-time multi-end / no self-rendered GPU evidence = OmniLet's differentiation window. Chameleon/Kraken: dead-project lessons (pure self-invented DSL without ecosystem dies; single-upstream dependency dies). All numbers same-day measured; 8 UNCERTAIN markers confined to closed-source superapp container internals.

## D5: Compile-side stack settled — 3-target MVP compiler, table-driven engine, monorepo (2026-10-16, user ruling via adjudication walkthrough)

- **Background**: architecture.md §⑦ had 4 open rows (compiler impl / console / build / testing) since D3. Brainstorming session BS walked capability ① (multi-end compilation) one adjudication at a time (4 cards, all user-decided; format per adjudication-walkthrough skill).
- **Adjudication 1 — targets**: MVP ships **WeChat + Web + own-container** (Web promoted INTO first release; its position = "mini-program rendering in standard browsers"). Alipay/Feishu/QuickApp stay roadmap-promised, activated per whitepaper §8 phases. Compiler architecture must be target-pluggable from day one.
- **Adjudication 2 — Web path**: **compile to standard web code** (components→DOM, kbone-style). Market verdict: all living mainstream frameworks (Taro/uni-app/kbone/Remax) use this; the only self-render-in-browser attempt (Kraken) is dead (our archive, last push 2022-07). WASM self-render (Lynx Clay style) explicitly NOT the Web-target route.
- **Adjudication 3 — compiler engine**: **table-driven + kernel generational replacement**. Platform transforms live as declarative rule tables (schema ours, MDN-BCD-shaped); kernel v1 = Babel (ecosystem maturity for MVP), kernel v2 = SWC/Rust (swap when perf bites; same tables = spec). Consistency via golden-file diff testing between kernels. NO runtime engine-switchability (rejected: double plugin maintenance, zero industry precedent). Per-layer: engine=SWC-later/Babel-first, knowledge=Taro rule extraction (MIT, attribution), shims=TS always, orchestration=Vite-style.
- **Adjudication 4 — repo layout**: **monorepo**, pnpm workspace (compiler/runtime/packages/console) + cargo workspace (crates/) side by side. Path-filtered CI; rule-table schema change = full consistency-test trigger.
- **Rationale**: see per-card reasoning in session log; summary — targets per whitepaper §8's own ordering; Web path by market survivorship; engine by two-industry-proven-pattern combination; repo by cross-language sync friction.
- **Impact**: ① architecture.md §⑦: compiler-impl row SETTLED (table-driven/Babel-v1→SWC-v2); build/CI row PARTLY settled (monorepo topology); console stack + test matrix STILL OPEN (D6 candidates). ② MVP target set = 3 (this revises the implicit "WeChat + own container only" reading — Web was already in whitepaper's 6-target scope, now confirmed first-release). ③ Repo scaffold shape now decidable (crates/ + compiler/ + runtime/ + packages/ + console/). ④ status.md next steps update.
- **Verification**: docs/architecture.md §⑦ rows updated; status.md D5→done; all 4 adjudications user-replied in-session (A-cards: B/A/table-driven/A).

### D5 addendum (same session, user-adjudicated): capability-② JS engine matrix

- **Engine matrix (user's own proposal, richer than agent's original B)**: compile-time flavor matrix, no runtime switching —
  - **iOS → JavaScriptCore** (system-provided, zero footprint increment)
  - **Android / Linux / Windows → rusty_v8** (deterministic engine independent of fragmented host environments + JIT ceiling for compute-heavy business)
  - **DevTools → rusty_v8** (Chrome DevTools Protocol alignment out of the box)
  - **lite flavor → rquickjs** (lightweight/embedded/HMI scenarios; tech-whitepaper §9's <15MB/<50ms numbers apply to THIS flavor)
  - **Hermes: removed** (RN-ecosystem-exclusive, no standalone maintenance community; whitepaper §4.2 mention was enumeration, not commitment)
- **Detail ① (iOS binding path)**: **OC glue bridge** (user ruling B). JSC called via thin Objective-C++ glue (~hundreds of lines, engine-essential face only: execute/inject/callback) over C ABI per tech-whitepaper §6.1 discipline. **Declared exception to pure-Rust**: iOS flavor build carries OC source; glue exists only in iOS flavor. Glue doubles as the UIView-host-embedding bridge. Precedent: FinClip/RN iOS side.
- **Detail ② (perf metric split)**: **metrics re-tabulated per flavor** (user ruling A). tech-whitepaper §9's single-column table becomes standard (V8/JSC desktop-mobile default) vs lite (rquickjs embedded/HMI) columns; concrete numbers locked at D6. Original <10MB physically unreachable with V8 on Android/Linux/Win defaults — split keeps every number testable and honest. (tech-whitepaper edit is a D3-document revision, sanctioned by this ruling.)
- **Detail ③ (engine abstraction layer)**: **consistency = release gate** (user ruling B). Same business-API test suite runs on all three flavors {standard-V8, standard-JSC, lite-QuickJS}; empty diff = release condition; CI matrix rows go into D6's test plan. Same philosophy as compiler golden-file gates (adjudication 3). Precedent: Hippy's JSC/V8/XS abstraction layer.
- **Verification**: engine matrix recorded here + architecture.md; §9 re-tabulation happens in the same commit as D6 numbers; CI matrix rows land with D6.

### D5 addendum 2 (same session, user-adjudicated): capability-② container & hot-update

- **Adjudication 2 — JS<->render transport**: **dual-channel per mode** (user ruling B).
  - wry standard mode → StructuredChannel (JSON/Patch serialization across the WebView boundary; serialization is unavoidable there anyway, and the boundary doubles as the sandbox audit point per invariant ⑤).
  - wgpu HMI mode → SharedRingBuffer (same-process shared memory; binary patch stream carries the D3 DisplayList instruction flow; <0.5ms IPC metric achievable only here).
  - Unity via upper-layer API only: setData/event callbacks identical for developers across modes; transparency enforced by the engine-consistency release gate (D5 addendum, detail ③).
- **Adjudication 3 — offline package format & diff**: **directory-level diff + manifest signing** (user ruling B).
  - Package = manifest.json (file tree + per-file hash + version + package-level signature) + file tree. Update flow: fetch manifest → diff vs local → download changed files only → reassemble → verify manifest signature → fail-closed on any mismatch (invariant ⑤; single signing point = whole manifest, not per-file).
  - Diff granularity rationale: page/component trees are file-shaped; directory diff saves 80%+ at medium complexity; byte-level (BSDiff) deferred — forward-compatible as a per-large-file add-on if big-package scenarios emerge.
  - Scope note: diff pipeline serves the own-container target only (WeChat target manages its own packages).
- **Open items carried**: none deferred from capability ② — all three adjudications + 3 engineering details user-decided, zero skips.

### D5 addendum 3 (same session, user-adjudicated): capability-③ rendering engine

- **Adjudication 1 — standard-mode component mapping**: **native HTML tags + class prefix convention** (user ruling A). `<view>` → `<div class="omnilet-view">` style; shared with the Web compile target (one DOM mapping implementation serves both); CSS isolation via prefix convention + consistency gate (D6). Shadow DOM rejected (conflicts with mini-program style scoping model; zero mainstream adoption in WebView containers). Whitepaper §4.2 "WebComponent" wording to be annotated at D6 as "host-embedding optional form, NOT the component mapping mechanism".
- **Adjudication 2 — Worker capability tiers**: **three-tier worker model** (user ruling B).
  - L1 pure compute (all platforms) — parity with WeChat workers.
  - L2 vtree diff (standard+HMI): worker holds a read-only tree snapshot, computes minimal change-set, main thread stays sole writer (lock-free). This is the substantive fulfillment of whitepaper §4.3 "render/logic separation". API: `omnilet.createWorker(code, {capability})` — capability declared, overreach errors.
  - L3 SDK-internal (HMI): taffy layout / text shaping / image decode on engine background threads — D3 §5.2/5.3 design, now classified into the worker capability spectrum.
  - Multi-threaded component-tree WRITES rejected (industry-wide no-go; conflicts with single-threaded logic-layer premise).
  - L2 diff results ride the existing dual channels (no new transport).
- **Adjudication 3 — realtime data channel (SCADA)**: **native data-plane bypass** (user ruling B).
  - New SDK module `dataChannel`: Rust-side async WebSocket termination; declarative subscription routing (`omnilet.dataChannel.bind(source, targets, options)`); high-frequency telemetry flows straight into render-layer bindings (HMI: SharedRingBuffer data zone; standard: batched/throttled commits). Raw stream never crosses JS; JS receives only sampled/aggregated events for business logic (alarm rules etc.).
  - Audit posture: telemetry is read-only data, not a code-execution surface — audit obligation sits on subscription declarations, not per-datapoint.
  - MVP scope: channel architecture reserves the data-plane partition in SharedRingBuffer (instruction zone / data zone) — near-zero MVP cost; full dataChannel ships with the industrial suite (phase 2 per whitepaper roadmap).
  - Differentiation: FinClip cannot do this (reference profile shortlist) — whitepaper §7 comparison table's SCADA row now has its engineering footing.

### D5 addendum 4 (same session, user-adjudicated): capability-④ visual designer

- **MVP scope**: designer fully OUT of MVP (user ruling A, per whitepaper §8's own phase-2-Beta scheduling). Zero designer deliverables in MVP acceptance.
- **Rationale locked**: designer's foundation (stable component library + DSL) is exactly what MVP produces — order non-invertible. FinClip Studio precedent: market does not punish late designers.
- **Doc annotations queued for D6 errata batch** (unified with WebComponent note + metric split): whitepaper §2 "three components" gets a phase annotation ("designer from Phase 2").
- **Optional post-MVP increment** (not promised): minimal form-based component-tree editor after component library stabilizes — dogfooding pressure-test for DSL. Re-evaluate at phase-2 planning; no commitment now.

### D5 addendum 5 (same session, user-adjudicated): capability-⑤ sandbox permission model

- **Three-layer permission model** (user ruling B):
  1. **Declaration** — mini-app manifest declares required permissions (WeChat/FinClip-consistent foundation).
  2. **Host policy** — embedding host configures authorization strategy per app class: enterprise host = auto-grant internal apps; open-platform host = sensitive permissions require user confirmation. This layer is whitepaper "embeddable into ANY App" positioning's structural consequence (different hosts, different risk appetites).
  3. **Sensitivity tiers** — low-sensitivity (clipboard-read/haptics) = grant on declaration; high-sensitivity (location/camera/contacts/cross-app data) = host policy decides, user prompt at APP granularity (never per-API per-call — prompt fatigue is itself a security incident).
- **MVP delivery**: layer 1 + layer 3 low-sensitivity silence ship in MVP; layer 2 + high-sensitivity prompts detail with the open platform (phase 2) — but the three-layer ARCHITECTURE is fixed now to avoid phase-2 refactoring.
- **Audit**: every authorization decision logged (app/permission/layer-decided), fulfilling whitepaper §4.5 audit-log promise.
- **Relation to invariant ⑤**: signing/fail-closed = code-entry hard boundary (static); this model = capability-entry soft policy (runtime). Complementary, no overlap.
- **Tests**: permission three-layer combination matrix rows → D6 test plan.

## D6: Console stack + test matrix settled (2026-10-16, user-adjudicated one by one)

- **Adjudication 1 — console stack**: **TS full-stack** (user ruling A): Node (Hono/NestJS) + React + PostgreSQL, living in monorepo `console/` (the slot reserved in D5-4 layout). Offline-package distribution bypasses console backend (upload → object storage → CDN; console handles metadata + manifest signing/KMS). Rust backend rejected for MVP (CRUD economics; dilutes engine firepower); revisit only if phase-2 open-platform needs a high-concurrency gateway.
- **Adjudication 2 — test matrix**: **four-tier pyramid + three release red-lines** (user ruling A, with user's platform correction: T4 covers **Windows/Linux/macOS/iOS/Android/Web**, not mobile-only — aligned with the engine matrix's actual delivery surfaces). Deliverable: `docs/test-matrix.md` v1.0. Red lines: R1 three-flavor engine consistency diff-empty; R2 signature fail-closed incl. tamper samples; R3 compiler golden-file diff beyond whitelist = no silent release.
- **Impact**: architecture.md §⑦ last two open rows (console stack / testing) now SETTLED — the stack-selection table is complete; "D6 pending" placeholders across status.md resolve; CI skeleton work items land with scaffold.

### D6 errata batch (2026-10-16, user-adjudicated): doc alignment + MVP checklist form

- **Whitepaper errata v1.0 → v1.0.1** (user ruling A): §2 designer phase annotation ("自 Phase 2 起交付"); §4.2 WebComponent mechanism clarification (host-embedding shell option, NOT the component drawing mechanism). Zero scope change; errata note appended citing D5 addendum 3/4.
- **MVP checklist form** (user ruling A): standalone `docs/mvp-checklist.md`, two-granularity (tier-1 capability acceptance entries stable / tier-2 expands to scaffold tasks); checklist content = pure synthesis of existing rulings, no new decisions; entry modification = new decision entry (scope-creep guard). Draft v0.1 awaiting user review; tech-whitepaper §9 standard-column numbers lock at scaffold (G2).
### D6 errata batch 2 (2026-10-16, user-adjudicated): mvp-checklist v1.0 finalized

- Four review adjudications walked (adjudication-walkthrough protocol, all user-decided A): (1) same-sample three-artifact acceptance retained; (2) F3 gate-acceptance = red/green dual-proof records per red-line; (3) G2 standard-metric lock stays in MVP scope; (4) exclusion list +2 (runtime engine switching; Hermes) — CEF not duplicated (tech-whitepaper §7.2 authoritative). mvp-checklist.md v0.1 → **v1.0 finalized**. Entry modification henceforth = new decision entry.

## D7: PolyOrch adopted as unified build orchestrator (2026-10-16, user ruling "全盘借鉴 VisiaEngine 方式")

- **Background**: user directed full adoption of the predecessor's build organization (PolyOrch). Adjudication chain: (1-detail ①) physical form = **git submodule** (user ruling A; corrected from agent's initial vendor misjudgment — .gitmodules verified: gitee.com/chengxuewen/PolyOrch @ 5945f2a, upstream main verified identical via ls-remote); (1-detail ②) adapters = **rust + node faces** (user ruling B; matches D5/D6 language blood — python/pixi faces stay unenabled until consumers exist); (2) phasing = **infra now, wiring at scaffold** (user ruling A).
- **Landed**: PolyOrch submodule @5945f2a + root CMakeLists.txt (assembly layer, LANGUAGES CXX per predecessor form) + cmake/OmniLetPolyOrch.cmake (ensure_polyorch sentinel, first-wins predecessor D39 form; scaffold-time wiring commented: polyorch_rust_setup + polyorch_node_setup + add_subdirectory lanes).
- **Verification**: cmake configure dry-run PASSED (PolyOrch platform probe → mkspec linux-g++ → Generating done; LANGUAGES NONE broke it = measured, fixed per predecessor form); breakage probe PASSED (submodule removed → sentinel FATAL names the missing path exactly per edit-safety #23; restored clean).
- **Notes**: PolyOrch Apache-2.0 (submodule keeps upstream licensing); pixi face deliberately unenabled (D5 kept pnpm; revisiting pixi = separate decision); TS-side (compiler/runtime/console) wiring enters the graph at scaffold when packages exist — every crate/package born into the graph thereafter.
- **Impact**: scaffold next steps now = wire faces + lanes into the standing assembly (not build the assembly); build entry (post-scaffold) = `cmake --preset && cmake --build --preset` one-command full graph.

## D8: Hot-update chain hardening (2026-10-16, user-adjudicated one by one; doc-audit O-3 bundle, 5 adjudications)

- **Background**: doc-audit gap lane found the hot-update security chain had 5 doc-level gaps (manifest version fields, key lifecycle, whitelist enforcement, dataChannel transport+whitelist interaction, update-failure paths). All doc-level (zero code); manifest format is a long-term contract so gaps cannot wait for implementation-phase info.

- **Adjudication 1 — manifest v1 schema**: fields = {schemaVersion, minEngineVersion, package version, file tree + per-file hashes, package signature}. Rules: higher schemaVersion → refuse to load (fail-closed, invariant-⑤-consistent); same schemaVersion unknown fields → ignore (forward-compatible addition). minEngineVersion → pre-load handshake, engine too old = refuse + explicit error (never crash the user). Precedents: Lynx engineVersion (reference/lynx.md Adopts #4), QuickApp minPlatformVersion.

- **Adjudication 2 — signing key lifecycle**: dual-key anchors (production key + standby key, both public keys pinned in SDK) + **key-rollover notice** (special manifest type signed by standby key, switches SDK trust, production key retires seamlessly) + **private keys never touch console disks** (KMS/HSM sign-only API; console breach ≠ key breach). Leak response = pure ops (rollover runbook), zero SDK emergency release. Cert-chain (CA model) rejected: designed for many independent signers; we have one; revisit at open-platform if third-party signers appear (dual-key model forward-compatible).

- **Adjudication 3 — whitelist enforcement model**: (1) enforcement point = **native bridge single choke point** (all traffic converges there; JS-layer checks allowed as DX courtesy but never the security boundary); (2) match granularity = **registered domain** (example.com covers subdomains; no wildcard-prefix bypass); (3) violation = **block + audit log** (app/URL/timestamp); (4) **dataChannel NOT exempt**: connections pass the same native egress; the subscription target domain validated at bind() time (check timing shifts from per-request to per-subscription — closes the audit's sharpest gap).

- **Adjudication 4 — dataChannel transport security**: **wss mandatory** (ws refused at channel setup); standard CA validation as default; **certificate pinning = host-policy layer-2 option** (industrial PKI/self-signed CA support, not default — rotation ops disaster otherwise); **subscription token mandatory** (whitelist = reachability layer, token = data-access layer, orthogonal). Full dataChannel security stack = adjudication 3 (whitelist) + this (transport+auth).

- **Adjudication 5 — update-failure semantics**: (1) **staging + atomic switch**: download→merge→verify complete in staging; only a fully verified staging atomically becomes current; any failure = staging discarded, current version untouched (first law: current version ALWAYS runnable); (2) storage-full = failed update + diagnosable error code, running version unaffected (covered by atomicity); (3) **crash-loop auto-rollback**: same version crash N times (default 3) → auto-rollback to previous + telemetry report; (4) **N=1 retention** (disk vs recovery balance; multi-version = advanced option); (5) **version-disable list** (server-signed manifest extension): SDK refuses disabled versions — faster kill-switch than rollback. Five states each map to a real incident class; FinClip crash-threshold precedent.

- **Impact**: manifest schema frozen as v1 contract (rule tables + SDK both code against it); architecture §⑥ trust-chain extends: sandbox boundary → key lifecycle → whitelist enforcement → transport security; §③ placeholder block (JS engine/render/offline-package/permission "pending registration" — all adjudicated since) gets resolved in the same write-back; mvp-checklist C1/C2/D2/E2 wording enriched (errata-level, recorded here); SDK update-module state machine (staging/switch/rollback/disable-check) has complete design input for scaffold+.

- **Open items NOT in D8** (registered, owner=phase): resource quotas per sandbox (R2), SDK-self upgrade strategy (U1), console ops spec (O1), event schema (O2 — one-line note), SDK health check (G4), DSL/API surface doc skeleton (G3 — lands at scaffold), sample-code annotation (S3 — one-off), D8 carries the load alone this round.

### D8 errata note (2026-10-16 doc-audit): historical entry corrections (append-only — notes only, no body rewrites)

- D4 "8 UNCERTAIN markers" → current measured count is 16 (superapp lane grew during research). Count was a same-day snapshot, not a durable claim.
- D5 addendum 4 "待核验" wording → designer status fully adjudicated (MVP-excluded) as of the same session; wording predates the checklist finalization.
- Both corrections verified by doc-audit decision lane (2026-10-16).

## D9: Architecture benchmark batch (2026-10-19, user-adjudicated one by one; 3-lane benchmark vs uniapp/taro/chameleon/finclip/wechat/lynx/hippy + WeChat CI docs same-day)

- **Core verdict (3 lanes cross-confirmed)**: zero weaknesses in core chains (compiler/container/hot-update/security all survived benchmark; several ahead-of-market: golden-file kernel swap unique in industry, D8 chain exceeds FinClip public practice, IR-layer #ifdef resolution beats uni-app source-level). All gaps are either undesigned surfaces or core↔console/tooling SEAM parts — consistent with design-phase status.

- **Adjudication 1 — B0 desktop dev shell INTO MVP** (user ruling A): the standard-mode host (already in MVP for B1) doubles as the dev shell via three switches (load-unpacked-dir + watch hot-reload + CDP port). One component closes two gaps: container dev loop (currently hours-per-iteration via device builds) AND T2/T3 container-layer test automation driver (WeChat automator analog). Without it, A3/B1/F2 have no executable driver. mvp-checklist 20→21 entries (errata-level, this entry is the record); test-matrix T2/T3 container rows annotated "driver = B0".

- **Adjudication 2 — ecosystem stance one-liner** (user ruling A): "MVP ships its own core component set (80% page coverage); npm UI-component interop = phase 2; pure-JS logic npm packages work from day one." Rationale: Chameleon died of silent self-invented ecosystem (archived, our profile); the stance gives rule tables their first mapping rows and matches the 3-target consistency acceptance. Lands in dsl-spec.md skeleton header (G3, scaffold).

- **Routing (no user ruling needed — registered actions)**: S-1 DSL-syntax (Vue-like vs JSX) + WeChat static-WXML-vs-runtime-recursion = scaffold first-round planning adjudications; S-2 Renderer-interface freeze = scaffold day-one decision (crate boundary); S-3 G3 skeleton expanded (+devtools-spec, types-as-codegen-target, style rule tables, file-level platform convention `*.wechat.ts`, compat matrix); S-4 D6 test matrix +1: compile→run-compiled-output behavior tests (edit-safety #35 lesson — golden files verify text only); R-1 open-items +8 (console RBAC+audit, upload-credential model w/ WeChat robot precedent, sourcemap pipeline, gradation decision engine, main-thread script escape hatch [HMI phase-2], IFR first-frame phasing → §③ annotation, IPC protocol details, SBOM); W-1 observations (uts trend, harmony cost, @omnilet npm scope squat).

- **Adjudication 3 — B0 window layer = winit + wry + wgpu** (user ruling A, after HarmonyOS coverage challenge): wry's official desktop path is winit (zero integration friction); winit covers ALL engine-matrix platforms + Web (verified same-day from winit FEATURES.md: Windows/macOS/Linux-X11-Wayland/iOS/Android/Web), HarmonyOS absent but NOT a product target (whitepaper 6 targets exclude it; container lane noted "out of scope"). SDL3 rejected for the window layer: wry-SDL3 integration has no mature precedent, introduces a second (C) ecosystem into the D3 Rust stack, and its strengths (gamepad/audio/2D) hit no B0 need. SDL3 keeps its predecessor-sanctioned role: C-ABI discipline REFERENCE (ffi-patterns CS-M2/M3/CS-9), not a dependency. Mobile windowing note: winit's mobile support is lifecycle-driven (no window creation) — the device demo apps' window layer belongs to the native host shells (OC glue bridge pattern, D5 add1), consistent with this ruling.

- **Verification warts recorded**: wry README raw fetch 404'd (branch name; evidence base = winit FEATURES.md same-day + predecessor archive battle-tested combo) — acceptable per snapshot discipline (one primary source + archive corroboration).

- **Addendum (quoted, recovered 2026-12-14)**: the D9-3 discussion's aside on the window layer, verbatim,
  because it lived only in an untracked shadow copy (`.omo/plans/container-core-wry/design.md:35`, deleted the
  same day): "winit 的 fork... 二选一即可". The ruling it qualifies is the tracked adjudication 3 above;
  this line keeps the user's own words, per C4's verbatim-quotation class.

## D10: Scaffold first-round adjudications — DSL syntax + WeChat codegen mode (2026-10-19, user-adjudicated one by one; benchmark S-1 bundle)

- **Adjudication 1 — DSL syntax = Vue-like template** (user ruling A): `<template>` + directives, uni-app-style. Rationale: WeChat is the baseline target (D5) and WXML is Vue-like — zero learning for the largest target population; uni-app's market verdict (41.6k stars); structured templates = shortest path through the compile pipeline (template→WXML/DOM/DisplayList); v-if/v-for map 1:1 to wx:if/wx-for. React population served by "TS logic layer fully generic, template layer uses OmniLet template" positioning. Reactivity layer = @vue/reactivity (framework-independent, uni-app same choice). JSX rejected: forces runtime-rendering depths incompatible with the table-driven philosophy; dual-syntax (C) = doubled pipeline + test surface, no MVP.

- **Adjudication 2 — WeChat codegen = static WXML/WXSS translation** (user ruling A): compiler emits native-shape WXML/WXSS (uni-app route), NOT runtime template-recursion + mini-vdom (Taro route). Rationale: performance zero-loss + package zero-increment + WYSIWYG debugging in WeChat devtools; philosophy unification — all three targets resolve at compile time (WeChat=WXML / Web=DOM / container=DisplayList per D3), invariant ③ implemented with one semantic; Vue-like templates (Adjudication 1) make translation rules fully enumerable into rule tables. Taro's runtime layer = a WeChat-only extra semantic tier that leaks behavioral differences (violates ③'s spirit) + long-list perf ceiling (our profile records Taro's own admission). Costs accepted: deepest template layer in the compiler (the rule-table workload, correctly shaped); restricted whitelist for over-dynamic patterns (runtime-composed component names etc.) → dsl-spec negative list (Lynx format).

- **Impact**: compiler pipeline frozen as "template IR → {WXML | DOM | DisplayList}" with shared front half; runtime shim WeChat variant one magnitude thinner than Taro's (no vdom translator); S-1 bundle CLOSED — scaffold planning has no remaining pre-adjudications.

## D11: Environment management = pixi single-source (2026-10-19, user ruling; resolves D1's suspended pixi question at its recorded timing)

- **Trigger**: scaffold Phase 1 found rustc/cargo absent on the build host (Node/pnpm present). Options were rustup-system-rust vs pixi-single-source; user ruled **pixi** ("当本机没有 rust cargo 时默认使用 polyorch 的 pixi 环境，参考 visiaengine").
- **Ruling**: pixi.toml at repo root = single source for rust (conda-forge, 1.85.x) + nodejs (solver-resolved 26.x; engines floor stays 22 in package.json) + pnpm 11.x; **pixi.lock committed** (full hash reproducibility — stronger than toolchain-pin files alone). PolyOrch rust face wires `polyorch_rust_setup(FROM pixi)` (native support, PolyOrchRustHelpers.cmake L6-8). D1's "inert pixi scripts" (with-node.sh PATH probe) resume functioning by design.
- **Precedent**: predecessor VisiaEngine D5 (pixi single-source incl. rust toolchain, entire season battle-tested).
- **Solver lessons (recorded)**: pnpm 11 requires nodejs >=24.16 (conda-forge had no <25 candidates matching our initial >=22,<23 pin) → nodejs pin relaxed to ">=22" floor with solver resolving 26.x; `[project]` → `[workspace]` (pixi 0.77 deprecation).
- **rust-toolchain.toml role**: retained but reduced to channel lock semantics inside pixi env (not a second toolchain source).
- **Impact**: G2 obligation (toolchain pins) fulfilled via pixi.lock + pixi.toml (stronger form); package.json engines floors unchanged; all CI/dev commands run through `pixi run` from here.
## D12 draft-bundle (evidence accumulating, user-adjudicated in parts): Linux platform strategy

- **Adjudicated (2026-10-19, ruling B)**: WebView-backend abstraction layer ADOPTED — current slice refactors wry call-sites into a `WebViewBackend` trait (interface abstraction, ~half-task); additional backends (CEF/Chrome-app/servo-port) are TRIGGER-BASED, trigger = D12 ruling confirming "Ubuntu 20.04 + standard mode" is a required market. Precedent alignment: invariant ③ / D9 Renderer-interface philosophy (same muscle); wry lib.rs L301 documents its own multi-backend preparation (cef/servo ports).
- **Evidence baseline for the final D12 ruling** (registered): Tauri issue #9039 (OPEN, official) "Tauri v2 has constrained compatibility on Linux" — Ubuntu 20.04/RHEL build-blocked (soup3→gio 2.70, glibc 2.34 wall); #9662 reverse-wall (4.0 gone from new distros); #8021/#9278 20.04-only behavior bugs; industry answers = new-distros native / Flatpak / stay-on-old-framework (Tauri v1 holdouts exist).
- **Scenario matrix (analyzed)**: Qt-host + Flatpak packaging = glibc wall dissolved by GNOME runtime; HMI self-rendered mode = no wall (pure Rust); "no-Flatpak + must-WebView + must-20.04" = unsupported combination (or CEF re-evaluation trigger).
- **Open**: the actual D12 ruling (Linux minimum-version policy per distribution form) — candidate content complete, awaits user adjudication.

### D12 draft-bundle addition 2 (2026-10-19, user ruling): Chrome --app removed from backend matrix — it violates SDK embedding semantics

- **User finding**: Chrome --app cannot work for this project — as an EMBEDDED SDK (whitepaper §4.2: UIView/VC, View/Fragment, iframe/WebComponent), the container view must live INSIDE the host's window tree. A Chrome --app window is an independent top-level window in Chrome's process: not embeddable into the host layout, host cannot control its position/hierarchy/lifecycle, focus/modality semantics are broken.
- **Ruling**: ChromeBackend REMOVED from the backend matrix. Final matrix = **WryBackend (default: system WebView present) + CefBackend (fallback: system WebView absent, e.g. Ubuntu 20.04 — bundled Chromium, true embedding, version-controlled)**. Extreme environments (neither backend possible) → explicit "standard mode unsupported on this platform" error + HMI self-rendered mode guidance (no webkit dependency — D3 dual-mode was designed exactly for this).
- **Tech-whitepaper §7.1 errata queued**: the "external Chrome --app fallback" row is INVALID for the SDK form (it was MediaServo-era standalone-app thinking). Downgrade chain rewritten: WryBackend → CefBackend → HMI-mode guidance (no third tier).
- **Industry precedent recorded**: WeChat PC client uses the same two-tier architecture (system WebView2 preferred → bundled X5 kernel fallback when absent) — user's design is industry-head-form.
- **CefBackend implementation honesty (from the same discussion)**: tauri-apps/cef-rs provides the FOUNDATION (CEF binary download/build/bindings, CEF 154, three-platform, active) but the embedding trio (window-handle attach / custom-protocol intercept / JS bridge) must be built on top (weeks-month) or waits for tauri-apps to ship a wry-integration layer. CefBackend goes to **D12-triggered project** (trigger: industrial-customer signal for 20.04 + standard mode), NOT MVP.
- **servo assessment finalized** (same discussion): engine strong (38k stars, monthly releases, LF governance, CSS Grid landed) but embedding ecosystem weak (servo book itself points to a semi-active third-party tauri-runtime-verso v0.1; Versotile domain lapsed) — watch items: wry servo-port repo OR tauri-runtime-verso gaining the embedding trio; zero investment until then.
### D12 draft-bundle addition 3 (2026-10-19, user rulings): CefBackend foundation = tauri-apps/cef-rs (NOT self-built bindings)

- **Adjudication A**: CefBackend (D12-triggered) builds on **tauri-apps/cef-rs** — never self-built CEF bindings. Decision factors: (1) UB risk surface (highest weight): C-boundary refcount/callback-lifetime is where CEF bindings leak memory errors — cef-rs rc.rs is Tauri-user-validated; (2) version-tax outsourcing: CEF monthly evolution followed by Tauri's update-bindings automation (release-plz), we pay only dependency-bump; (3) wry confluence option: cef-rs IS the foundation of a future wry-cef port (lib.rs L301 foreshadow) — staying on it keeps us on that evolution line, self-built = permanent island; (4) visibility zero-loss: open source (Apache/MIT dual), two-layer escape hatch (cef safe layer → sys raw layer), fork-over-selfbuild if it ever diverges (sys+binary-distribution are the assets worth keeping).
- **cef-rs inventory (verified)**: dual-crate (sys=bindgen raw + cef=safe wrapper with rc.rs/string.rs/sandbox.rs/window_info.rs + wrapper/{message_router, resource_manager, stream_resource_handler, browser_info_map}); examples/osr (off-screen rendering = our embedding path); download-cef/export-cef-dir (binary distribution, 3-platform, CEF 154 tracking).
- **Gap note**: message_router + resource_manager = half-built JS-bridge and protocol-intercept — the "business adaptation" of these two plus window-handle attach is the CefBackend project scope (weeks-month), NOT provided by cef-rs as wry-equivalent API.
- **Backend matrix FINAL** (supersedes any Chrome --app tier): WryBackend (default, system WebView) / CefBackend (D12-triggered fallback, cef-rs-based) / extreme-env error → HMI self-rendered guidance. Chrome --app removed (SDK embedding semantics violation, user finding).
### D12 draft-bundle addition 4 (2026-10-19, user-adjudicated one by one, 3 cards): WebViewBackend interface surface

- **Card 1 (A)**: FOUR-LAYER TEN-METHOD FULL FREEZE — lifecycle {create(parent,bounds), resize, destroy} + loading {navigate, load_offline_dir} + JS {eval→JSON, register_bridge, on_event} + security {set_request_filter, set_navigation_policy}. Every method has an adjudicated-demand backing (filters=D8-3 whitelist enforceability, load_offline_dir=B0/D9-1, rest=WryBackend's actual call set). Extension slots reserved for CefBackend-learned methods (zoom/IME/touch-injection).
- **Card 2 (A-prime)**: WebViewParent = the SAME `Box<dyn Any + Send>` pocket type as S-2 SurfaceHandle (one host-material type serves both traits — interface shape unified). Documented payload conventions: ① RWH-compatible window object (winit Window implements HasWindowHandle — ecosystem lingua franca lives in the PAYLOAD, not the signature; wry re-export verified L372/1568 `build_as_child<W: HasWindowHandle>`) ② OSR canvas registrar (RWH enum has no variant for it — Tauri never hits this because it never OSRs; our CefBackend may).
- **Card 3 (A)**: bridge = sync registration + **FnOnce responder handle** (`BridgeRequest{method, payload, responder}`; responder consumable once, callable from any thread) — wry 0.57's own `RequestAsyncResponder` is the official shape (SAFETY comment: computed "on a separate thread or async task"); six mainstream containers (Electron handle/Promise, Tauri callbackId+eval, WeChat success/fail+callbackId, CEF cefQuery+ForwardQuery, RN callback table) ALL converge on this pattern; trait-level async rejected (dyn-incompat hell + thread-model lie); pure-sync blocking handler rejected (anti-pattern, would stall host loop — invariants ①④).
- **Verified sources**: wry-0.57.0 vendored source (lib.rs L439-454 responder, L648 ipc_handler, L1571 build_as_child), cef-rs wrapper inventory (message_router = CEF's half-built responder), omnilet-jsengine slice tests (mpsc-responder form already green 3/3 here).

## D13: web-view nesting model (2026-10-19, user-adjudicated one by one, 5 cards)

- **Card 1 (A)**: DSL bans raw `<iframe>` (negative-list entry #1: "iframe → use web-view"); `<web-view>` is the single nesting entry; compiler auto-translates iframe→web-view with migration warning (H5 porters fed, invariant ③ protected). Layered problem decomposition locked: DSL semantic layer / standard-mode (=iframe in the system webview) / HMI-mode (=OSR instance per tech-whitepaper §5.4) / innermost third-party iframes (engine-internal, we only govern via whitelist+bridge isolation).
- **Card 2 (A-revised)**: web-view default cage = scripts ON + same-origin data ON + popups DEFAULT-DENY-with-host-adjudication + top-navigation locked to business domains; developer declarations may only TIGHTEN. Cross-mode one-sentence: iframe sandbox attr (standard) / OSR instance naturally lacks popup/top-nav (HMI). Popup requests ride the bridge; opened children are themselves sandboxed (Electron window-open default + Qt newWindowRequested Tab/Window/Dialog adjudication signal + Tauri remote-zero-API — three first-party-verified shapes converged).
- **Card 3 (A)**: macOS/iOS HMI-mode web-view gap = DECLARED-UNSUPPORTED first (fast-fail error + guidance), because WKWebView has no offscreen-frame API (platform fact, same wall Flutter iOS hybrid-composition lives with); texture/OSR route needs owned/bought Chromium — CefBackend (cef-rs has macOS in its 3-platform matrix) gains a SECOND D12 trigger condition: "Mac production + HMI + web-view customer signal". Overlay path rejected (Qt phase-one bill + Flutter iOS bill = known pit ledger).
- **Card 4 (A-prime)**: JSSDK = WeChat-family seven APIs verbatim (navigateTo/navigateBack/switchTab/reLaunch/redirectTo/postMessage/getEnv) — the cross-industry de-facto standard (Alipay/ByteDance/Baidu/QQ copy it); qualification = VERIFIED business domain (ownership-verify-file model, not just a listed name); postMessage batching at four occasions (back/destroy/share/copy — WeChat's anti-flood pattern adopted verbatim); injection split: container injects bootstrap channel only, full JSSDK ships as referenceable static resource (wry inject_initialization_scripts mechanism, source-verified).
- **Card 5 (A)**: data boundary two-table split — mini-app OWN data (omnilet:// storage, protocol-served): isolated per invariant ⑤ (no dispute, already ruled); third-party-site cookies: SHARED across mini-apps per Web-standard behavior (Android CookieManager is process-global — isolation physically unavailable there; sharing is the only all-platform-honest default; user login continuity = business-correct; WeChat nine-year fact). Host policy reserves the TIGHTEN direction (isolation where platform-capable, explicit non-support otherwise); cross-platform cookie isolation NOT promised. FinClip cookie stance: UNCERTAIN marker kept.
- **Sources verified this session**: WeChat web-view component doc (seven-API table + business-domain backend config + message four-occasion batching — fetched live); Electron window-open docs (default deny+sandboxed children — fetched live); Tauri Remote API Access (fetched live); Qt WebEngine newWindowRequested Tab/Window/Dialog (fetched from qtdocs qdoc); wry vendored source (inject_initialization_scripts.rs + custom_protocol_workaround.rs platform-limit comments); Android CookieManager globality = platform knowledge, marked verify-later where used as sole basis.

## D14: HMI-mode platform matrix (2026-10-19, user ruling A; supersedes D13-3's Apple-merged wording)

- **Ruling**: self-rendered HMI mode's platform scope = **Linux (vehicle head-unit / industrial-control devices, WPE OSR path, §5.4 ruled) + Windows (industrial large-screen panels, WebView2 Composition path)**. **iOS = OUT OF SCOPE for HMI mode** (not "unsupported" — "outside the commitment"): Apple WebKit-only policy + no offscreen API + no CEF iOS build + the EU-DMA precedent (Google keeps EU iOS Chrome on WebKit) make "iOS HMI + web-view" physically+politically unresolvable; the product matrix simply doesn't sell iPad-as-dashboard-panel with live web embeds. iOS keeps FULL standard-mode capability (WKWebView whole-page — zero conflict). Future genuine demand → re-trigger (B=scope-with-declared-no-webview / C=overlay-pit-path stay as recorded fallbacks, both NOT chosen).
- **macOS corrected** (was merged with iOS in D13-3): macOS HMI web-view IS solvable = **CEF windowless** (cef-rs 3-platform matrix verified includes macOS) → merged into D12's CefBackend trigger scope (trigger word: macOS-production + HMI + web-view demand).
- **Android**: standard mode committed (whitepaper §4.2 embed form); HMI-mode web-view on Android has a plausible path (WebView draw-to-texture, Flutter-TLHC precedent) but its commitment waits for the mobile-HMI slice design — recorded, not promised here.
- **Also closes the D13-3 revision the user's question triggered** — Apple platforms split into: macOS=CEF-triggerable / iOS=out-of-matrix / (Android=open-but-pathed).

## D15: Dual-thread data flow package (2026-10-19, user-adjudicated one by one, 4 cards)

- **1 · patch format (A′)**: logical format = key-path pairs (`{path → set|delete value}`), WeChat-family semantics (industry-uniform interface layer); large-value sharding rule + version field. Physical encoding dual-envelope: JSON (standard mode, across the WebView wall — first) / binary shared-memory layout (HMI mode, same-process — deferred perf item). Invariant ③ holds via SEMANTIC unity (golden samples assert semantic equality, envelopes are transport detail). Precedents surveyed: WeChat path-setData interface; Taro subtree-op + its payload costs; RN JSI zero-copy (HMI envelope inspiration).
- **2 · omnilet-channel contract crate (A)**: Sink/Stream trait pair, payloads = patch (crate 1) + events; backpressure = same-path latest-wins merge (WeChat/kbone pattern); event & patch share one ordered queue (ordering-guarantee is the anti-ghost-bug foundation). Fifth pure contract crate; zero deps; mock-line golden tests = the invariant-③ executable check; CefBackend/ring-buffer impls become "third operators" against the contract, not second inventions.
- **3 · events + page stack (A)**: event uplink = frame-boundary batching + touchmove coalescing (first+latest, drop middle — RN/WeChat both) + shared-queue ordering; page stack = native-steward model (WeChat-form): host Rust owns stack/gestures/back/memory-reclaim; logic layer (single rquickjs, all pages) receives nav-sync snapshots, never double-bookkeeps. SPA self-managed stack rejected (dual-bookkeeping drift history; back-gesture must be native-fast).
- **4 · view-layer runtime = container asset (A)**: the patch-consuming framework script living in WebViews ships WITH the SDK (injected at channel-bridge time via wry injection — existing mechanism), NOT bundled in mini-app packages (WeChat base-library model; Taro's per-package runtime rejected: version-pair drift = the protocol's death mode). Mini-app packages shrink to business code. Version negotiation reuses D8-1 minEngineVersion — no second mechanism.
- **Impact**: contract stack complete (render/webview/patch/channel + protocol + jsengine bridge); compiler target list clarified (3 output targets + runtime = container side, not a compile product); architecture.md data-flow gains injection + ordering steps; dsl-spec routing note (navigateTo = handing a note to the steward).

## D16: Linux platform strategy FINAL — CEF-as-default for Linux standard mode (2026-10-19, user ruling D; converges & supersedes D12 draft-bundle)

- **Ruling (platform differentiation)**: Windows/macOS keep system-first (WebView2/WKWebView via WryBackend — zero-size gift intact); **Linux standard mode targets CEF as its DEFAULT engine** (CefBackend). Rationale crystallized this session: WebKitGTK's Linux problems are systemic, not just glibc-age — fragmentation (libsoup 4.0/4.1 generation split, verified locally), wry-source quirks ("Panics on Linux if gtk::init not called", x11-default/Wayland via XWayland), patch-by-user-luck vs industrial "vendor ships own patches" control, and industry foot-vote (Chinese Linux desktop apps universally bundle Chromium, avoiding WebKitGTK).
- **Why NOT the A-matrix**: A's middle tier (20.04 via Flatpak) carries a false premise FOR AN EMBEDDED SDK — factories will not repackage a decade-old Qt host as Flatpak to receive our view. Flatpak stays as an optional packaging form for takers, NOT a support tier. The hole between "22.04 native" and "ancient systems → HMI mode" is real and D fills it with an engine, not a distribution form.
- **Size accounting**: Linux standard-mode consumers = industrial all-in-ones / dev machines / large screens (disk-rich); consumer Linux is not the market. Embedded/vehicle platforms run HMI mode (rquickjs lite + self-render, MBs) — untouched by CEF weight. Narrative platform-split: "Win/mac zero-increment; Linux bundles web kernel (~100MB-class)" — the Spotify-class standard answer.
- **Migration path (anti-deadlock)**: transitional = MVP Linux standard mode ships WryBackend-only (22.04+ free win); CefBackend lands as its own slice (weeks-month, cef-rs foundation ruled in D12-add3); at landing, Linux FLIPS to CefBackend default and the wry-Linux branch RETIRES (transition has a stated end; no permanent dual-path matrix on one platform — E rejected for exactly that tax).
- **Consequences for earlier decisions**: D12 draft-bundle CLOSED (additions 1-4 stand: Chrome --app removal, cef-rs foundation, WebViewBackend contract, responder model). CefBackend promotion: from "D12-triggered maybe" to "Linux-required committed slice" (project scheduled post-MVP-core). minEngineVersion/manifest contracts unchanged. D14 matrix gains standard-mode column (below). tech-whitepaper §8 "Flatpak 唯一优雅解" annotated v4.0.2 (valid for standalone apps; superseded for SDK embedding by D16).

## D17: Capability naming = permission unit (2026-10-19, user ruling A)

- Ruling: register_bridge names MUST be `omnilet.<capability>.<method>`; the capability segment IS the permission unit — declaration (manifest), grant (3-layer model), audit log, and API prefix share ONE word, zero mapping tables. Non-conforming names rejected at registration.
- Evidence: five ecosystems converge independently on name-as-permission (Chrome extensions `chrome.<api>` + manifest permissions one-word — most isomorphic: third-party code in host + review + store; Android `android.permission.X`; Web `navigator.geolocation` object=permission; QuickApp `<feature name>` already adopted D5 add5; HarmonyOS `ohos.permission.X`). WeChat's 2-segment `wx.xxx` is the DISCONFIRMING case (name/permission split → dual-table drift is its known audit-rejection pain). Electron free-channels rejected as scenario-incomparable (first-party apps, no third-party governance need).
- Word shape `omnilet.storage.set()` mirrors `chrome.storage.set()` — zero migration friction for extension-ecosystem developers.
- Deferred by design (open, own card someday): business-facing wx.* compatibility SURFACE (migration sweetener vs ecosystem binding — Taro/uni-app precedent), product-compat strategy not naming governance.

### D17 tooling incident note (self-recorded, edit-safety #27 family)

- First append attempt died on a mismatched heredoc terminator (open `D17EOF` / close `EOF`): the unclosed heredoc swallowed ALL following commands (file writes included) into decisions.md. Recovery: git checkout of the single file (last commit state verified first), redo via edit/write tools. Standing rule reinforced: multi-file command sequences MUST NOT chain big heredocs; file content goes through write/edit, bash runs commands only.

## D18: CefBackend pulled forward — Linux line goes straight to final form (2026-10-19, user ruling)

- **Move**: with this dev host on Ubuntu 20.04 (wry/GTK4.1 path uncompilable — D16 transitional lane is moot HERE), the Linux container line skips the Wry transitional and implements **CefBackend directly as the first real WebViewBackend consumer**. WryBackend drops to a Win/Mac-platform slice (Linux wry branch retired per D16; no permanent dual path).
- **Bonus rationale**: contract checked against its hardest consumer first (multi-process/OSR/message-pump) — passing that makes the ten-method freeze real, not theoretical.
- **Dependencies stay pixi single-source (no apt, no sudo)**: gtk3 3.24.52 (conda gtk3 ships headers+.pc — the "dev" split is a Debian habit, conda doesn't have it), cmake 4.4.4, ninja 1.13.2; verified in-env: pkg-config sees gtk+-3.0, conda cmake shadows system cmake (3.31 leak closed). D11 philosophy extended: system-level build deps belong in pixi.lock too.
- **Spike first-verify list (CEF runtime realities, recorded as risks)**: (1) runtime .so completeness (X11 composites/GBM/ALSA — CEF distro bundles Chromium libs; missing ones land in pixi as needed, enumerate via ldd at boot); (2) sandbox helper SUID — standard --no-sandbox posture for containerized/dev hosts, recorded as deliberate: our SECURITY sandbox lives in omnilet layer (D8/D5-add5), CEF's process sandbox = its internal knob not our promise; (3) OSR damage→texture path shape for WebViewParent payload convention (D12-add4 card 2 payload ②).
- **Consequences**: container-core-wry slice REBRANCHED (wry-dependent tasks parked for Win/Mac slice; pure-logic tasks sandbox/demo/protocol stay in play); next planning unit = cef-backend slice (propose→apply); Wry spike question (winit vs tao) re-attaches to whichever backend lands first on a given OS (CEF path needs winit/tao anyway for the window).

## D19: cef-backend slice findings evidence log (2026-10-20, T1-T10 landed; research-artifact entry like D4 — not a decision)

- **glibc / runtime set**: Ubuntu 20.04 (glibc 2.31) + CEF 154 dist coexist — measured, no 2.34 wall for CEF (that wall was WebKitGTK/libsoup-specific, D16). The ldd closure (30+ .so) and desktop-minimal sufficiency live in SDD CEF-04; the conda webkit2gtk-4.1 route is formally dead (CEF-04 boundary).
- **pump numbers**: external-pump shape (CEF-01) — frame arrival measured within the lifecycle example's 40×2ms `pump_drive` bound; **contract extension slots actually exercised**: WebViewBackend gained `pump_drive`/`pump_timeout` (omnilet-webview lib.rs:119/123) — the ten-method freeze plus two pump slots, decided by D18's hardest-consumer measurement, not paper.
- **behavior findings**: `ExecuteJavaScript` dead under headless OSR (SDD CEF-07, canary-proved); OSR black-frame signature = whole-frame alpha=0 (SDD CEF-08); `cef_response.mime_type` bare-type contract (PIT-1) + no URL-escaping inside file content (PIT-2).
- **contract lane authority**: SDD CEF-01..09 is the single source of truth for landed behavior; this entry is an index — numbers/pump shapes are NOT duplicated here to prevent drift.

## D20: T7 injection-leg routing = make the already-wired V8 registration work (2026-10-20, user-adjudicated one by one; 1 card)

- **Ruling A (narrowed definition)**: no new injection route — the official message_router's renderer side already uses **native V8 registration** (`v8_value_create_function` + `window.set_value_bykey`, confirmed by reading message_router.rs:1519+ locally), and `OmniletRph.on_context_created` already forwards callbacks into the router (bridge.rs:117). T7's job = pin down by probe why "cefQuery never appears" (callback not fired / set_value silently failing / the original canary probe was wrong); fix it and the gate goes green.
- **Rationale (mainstream lineage)**: CEF's official router, Electron preload, Tauri v1 init-script, Android addJavascriptInterface — every mainstream player's first leg of JS goes through platform-hook injection; a pure URL bridge face (B) has no mainstream precedent (Tauri v2's fetch is transport only; the facade still relies on injection).
- **Downgrade plans (written down)**: if probes prove V8 registration unworkable in this combination → **B**: fetch transport + facade-vocabulary protocol-level remodel (api-interface-design track); **C** (injection via response-supply rewriting) conflicts in principle with D8's whole-package signature integrity — name kept, not recommended.
- **Impact**: one round of bridge.rs probing; if A works, T7 acceptance (demo storage round-trip) flips green directly, DSL/H5 contracts unchanged.
- **Outcome (2026-10-20, 6f18578)**: A confirmed end-to-end — probes showed cefQuery was installed all along (the old "not present" reading came from probing through the DEAD frame-execute leg); the real blockers were the wrapper's BOTH-callbacks requirement (PIT-3) and eval's null-output-slot short-circuit (PIT-4). T7 acceptance green: bridge_hits=3, echo_roundtrip=true. Downgrades B/C unused; eval result-channel (JS value back to browser) stays as the T7+ WebviewEvent extension work, not a blocker.

## D21: compile-side first-slice adjudication bundle — reactive socket + mixed DSL vocabulary + cross-target delta placeholder + library API entry (2026-10-21, user-adjudicated one by one; 3 cards + 5 form micro-rulings)

- **Background**: brainstorming kicked off the compile-side D5 track; research artifacts = docs/reference/{mpx,glass-easel,kbone,remax}.md (four profiles) + dsl-design-space.md (nine-axis comparison; source-level SHA evidence, uni-app v2/v3 generations measured separately).
- **Card 1 — reactive engine = B, swappable socket**: the engine is orthogonal to the syntax family (mpx running MobX under Vue syntax is the precedent + @vue/reactivity is itself a standalone package). Socket = a three-primitive interface (watch registration / dirty-marking on write / turn notification) with a constant facade vocabulary (reactive/ref/computed/watch); the standard tier plugs in the Vue engine, the lite tier a minimal signal set (later slice), future tiers may rewrite natively (uni-app x precedent). Discipline: an engine swap's semantic-reduction table must be written down and enforced at compile time — no silent crippling (mpx's defineProperty reductions are the positive teaching case). No reopen condition — the socket definition IS the three primitives; widening scope needs a new adjudication.
- **Card 2 — attribute-dimension cross-target syntax = A, not yet**: file overrides (D9) carry MVP cross-target deltas; the copy-drift tax of "one word differs" has not been experienced firsthand, so no syntax tax prepaid. Trigger written down: when drift cost > syntax cost, open a new adjudication; the ol: slot stays reserved.
- **Card 3 — compiler interface = A, library API first + thin CLI**: compileProject(entry, {target}) is the sole main entry; golden tests call it directly, no spawn (same philosophy as the container side's cef_lifecycle); the CLI parameter table is marked "not frozen, finalized after the pipeline settles".
- **Form micro-rulings ×5**: 2a mixed mounting (v- core + ol: extensions + three anti-ugliness disciplines: vocabularies mutually exclusive / ol: never invades the base domain / vocabulary intersection turns CI red; **reopen condition = a major-version refactor with explicit need**, user-added clause); 2b @tap as the primary word + bindtap alias; 2c one-way data flow written down; 3' lifecycle keeps WeChat's original names; 4' .omnilet primary + .vue compatible input.
- **Engineering red lines (dredged up by research, not rulings but admitted to the ledger)**: dead-code elimination must precede any Babel downleveling (mpx's regenerator breaking static elimination, evidenced); the "output has zero #ifdef" invariant is an ordering guarantee, not a placement guarantee.
- **Impact**: dsl-spec.md revised in the same slice (§1 three leftover debts cleared + three-primitive interface section + ol: naming section + trigger records); omnilet-jsengine crate contract gains the three-primitive traits; the first slice's scope unchanged (ultra-thin sample, acceptance = structure + simulate + one manual pass). Next = design presented section by section → spec written → writing-plans.

### D21 same-day amendment (extension form — user challenged post-ruling, research reversed it)

- **Reverses** D21 form micro-ruling 4' (.omnilet primary + .vue compatible): source form becomes **per-page standard split files** (`index.html/ts/css/json + app.json`), no dedicated extension at all.
- **Evidence**: self-invented extensions survive only with a dedicated IDE-plugin team behind them (.vue→Volar, .mpx→mpx-vscode, .svelte→svelte-vscode); .ux (QuickApp) tooling pain is public; .cml died with its author. Taro proves .tsx-level standardness eats the whole tooling world for free. WeChat native is split files — zero migration surprise, AI corpus maximum, output shape 1:1, pipeline drops the SFC-unpack stage.
- **Unaffected**: D10-1 (vocabulary = Vue family) never ruled file form; D21 mixed-vocab v-/ol: ruling, events, one-way, lifecycle all stand. dsl-spec.md rewritten to v0.2 accordingly (§1 split-form + vocab + one-way + socket facade + lifecycle; §5 override rule generalized to all four file types + IR-order red line restated).

## D22: slice2 web/container adjudication bundle — honest hypothesis downgrades + D15-4 reconciliation (2026-10-26, user-adjudicated one by one; 6 cards, all A)

- **Background**: after slice2 brainstorming the spec landed (2843d89); team-mode 4-axis hostile review (arch-consistency / hypothesis-killer / bridge-live-fire / test-honesty, all ultrabrain); overlapping findings consolidated into 6 adjudication cards walked one by one; another ~20 MED/LOW items folded directly into spec revisions without adjudication.
- **Card 1 — v-for splitting = A, three-row parameterization**: splitDirective's hardcoded wx:for-item/wx:for-index now read from the rule-table row (defaults = current strings, WeChat output byte-identical); the hypothesis conclusion is honestly downgraded to **"zero kernel behavior change + one row-field extension"** (spec §0/§2 rewritten in sync; the literal "zero kernel changes" no longer written). The review proved the second table exposes hidden coupling — the D5 hypothesis experiment worked as designed.
- **Card 2 — D15-4 reconciliation = A, self-contained + version guard**: the web package carries its own runtime (a bare browser has no injection surface — the only viable path); the version-mismatch line of defense = the envelope's minEngineVersion field (format ruled in D8-1; the container validates it at load from this slice on); the D15-4 injection model is scoped to the **container-native lane** (the cef bootstrap injection surface), not applicable to static-package consumption; decisions records this as the ruling, D15-4's original text stays untouched.
- **Card 3 — rpx web conversion = A, px-anchored basis**: 1rpx = 0.5px at a 375 viewport, fixed; dsl-spec §4 row 55 changed in the same round (vw/rem keep a reopen trigger); the conversion logic lands in the css generator (rule-table-row driven, basis fixed and recorded).
- **Card 4 — container assertion mechanism = A, echo mode + honest downgrade**: the eval result channel does not exist (lib.rs:499 hardcodes null — D20's deferred item is not repaid early); assertions = pixel lane (non-blank frame) + DOM state read back via bridge echo (cef_lifecycle:123-143 is the proven pattern); red-line 3 downgraded from "text readable" to "non-blank + DOM probe"; "text readable" hangs on the eval-channel reopen trigger.
- **Card 5 — browser tier = A, two layers**: web-vendor bare-vm unit layer (device-detach mode, the daily gate) + Playwright formally wired (devDep + install + proxy routing; one-off ~0.5 task booked as risk debt); this slice's acceptance includes a real-browser tier green (honoring the "zero manual IOU" promise).
- **Card 6 — @tap.stop = A, declare unsupported + register**: the spec states outright "web v1 event modifiers unsupported", deferred minors + reopen trigger (when a fixture need appears → add a rejection gate or a tStop row field); the silent-loss window is registered in writing, not repaid early.
- **Impact**: spec 2026-10-26-slice2-web-container-design.md fully revised (6 cards + items folded straight from the review: probe surface moved to omnilet.storage, responder exactly-once reply, storage directory moved out of the serve root, main.rs [MOD] attribution, manifest generator attribution, onLaunch one-time home mount, hash-pin same-source dual-target tests, cross-table isolation grep probe); dsl-spec §4 same round; writing-plans takes the revised spec as input.

## D23: Agent-governance program adjudicated — full toolchain port + repo-wide English migration (2026-11-06, user-adjudicated one by one; 15 cards incl. 4 expert-panel conflicts)

- **Context**: full predecessor-governance comparison (.refinfo MediaServo / remote_control_host_computer / VisiaEngine) walked as 11 adjudication cards; expert-panel review (5 roles, sequential track, 19 findings: C0/H4/M9/L6) surfaced 4 conflicts, adjudicated as cards 12-15. Complete record lives in `.sisyphus/plans/agent-governance/proposal.md` (adjudication table + panel summary + re-sequenced batch skeleton).
- **Headlines**: full VE-style layered toolchain port (dispatcher + six layer generators, single-source sync/check, neutralization gate); opencode adoption narrowed to mcp segment (12-A — no instructions generator exists in any blueprint); server-github deleted + npm pins locked (3-B); CI governance step on BOTH jobs, materialize-then-gate (4-A/15-A); CMake version from Cargo.toml + FATAL guard (5-A); hosts = Qoder + opencode only, Qoder rule-face PROBE precedes layer shape (6-A + F16, predecessor D35 discipline); pre-commit + CONSTRAINTS.md (7-A); pixi ci/ci-all + python>=3.10 in deps, no fallback chain (8-B/13-A); TRIGGERS.md + inoperative skill labels (9-A); omnilet.sh thin passthrough (10-A).
- **14-B (repo language)**: FULL-REPO English migration — Chinese lives in AI sessions only. Whitepaper gets an EN primary with the ZH verbatim original archived; THIS ruling is the dated D2 addendum (user-voiced, not a silent edit). New memory entries written in English from D23 on; D1-D22 titles+bodies undergo a one-time translation surgery with diff/numbering/ref-assertion protocol (F10). PolyOrch submodule untouched (outside repo boundary). Language gate joins the check chain.
- **Landing**: proposal.md + design.md + tasks.md all complete (2026-11-06, second-pass panel review applied); implementation pending user go; ~5 batches (port → sources+stop-bleeding → hosts+commit-gate → task surface+front door → skill audit+English migration+closeout), each independently stoppable, compile-side mainline preempts at any boundary.
- **Deferred (explicit, never silently dropped)**: serena; CodeBuddy/Trae/claude/cursor enablement; CMakePresets lanes; mdBook; devcontainer; PolyOrch cross-repo memory refs; JS version surfaces; check_promises/check_docs_links ports (P2 register, re-adjudicated when each surface lands).

## D24: Machine anchors bind to stable ids, never to doc wording; contract-doc living face is the EN primary (2026-11-11, user-adjudicated one by one; governance walkthrough cards 1-4)

- **Trigger**: batch 5.3 rendered `docs/dsl-spec.md` in English and `compiler/src/diag.test.ts` went red on a defect-free artifact — its cross-check was bound to Chinese wording twice (`cells[0].includes(entry.form)` to derive ids, and `expect(e.message).toBe(rows[i][1])` asserting the compiler's Chinese copy equals the spec cell). Root-cause class: edit-safety #28 (a check greping translatable prose dies silently when that prose moves).
- **Card 1 (no push)**: 14 local commits (7 compile-side 2026-10-28 + 7 governance 2026-11-09) stay local-only by user choice; the single-copy risk is knowingly carried, 5.6's remote drift experiment stays blocked.
- **Card 2 (CI promise downgraded to fact)**: the sole remote is gitee and no `.workflow/` (Gitee Go) exists, so `.github/workflows/ci.yml` has never executed anywhere. Ruling: keep the file, document the gap honestly — the enforcement face is "pre-commit hook + local full sweep (`pixi run ci-all`)", the drift experiment moves local (`--no-verify` planted drift → `ci-all` must red → revert), and the missing executor is registered as an environment decision (GitHub mirror / Gitee Go both remain open options). Note the compounding evidence: the red in Trigger was exactly the class the never-running `js` job would have caught.
- **Card 3 (stray in-flight work)**: slice-2 Task 9 (first Playwright tier: config + `web-behavior.test.ts` + pin + vitest exclude) is run first and committed only on a real green; running it is authorized, editing it is not; if red, report and re-adjudicate.
- **Card 4 (the anchor fix, option E)**: (1) dsl-spec §2 gains a language-neutral **`Id` column** and that column alone is the doc↔code anchor — no future translation can break it; row set + order are still read from the doc, so T9's "the derivation IS the pin" stands unmodified. (2) **Copy source reverses**: `compiler/src/diag.ts` becomes the single source of the Chinese user-facing diagnostic copy (product output aimed at Chinese DSL authors, never documentation prose); the doc's Why/Replacement columns are English descriptions. The verbatim-equality assertions are replaced by structural ones (id equality + non-empty columns), and the re-anchored check was breakage-probed: renaming one id in the doc turns it red naming that row, restoring turns it green. (3) **Pair semantics refined, not reversed**: a `.zh.md` archive is the frozen migration-time original (authoritative for what was actually said at that date); the EN primary is the living face that subsequent decisions edit — content changes to the whitepaper pair still require a ruling first.
- **Boundary**: applies to doc surfaces read by executable checks. Product-facing Chinese (compiler diagnostics, DSL author wording, runtime rule tables) stays Chinese and stays outside the language gate's scope (unchanged from batch 5.4).
- **Rejected**: reading the zh archive as the machine face (pins a gate to a file that must never evolve, against 14-B); bilingual cells (human cost, enforcement still manual); dropping the doc cross-check (overturns T9 and loses the doc↔code tie); rolling back the dsl-spec migration (reopens GRACE, special-cases one file of seven).

### D24 note (2026-12-14): card 5's condition met — the browser tier ran green

- `playwright test` 6/6 in 3.6 s and vitest 235/235 in the same tree; both logs are tracked under
  `docs/plans/slice2-web-container/evidence/`. The UNVERIFIED label is washed off per card 5's own
  condition, and the tier may now be cited as proof.
- The 2026-11-11 cause recorded here ("`/tmp` turned read-only") was wrong: the real causes were
  Playwright 1.52's ESM loader deadlock under a `type: module` package, a 1.3 MB stub Chromium, and
  two ESM-shaped constructs in the spec. The bisect is in `browser-tier-blocker.md`.

## D25: Agent-governance parity — full toolchain port from the reference lineage (2026-12-14, user-adjudicated one by one; 18 cards)

- **Scope**: bring the agent layer to parity with `.refinfo/MediaServo` (the lineage this repo's
  toolchain came from), borrowing three mechanisms verified in `.refinfo/ms_rtc` (hub precedent) and
  `.refinfo/PolyOrch` (build orchestrator). Documents: `.sisyphus/plans/agent-governance-parity/`.
- **Method**: reference audit → gap register R1-R63 → 10 adjudication cards → five independent
  read-only reviewers → two re-review rounds → 18 rulings. Every reviewer claim was re-verified
  against disk before it entered a decision; three were wrong as written and kept as such in
  `review-panel.md`.
- **Card summary (ruled one by one)**:
  - 1-A role layer: 9 roles + 5 team intents + quota, rendered to both agents faces
  - 2-A config v2: `hosts[]` with surfaces, generated paths derived, readerless list deleted
  - 3-A resident split: `edit-safety` 45.8k → 13.9k resident + 38.0k on-demand cases; three new
    on-demand rules; always-on annex; budget gate
  - 4-A six structural gates (docs links / numbering / promises / memory index / no-parent / scripts)
  - 5-A skills: 17 ports (13 operative, 4 console-track inoperative), `repo-triage` merged
  - 6-A tooling tests + ruff + watchdog
  - 7-A independent from the submodule's layer (no inherit) + drift report + namespace doc
  - 8-A commit-time gates: message shape + memory disposition
  - 9-A MCP depth: real handshake probe + serena seat (playwright seat deferred by F4-A)
  - 10-B env: Windows front door + supply chain; multi-platform manifest deferred to the winmac-wry slice
- **Review forks**: F1-A cap on the instructions list only (18k/17k, the wider set was arithmetically
  unreachable), F1b-A same scope confirmed, F2-B keep the `type(scope):` gate (it is this repo's own
  written convention), F3-A split by irreversibility cost, F4-A playwright seat stays off with its
  launcher fixed, F5-B rotation with thresholds that fire, F6-A keep all 17 skills,
  card 18-B merge docs-links + promises into `gate-prose`.
- **Landed measurements**: resident 24 228 → 17 010 tok; `ci` 5 → 16 members; skills 23 → 40;
  roles 0 → 9; MCP enabled seats 1 → 2 (codegraph + serena, both answering a real `tools/call`);
  unit tests 0 → 52. `cargo-deny`'s first run cleared four advisories by lock bumps, not exemptions.
- **Deviations recorded rather than skipped**: T2.3 superseded (the digest gate already enforces it);
  T4.1 model aliases omitted (not probe-verified); T9.3 re-scoped to a predicate (the ledger's
  C-checks are not self-contained); `design-library` data payload deferred with the console slice.
- **Consequence**: the governance layer is now the enforcement face (hook + `pixi run ci-all`), and
  every gate carries a planted-red proof in the commit that introduced it.

## D26: MCP seats trimmed to the three that are used; playwright seat switched ON (2026-12-14, user ruling)

- **Trigger**: the host MCP list showed six entries with three `Disabled` and no repo record of what
  they were. Two of the three came from the reference lineage's wrappers and one was a remote search
  endpoint, none of them reachable from the repo's single source.
- **Ruling (user)**: the playwright seat must be usable; `local-openspace`, `local-postgres` and
  `websearch` may be removed.
- **Removed**: `local-openspace` (a 95-line inherited wrapper that `npm install`s `openspace-mcp` on
  first run — an unpinned install at startup, the exact shape review #16 forbids, and it was never
  enabled), `local-postgres` (needs `POSTGRES_MCP_CONNECTION_STRING`; this repo has no database until
  the console slice, so it could only ever be a disabled line), and the `websearch` remote entry
  (proved redundant: a live query answered while that entry was `enabled: false`, so the tool is
  OpenCode's own, not the MCP's). Both dead launchers are deleted with it.
- **Switched on**: `local-playwright` moved INTO `.agents/mcp.json`, so the host entry is generated and
  `gate-mcp` probes it like the other two — 25 tools and a real `browser_find` answer, not just a
  process start. `scripts/mcp-servers.json` keeps the pin (`@playwright/mcp@0.0.82`).
- **Supersedes** review fork F4-A's "seat stays off": that fork was protecting against citing an
  unproven browser TEST tier, and the seat's ability to answer was never the problem. **D24 card 5
  still stands** — the browser test tier stays labelled unverified until a green run, and enabling the
  seat does not launder it.
- **Consequence**: three seats on the same source→generate→gate path, `mcp status`/`mcp setup` cover
  all three, and the host no longer carries hand-maintained MCP entries that no gate could see.

## D27: Whole-repo English boundary — scope widened from "tracked prose" to every tracked byte (2026-12-14, user ruling)

- **Trigger**: a standing constraint was requested — the project is English throughout, Chinese only
  in AI-session interaction. That boundary already existed as C4 (D23 ruling 14-B), so the real
  question was not "add a rule" but "how far does the existing one reach".
- **Measured gap**: `language-gate` scanned 192 files and its predicate was `*.md` under `docs/`,
  `.agents/` and the root only. Outside it sat four live surfaces: `crates/omnilet-container/SDD.md`
  (62 of its 83 lines Chinese, while AGENTS.md calls it the single source for CEF behavior),
  `compiler/README.md` (the human-review runbook), `.sisyphus/plans/` (C4 has named plan artifacts
  since D23, and the gate never read them), and 38 Chinese comment lines across `compiler/**` plus
  `crates/omnilet-patch`.
- **Ruling (user, option A)**: amplify C4 in place rather than add a second convention, and widen the
  gate to match the wording — one rule, one enforcement face. A second entry for the same boundary is
  how a settled question reopens (C3).
- **Landed**: C4 rewritten with five functional exception classes named; `language-gate` corpus
  192 -> 359 files (`crates/`, `compiler/`, `.sisyphus/` + comment lines in tracked source/config,
  with a `shortcut:` note for trailing comments); `gate-prose` keeps the narrow `prose_files()`
  corpus, because a probe over the widened set produced 47 findings on records that are correct AS
  records (PIT-9's class); SDD/README/plans/38 comments translated, with ids, dates, hashes and
  measured assertions preserved.
- **Corrected in passing**: `SDD.md` cited `examples/cef_lifecycle.rs`, which does not exist (real
  path `crates/omnilet-cef/examples/cef_lifecycle.rs`) — invisible for two months because `crates/`
  was outside every gate's corpus.
- **Kept Chinese, by class**: compiler diagnostic copy (79 lines, product output for Chinese DSL
  authors), skill trigger phrases (the routing function), ledger ruling quotations, the 17 dated
  profiles + dated snapshots + `.zh.md` originals, and the product name 万应.
- **Proof**: one planted red per new leg (a Chinese line in `crates/**/*.md`, a Chinese `//` comment
  in a `.rs`) each returns rc=1 and the restore returns 0; language-gate 359 files green, gate-prose
  192 files green, compiler suite 235/235, ci-all 16/16, resident budget unchanged.

## D28: Docs tree reorganized — plans get one home, one shape, one status source (2026-12-14, user-adjudicated one by one; 6 cards)

- **Trigger**: the docs tree was asked to be tidied against the sibling project's model
  (`.refinfo/ms_rtc/docs`, whose rule set is `.agents/shell/docs-convention.md`, C45). The living
  documentation itself was not the problem — the plans were: three homes, two naming laws, two shapes.
- **Measured before ruling** (2026-12-14): `.sisyphus/plans/` 18 tracked files / 2367 lines in
  slug directories carrying proposal+design+tasks; `docs/superpowers/` 4 tracked files / 1542 lines
  in date-prefixed single files; `.omo/plans/` 9 untracked shadow copies, of which 3 had diverged
  from `.sisyphus` (which was the newer side every time); `status.md` anchored the "Playwright tier
  never ran green" statement on `.superpowers/sdd/**`, a directory whose own `.gitignore` is `*`, so
  no clone could read it. Checkbox counts already disagreed with reality: parity showed 3 unchecked
  against a recorded 59/59 green, compile-slice1 showed 0 unchecked against an open human-review tier.
- **Rulings (user, one by one, all six walked as cards)**:
  - F1 shape = **B'**: one `PLAN.md` main document, `design.md` / `tasks.md` / `evidence/` only as
    attachments when length earns them; three co-equal documents may not be created again.
  - F2 language = **A**: the four Chinese legacy plans move verbatim and join a permanent record
    exemption; **new plans are English** (C4 unchanged, no new exception class for future writing).
  - F3 naming = **B**: directory = slug, no date prefix; the date lives in the index and the header.
  - F4 archiving = **B**: delivered plans `git mv` into `docs/plans/_archive/`; "delivered" is judged
    by the status header and the index table, **never** by checkbox counts (they are a progress bar).
  - F5 tool directories = **B**: delete `.omo/plans/` shadow copies, distil slice2's never-green
    statement into its plan directory, revoke the `.sisyphus/plans` tracked exception.
  - F6 `docs/agents/` = **A**: leave the single file; build `docs/modules/` once, when the A15-A20
    design documents land as a family rather than moving one file twice.
- **Why the reference model fits**: PEP / Rust RFC / ADR are one artifact with a status field; Kubernetes
  KEP is a directory with a `README.md` main document plus machine-readable metadata plus optional
  design attachments; OpenSpec's three co-equal files exist because its tooling writes each one
  mechanically — a tool contract, not a reading contract. Every system has one canonical document.
- **Mechanism chosen (stricter than the ruling's minimum)**: the language-gate exemption covers
  `docs/plans/_archive/**` plus a frozen one-line-per-file list of the four migrated documents, so
  live plans stay gated and "new plans are English" becomes a machine fact. `gate-prose` excludes
  `docs/plans/**` — plan records cite the counts and paths of the day they were written, and live
  plans cite paths that do not exist yet (same measured basis as D27's 47-finding probe).
- **Ordering (load-bearing)**: gate admission lands BEFORE the records move. Doing it after means the
  move commit is red, and the fix available at that moment is weakening a gate.
- **Plan of record**: `docs/plans/docs-tree-reorg/PLAN.md` — itself the first plan in the new shape;
  three slices (gate admission / the move / cleanup+closeout); execution gate **not opened**.
- **Not done here (declared, not implied)**: no plan text rewritten or translated; C10 (placement
  matrix) lands with the gates that enforce it; `docs/agents/` untouched; `.omo/run-continuation/`
  untouched; the parity plan's 3 unchecked boxes recorded as an open item rather than resolved.
- **Amendment 2026-12-14 (four-role panel + two more cards)**: the panel reviewed the plan and returned
  1 fail / 3 pass-with-conditions, 17 merged findings after dedupe. Two were structural and went back to
  the user as cards:
  - **F-A (ruled A)**: the record exemption is a **named list of three files**, no `_archive/**` wildcard
    (a wildcard would legalize any future Chinese plan the moment it is archived, breaking F2 inside one
    release cycle). Measured CJK characters: compile-slice1 plan 1963, its design 2334, slice2 plan 3952,
    slice2 design **0** — so three files, not four. Second half of the ruling is a writing rule: plans
    cite ruling ids (D-numbers) instead of pasting Chinese text; the original words live in this ledger,
    which is already a FUNCTIONAL file.
  - **F-B (ruled A)**: the prose corpus exclusion covers **plan directories only**
    (`docs/plans/<slug>/**`); `docs/plans/README.md` and `docs/README.md` stay inside the corpus. The
    exclusion that landed mid-review (`a164f9c`) was the right motive at the wrong scope — it un-guarded
    the one live file in the new home.
- **Panel findings that changed the plan's substance** (v1 -> v2): five program directories would have
  arrived without a `PLAN.md`, leaving the "status header" half of F4 with no home; `.superpowers/sdd`
  holds 454 lines of per-task reports that are **not** regenerable, so they are moved rather than distilled;
  `scripts/mcp-cli.py:10` and `scripts/skills-links.py:18` cite `.omo/plans/2026-10-28-*.md` paths that have
  never existed in this repo (a dead pointer, not a reason to keep the shadow copies); the resident budget
  had 214 tok of headroom, so the placement matrix goes to `docs/AGENTS.md` (on-demand) and `conventions.md`
  gets a four-line pointer; and the plan's own acceptance arithmetic was wrong (moving files inside `ROOTS`
  is count-neutral, not minus 18).
- **Revised plan of record**: `docs/plans/docs-tree-reorg/PLAN.md` v2 carries the disposition table — every
  merged finding mapped to the step that closes it. Execution gate still **not opened**.
- **Corrected by v3 (2026-12-14, after a second four-role panel; all four returned fail on v2)**:
  - The v2 rescue step was built on `.superpowers/sdd/**/*.md` (8 files, ~454 lines). Those files vanished at
    17:05 inside the review window; the directory is gitignored, so nothing in git can show or restore them.
    PIT-17 records it. The fact they supported — the Playwright tier never ran green, with its measurements —
    already lives in `status.md` item 6 and needs no external file.
  - Exemption, stated once and correctly: a `RECORD` class of **three exact path literals** wired into
    `language-gate.main()` (list + branch + `exempt` dict + summary), **no `_archive/**` wildcard**; prose
    exclusion covers plan **directories** only, so `docs/plans/README.md` and `docs/README.md` stay in the
    corpus. Any sentence elsewhere in this entry implying a wildcard or four files is superseded by this one.
  - The index has **eight rows** (4 live + 4 archived; this plan is one of the four live). The five new `PLAN.md` headers belong to
    the five program directories, including the two archived ones — v2 named the two directories that already
    arrive with a `PLAN.md`, which would have overwritten a 995-line record.
  - Operations total **29** (22 `git mv` + 5 headers + 2 indexes); the budget measures 17 824 / 18 000
    (176 tok), not 17 786 / 214.
  - `.omo/plans/container-core-wry/design.md:35` holds the only verbatim copy of a user ruling; it is appended
    to the D9 entry before the shadow copies are deleted. The RECORD list stays at three.
- **Third card set, same day (ruled one by one, all A)**: **R1** the three RECORD files accept English edits
  only from 2026-12-14 (the exemption covers what was written, not what will be written; a new quotation goes
  into this ledger, never into a plan). **R2** `agent-governance` is archived as
  `superseded by agent-governance-parity` with its 14 open boxes left untouched — 10 were completed by the
  later programs, 1 was downgraded by D24 (the CI drift leg has never run), 1 awaits the user's whitepaper
  pair review, and 2 are scope guards ("crates untouched", "TS sources untouched") that no one can tick.
  **R3** the two shipped scripts citing `.omo/plans/2026-10-28-*.md` lose the citation instead of gaining a
  replacement document: those files never existed here, and each docstring already states the rules it cites.
  Net effect on the plan of record: `docs/plans/` holds 4 live + 4 archived directories, still eight index
  rows.
- **Fourth card set, same day (ruled one by one, both A)**: **C1 landing shape** = three commits (S1 gate
  wiring, S2 the move, S3 cleanup), each carrying its own proofs, because this program's two failure modes —
  a gate judged wrong and files moved wrong — need separate evidence to localize. `revert` granularity is the
  second reason; PIT-13 (a lockfile that never got staged, development tree green / clone red) is the
  precedent against doing it in one commit. **C2 evidence placement** = all 8 recovered files into
  `plans/slice2-web-container/evidence/sdd/`, with the plan header plus the index as the only status source;
  a `progress.md` promoted to a plan root would be a second status surface, which is the defect F4 exists to
  remove.
- **Fifth card (F-A2, ruled A, 2026-12-14, found during S2 execution)**: moving the 8 slice-2 evidence files into
  the repo turned `language-gate` red on 64 hits — they are the Chinese task briefs and reports of that round,
  and no ruling had said which class they belong to. Ruled: they join `RECORD` **by name**, bringing the list to
  eleven files (three plans + eight evidence), and an evidence directory never inherits the exemption — a new
  file in it must be named in the same commit. This is the first gap three review panels could not see, because
  they simulated the move while the evidence was still untracked and therefore outside every corpus.
- **Program closed 2026-12-14**: S1 `8bb848e`, S2 `79da79b`, S3 `4be2a0a`, accepted on a fresh clone of `4be2a0a`
  (`agent-sync` + `ci` = 23 checks green, 8 `PLAN.md` resolved under `docs/plans`). `language-gate` 449 files with
  **11 record** / 18 historical; `gate-prose` 190; tracked tool state = `.omo/omo.jsonc`; resident budget
  17 978 -> 17 125. The plan moved to `docs/plans/_archive/docs-tree-reorg/` in the same commit that closed it.
- **S1 landed 2026-12-14** (commit 1 of 3): `language-gate` gains a `RECORD` class of three exact paths and a
  `record` counter in its summary line; `prose_files()` now excludes plan **directories** only, so
  `docs/plans/README.md` and `docs/README.md` are back inside the prose corpus. Proofs, each run in place
  before the commit: a Chinese line in a live plan directory -> rc=1; the same file admitted by name ->
  rc=0 with `1 record` in the summary; a broken link in `docs/plans/README.md` -> `gate-prose` rc=1.
  Baseline unchanged at 360 scanned / 192 prose files.

## D29: Permission granularity is the capability word; a hot update's new capability prompts on first use (2026-12-14, user ruling; audit item A19)

- **Trigger**: the 2026-12-14 doc audit found the product definition promising grants "at app, page, and
  API granularity", while the adjudicated model (D5-add5 layer 3 + D17) has one capability word and
  explicitly rejects per-API prompting. "Page granularity" exists nowhere in the ruling, and re-consent
  after a hot update had never been ruled at all (zero hits for re-consent/escalation in the tree).
- **Ruling (user)**:
  - the **capability word** is the authorization unit — declaration, grant and audit share it (D17);
  - the prompt is raised at **app granularity**: one prompt per app per capability, never per call;
  - a signed manifest may add a capability the installed version lacked; the update **applies** rather
    than being held, and the new capability **prompts on first use** — until granted, the call is
    refused (fail-closed at the capability boundary).
- **Rejected alternatives**: holding the update (ties permission changes to delivery, against D8-5's
  first law that the running version keeps running); silent carry-over (a signed package would grant
  privileges the user never consented to — WeChat/FinClip inherit silently, and this ruling
  deliberately does not follow them).
- **Landed**: `docs/dsl-spec.md` §9 (granularity + hot-update paragraphs); `docs/whitepaper.md` carries
  an errata note under the permission bullet, with the `.zh.md` original untouched (D2 — verbatim user
  text; the note annotates the rendering, it does not reword the definition).
- **No new mechanism**: the fail-closed point is the existing capability boundary
  (`omnilet.<capability>.<method>` registration, D17) — no wire change, no new event.

### D29 correction note (2026-12-14, expert panel; appended — the body above is unchanged)

- **The "No new mechanism" line is false and is withdrawn.** It claimed the fail-closed point already
  exists at the `omnilet.<capability>.<method>` boundary. That boundary validates the NAME SHAPE only
  (`crates/omnilet-cef/src/lib.rs:560-577`); dispatch looks the method up in a process-global registry
  and invokes it with no grant, no declaration and no app identity — `_browser`/`_frame` are discarded
  (`crates/omnilet-cef/src/bridge.rs:41-58`). A name-shape check cannot refuse an ungranted call.
- **What D29 therefore requires**: a grant store, a prompt channel, and a first-use interception point
  in front of dispatch. None exists today. Registered as open item **P3 (permission lane)**.
- **What survives unchanged**: the granularity ruling itself — capability word as the authorization
  unit, app-level prompting, never per-call, and "the update applies rather than being held".
- **Panel provenance**: correctness + security officers falsified the line with file:line; the evidence
  officer classified D29 as a ruling rather than a false fact. Both readings are kept: D29 IS a ruling,
  AND one sentence inside it made a falsifiable claim about code that turned out to be false.
- **Still unruled (do not infer)**: how D29's first-use prompt interacts with D5-add5's sensitivity
  tiers (low-sensitivity = grant on declaration; enterprise host = auto-grant). Walked separately.

### D29 scope note (2026-12-14, panel card 3; appended)

- **Tier model wins on whether to prompt.** D29's "prompts on first use" is narrowed to: a capability
  added by a hot update is **never silently inherited**; whether a prompt is raised is decided by
  D5-add5's layers (low-sensitivity = grant on declaration; enterprise host = auto-grant; high-sensitivity
  = prompt). Reading D29 as "always prompt" would have overturned D5-add5 without saying so.
- **Still unruled, registered not decided**: grant state on rollback/downgrade to a version declaring
  fewer capabilities; remove-then-re-add of a word; semantic expansion of an already-granted word;
  and the absence of a signed `appId` in manifest v1 (identity is the package directory name today).
  All four are inputs to open item P3, and are listed in architecture §6-b's "not yet ruled" cells.

## D30: Package signing — detached signature over the shipped bytes, ring, and a labelled dev key (2026-12-14, user-adjudicated one by one; cards 6-7)

- **Trigger**: the expert panel found zero signature verification in the tree while C3 ("tampered
  samples always rejected") is a release red-line, and the manifest's `signature.value` was the
  base64 of the word "demo". Before any code, one thing was undefined: **which bytes are signed**.
- **F1 — detached signature (user ruling C)**: sign the exact bytes of `manifest.json`; the signature
  moves to `manifest.sig` carrying `algorithm`, `keyId`, `value`. Rejected: JCS/RFC 8785 canonical
  JSON (needs a byte-identical implementation in TS and Rust — the exact place two sides drift) and
  a custom deterministic text payload (a second format to keep documented and aligned).
- **F2 — `ring`**: already in `Cargo.lock` at 0.17.14 as a transitive dependency, so a direct edge
  adds zero crates, and it supplies both Ed25519 verification and SHA-256. Node's built-in `crypto`
  signs on the compiler side (measured: 64-byte signature, verify true), so no TS dependency either.
- **F3 — dev key (user ruling A)**: a TEST-ONLY keypair is committed so a fresh clone still runs the
  documented `--dir examples/demo-app` smoke and the browser tier's container leg; a release build
  must receive a production public key from outside the repo or refuse to start, enforced by a
  machine check. Rejected: zero keys in the repo (breaks every documented load path until a signing
  script runs) and optional verification (violates fail-closed and C3).
- **Schema consequence**: `signature` leaves manifest v1 and a `manifest-sig` schema is added. The
  only consumers are in this repo (compiler emits, container reads, rule-schema validates) and all
  three move in the same slice; `schemaVersion` stays 1 because nothing was ever shipped to an
  external consumer. This amends D8-1's frozen field list and is recorded here rather than silently.
- **Not decided here**: production key custody (KMS/HSM, D8-2) belongs to the console slice (E2);
  dual-key rollover needs the verifier to honour `keyId`, and this slice pins one dev key and
  records the second slot as unimplemented.
- **Plan of record**: `docs/plans/package-signature/PLAN.md` (five slices, execution gate closed).

## D31: Skill tree aligned with the OpenDIADS donor — 10 ported, 6 retired, 22 hardened (2026-12-15, user-adjudicated one by one; 8 cards)

- **Context**: the skill tree (40 skills) had drifted from the OpenDIADS reference
  (`.refinfo/OpenDIADS/.agents/skills`, 33 skills). A read-only audit found three defects:
  (a) **dead internal pointers** — `.agents/rules/rust/{coding-style,security,patterns,testing}.md`
  cited `rust-patterns` and `rust-testing`, neither of which existed; (b) **donor-only skills with
  real value** — `skill-authoring`, `decision-lenses`, `repo-triage`, `rust-engineering`, and the
  donor's quality scaffolding (Rationalizations / Red Flags / Verification) that this repo's skills
  mostly lacked; (c) **skills with no substrate here** — 5 `openspec-*` skills for a CLI and
  `.openspec/` tree this repo does not have (D28 settled the plan shape as `PLAN.md`), plus
  `review-hardcode`, a 535-byte alias of `security-hardening`.
- **Decision** (8 cards, all adjudicated): **port 10** (`rust-patterns`, `rust-testing`,
  `rust-engineering`, `skill-authoring`, `decision-lenses`, `brainstorming`, `writing-plans`,
  `executing-plans`, `repo-triage`, `repo-audit`); **retire 6** (5 `openspec-*` + `review-hardcode`);
  **harden 22** same-name skills with Rationalizations / Red Flags / Verification. Card 5 ruled
  `repo-audit` in **with an explicit boundary** — it hands the `.agents/` tree to `ecosystem-scan`,
  the docs corpus to `doc-audit`, and code quality to `ponytail-audit`, and fills only the gap it
  owns (scripts, structure, test orphans, the gate census). Card 8 ruled all 22, not a subset.
- **Supersedes**: the 2026-12-15 earlier ruling ("do not port" the superpowers trio
  `brainstorming` / `writing-plans` / `executing-plans`). That ruling judged the *plugin* versions
  as redundant against existing skills; card 6 re-judged the *OpenDIADS-rewritten* versions, which
  are localised and mechanism-preserving, and ruled all three in. The earlier state is not deleted —
  it is superseded here, openly.
- **Alternatives rejected**: (1) keep the 6 retired skills as `inoperative` — rejected, because their
  substrate does not exist and an inoperative marker implies "waiting for a slice", not "never
  applicable"; (2) copy the donor files verbatim — rejected, every donor file names OpenDIADS
  internals (kernel/bindings/HAL specs) that would be dead pointers here; each of the 10 was
  re-scoped to this repo's real surfaces (crates, compiler/runtime/packages, pixi gates, D28 plan
  shape); (3) port the superpowers trio from the plugin cache — rejected in favour of the donor's
  localised rewrites.
- **Consequences**: skills **40 → 44** (6 retired, 10 added; 4 of the 44 are inoperative on the
  console track). `rust-patterns` / `rust-testing` dead pointers cleared — those rule files now
  resolve. The three quality sections are now present in all 22 shared-name skills. Skill-description
  token cost in the resident prompt grows; the resident memory budget is unchanged (skill bodies are
  on-demand, only descriptions size the routing surface). 10 new `TRIGGERS.md` rows added; check 9
  (both rot directions) green.
- **Evidence**: `python3 scripts/skill-lint.py` → `✓ 44 skill(s) clean`; `agent-sync` rewrote the
  `SKILL.md` and `AGENTS.md` registries; `pixi run ci-all` → `0 red / 16 check tasks`; resident
  `17 360 / 18 000`; zero remaining references to the 6 retired ids outside archives. PIT-19 records
  the removal-discipline lesson this ruling applied.

## D32: D31 follow-up — active-plan dead pointers fixed, brainstorming visual + spec self-review restored (2026-12-15, user-adjudicated one by one; 2 cards)
- **Context**: two leftovers from the superpowers plugin removal and D31 card 6. (a) Both active
  plans still pointed at removed plugin skills and at `docs/superpowers/specs/...` paths that D28
  had moved to `docs/plans/<slug>/design.md`; PIT-19's sweep stopped at `.agents/` and the
  registries and missed active plan headers. (b) D31 card 6 ported the donor `brainstorming`
  SKILL.md without the visual-check section and the spec self-review / reviewer prompt its
  upstream ships alongside.
- **Decision** (2 cards): card 1 = A — repoint `docs/plans/compile-slice1/PLAN.md` and
  `docs/plans/slice2-web-container/PLAN.md` headers to `parallel-subagent-delivery` /
  `executing-plans` and each plan's own `design.md`. Card 2 = B — restore the visual-check rule
  (re-scoped to the `local-playwright` MCP plus text/ASCII sketches, no donor web server), the
  spec self-review checklist, and a localised `spec-review-prompt.md` attachment under
  `.agents/skills/brainstorming/`. Option C (the 1,432-line donor visual-companion scripts) was
  declined: it conflicts with the skill's "No donor scripts" line and carries the upstream
  telemetry/logo fetch.
- **Consequences**: brainstorming SKILL.md gains a Visual check section and spec self-review step
  plus one small attachment; both active plan headers resolve to real skill ids and files. No
  code changes, no gate weakened.
- **Evidence**: `python3 scripts/skill-lint.py` -> 44 clean; `agent-sync` rc=0; `pixi run ci-all` ->
  16/16 green (all gates, no early exit); resident budget 17 591 / 18 000; `grep -rn 'superpowers:'
  docs/plans` returns nothing in active plans.

## D33: Docs tree English-only and reference-repo shaped (2026-12-15, user ruling)
- **Context**: `docs/` held 78 files, 36 with Chinese (2,006 lines): 8 `*.zh.md` pairs (D2 authority), 17 profiles under `reference/` (HISTORICAL), 9 plan/evidence records (RECORD), plus 万应 in the whitepaper and one Chinese word in `docs/AGENTS.md`.
- **Decision** (user 2026-12-15): option A — translate all Chinese profiles and records to English, delete the `.zh.md` pairs after their English counterparts stand alone; adopt the reference-repo tree: `contracts/` (`dsl-spec`, `devtools-spec`, `test-matrix`), `acceptance/` (`mvp-checklist`), `modules/` (index only), `governance/` (`governance-surfaces`), `reference/` English, `plans/` unchanged (D28).
- **Supersedes**: D2's pair authority for `docs/`; the docs/ entries in language-gate's FUNCTIONAL (`docs/*.zh.md`), HISTORICAL (`docs/reference/*`) and RECORD (11 paths) are retired empty. Originals remain in git history.
- **Consequences**: docs is English-only; C4 exceptions keep product data, verbatim quotations, product name outside docs, pre-C2 formatting. Plan `docs/plans/docs-english-restructure/`.
- **Landed 2026-12-15**: `c450184` D33+8 pairs removed; `3d5fe9e` contracts/acceptance/modules/governance moves+pointer sweep; `8a65da2`/`e5e54a1`/`e2f4a29` 17 profiles translated; `2fcff4c`/`ca08a56` 9 plan/evidence records translated; `789c66b` docs exemptions retired empty. Evidence: language-gate 453 scanned (0 historical, 0 record), gate-prose 188, compiler 235/235, `ci-all` 16/16, fresh clone rc=0 (23 checks), budget 17 735 / 18 000. Plan archived under `docs/plans/_archive/docs-english-restructure/`.

## D34: Agent-governance hardening — reference-repo parity across config, models, MCP, gates, memory, language, roles, skills, and cleanup (2026-12-16, user-adjudicated one by one; 10 cards + 8 re-review corrections, all A)
- **Context**: read-only analysis of `.refinfo/MediaServo`, `.refinfo/ms_rtc`, `.refinfo/OpenDIADS`, and `.refinfo/PolyOrch` against the current agent-governance layer produced 11 findings across host configuration, model assignment, MCP launchers, repo-audit coverage, truth gates, memory ledger hygiene, language gate markers, role guidance/quotas, skills, and documentation cleanup. Ten original cards were presented one at a time on 2026-12-16 and all were ruled A; a follow-up adversarial re-review produced 8 correction cards, also all ruled A. Full analysis and ruling text are recorded in `docs/plans/agent-governance-hardening/design.md` sections 4 and 6, and the implementation steps in `docs/plans/agent-governance-hardening/PLAN.md`.
- **Decision** (10 cards, all A): card 1 — harden the host config with current OpenCode v2 keys (`policies`, `permissions`, `compaction`, `watcher`, `references`, `skills`, `default_agent`, five commands) and retire deprecated keys (Task 2). Card 2 — default model `new-api/max`, five implementation roles on `new-api/max`, four review/build roles on `new-api/flash`, retire the tier document (Task 3). Card 3 — unify MCP launching on a pinned isolated-cache launcher with a shared installer and `--isolated` for Playwright (Task 4). Card 4 — rebuild `repo-audit` with corrected gap checks, a 2D nine-asset inventory, a 3D increment table, a gatekeeper log, and a mechanical report script, and retire `ecosystem-scan` (Tasks 5 and 13). Card 5 — add citation, ruling-evidence, and summary-promise gates and fix predecessor-number comments (Tasks 6 and 7). Card 6 — enforce the existing memory rotation thresholds through gates, fix pointer-boundary accounting, rotate the decisions ledger, and add a large-index gate (Task 8). Card 7 — switch the language gate to per-line CJK markers with a self-test, and add missing gate bite proofs plus an `omnilet.sh` entry-contract test (Tasks 9 and 10). Card 8 — fix dangling role guidance, add a machine-readable quota table and gate, and port governed self-evolution, execution discipline, and multi-session single-writer rules within the resident budget (Tasks 11 and 12). Card 9 — port the observability skill and harden skill-lint lifecycle checks (Task 14). Card 10 — clean up documentation drift, wire `scripts/sign-package.mjs`, update governance surfaces, and resolve the yanked `serde_derive` lock entry (Tasks 15 and 16). Re-review corrections: gate-adding tasks sync the governance surface map and member counts; rotation derives moved ids from the execution-time dry-run; the citation gate excludes plan record directories; Task 12 caps net resident additions to measured headroom; one shared MCP installer serves host launch and setup while tests compare resolved arguments; the entry-contract test isolates HOME and PATH; the CJK migration baseline is computed at execution and includes code comments and the new skill; cleanup wording reflects the real `sign-package.mjs` CLI and named tasks versus pixi passthrough commands.
- **Consequences**: new gates will enter `ci` (final target 22 members), model aliases are fixed to `new-api/max` and `new-api/flash`, MCP moves to an isolated pinned launcher, `repo-audit` is rebuilt and `ecosystem-scan` retired, the decisions ledger is rotated at execution time, and cleanup is tracked through the plan. No product-code behavior changes are in scope except the lockfile resolution.
- **Evidence**: the reference inventory and gap analysis live in `docs/plans/agent-governance-hardening/design.md`; the executable task list lives in `docs/plans/agent-governance-hardening/PLAN.md`; the entry-state checks are `pixi run gate-numbering`, `pixi run rule-ref`, `pixi run gate-memory-budget`, and `pixi run agent-sync`. The baseline recorded at planning time was `pixi run ci-all` 15/16 with `gate-cargo-deny` red from yanked `serde_derive 1.0.229`, resident budget 17,818 of 18,000 tokens, 44 skills, and 9 roles.

## D35: Code-review findings on agent-governance-hardening — four fixes adjudicated A (2026-12-16, user-adjudicated one by one; 4 cards)
- **Context**: a code review of the 18 unpushed commits `513680a..82aa620` found one blocking MCP cache recovery defect and three smaller hardening/documentation issues. All four were presented one at a time on 2026-12-16 and ruled A; implementation has not started yet.
- **Decision** (4 cards, all A): card 1 — add an explicit repair mode to the shared MCP installer for `mcp setup` and verify both installed version and `.bin` existence; host launch still fails closed on pin drift. Card 2 — make the quota gate accept both bullet-list and standalone backticked members in a `## Members` section, deduplicate names, and fail closed when the section has content but no recognized members. Card 3 — make skill-lint strip YAML inline comments outside quotes so migrated line markers do not pollute `description` values. Card 4 — correct the stale `.github/workflows/ci.yml` comment to describe the isolated `.cache/mcp/<name>` install prefix instead of root `package.json` writes.
- **Impact**: implementation touches `scripts/mcp-install.mjs`, `scripts/mcp-cli.py`, `scripts/test_mcp_gate.py`, `scripts/check-quotas.py`, `scripts/test_check_quotas.py`, `scripts/skill-lint.py`, `scripts/test_skills_surface.py`, and `.github/workflows/ci.yml`. Gate membership and the 22-member `ci` chain stay unchanged; the review findings should be fixed before pushing these commits.
- **Evidence**: review report against HEAD `82aa620`; `pixi run ci-all` reported 0 red / 22 check tasks and `git diff --check` passed. The MCP recovery defect was reproduced with a temporary fixture: shared installer raised `PIN_DRIFT` on version mismatch and returned a prefix with no `.bin` when the version matched.

### D35 addendum (2026-12-16): four fixes landed

- MCP repair mode + binary check, quota member parsing, YAML comment stripping, CI comment; evidence: `scripts/test_mcp_gate.py`, `scripts/test_check_quotas.py`, `scripts/test_skills_surface.py`, `pixi run ci-all`.
- Re-review card 1/1 (duplicate setup hint): A — error message states problem; callers print hint once; landed.

## D36: MVP roadmap plan — four adjudications and provider-based two-tier test lab (2026-12-17, user-adjudicated one by one; 4 cards + accepted optimal design)

- **Context**: after the rendering reference-library addition, the user asked for current-state analysis and a comprehensive phased plan with automated development/acceptance including UI and E2E tests. Four option cards were walked one by one; a follow-up analysis compared multi-platform simulation approaches and the user accepted the provider-based two-tier design ("optimal solution").
- **Cards (all ruled 2026-12-17)**: card 1 (HMI scope) A — full HMI self-draw stays post-MVP as Track H; 21-entry MVP checklist unchanged. Card 2 (Linux first window host + UI surface) C — <=1-day spike with pre-registered rule comparing OSR+winit vs CEF native window, implement winner. Card 3 (mobile order) A — Android first (4a), then iOS (4b); confirm macOS build/test resource before 4b. Card 4 (cross-platform/CI) C — local containerized Linux gates are immediate hard gate; platform machines/runners required per phase; no verified claim without a real run.
- **Follow-up design**: provider-based two-tier test lab — one scenario layer with native per-target providers; Tier 1 general non-Apple providers (linux-container, qemu-linux, android-emulator, qemu-windows/windows-runner); Tier 2 Apple-hardware lane (apple-local/apple-remote); no Linux-QEMU macOS path; T3-sim results never tick T4 real-device boxes.
- **Evidence**: `docs/plans/mvp-roadmap/PLAN.md` (baseline, adjudications table, Track T analysis/diagram); `docs/plans/README.md` index row; measured host facts 2026-12-17 (`/dev/kvm` present; qemu/adb/emulator absent; 12 CPUs, ~11 GiB RAM, ~373 GiB free).

## D37: Phase 2 pre-phase adjudications — seven cards, all A (2026-12-17, user-adjudicated one by one)

- **Context**: Phase 2 kickoff walk of deferred P3/P2/P1 items and G6, before any Phase 2 code; all seven cards ruled A; execution gate stays closed.
- **Rulings**: card 1 — manifest v1 requires signed `appId` (no version bump; old packages without it fail closed; re-sign fixtures/demo). Card 2 — grants are sticky per (appId, capability word), independent of version; survive update/rollback/downgrade/remove-re-add; semantic expansion needs a new word. Card 3 — MVP implements host decision callback only; no built-in prompt dialog; exclusion unchanged. Card 4 — launch supervisor records attempts + ready marker; 3 consecutive pre-ready failures roll back. Card 5 — per-app state file is truth; JSON status query; local JSONL events; named errors; dry-run mutates nothing. Card 6 — primary relocatable tar.gz install tree + dependency manifest, optional deb from same tree. Card 7 — freeze measured single-distro floor (Ubuntu 20.04 x86_64); other distros/architectures stay unmeasured; named missing-dependency error.
- **Impact**: supersedes earlier "not yet ruled" P3/P2/P1/G6 wording; full table in `docs/plans/mvp-roadmap/PLAN.md` (adjudications 6-12).
- **Evidence**: 2026-12-17 walkthrough; roadmap write-back same turn.

## D38: Phase 3 pre-phase adjudications — seven cards, all A (2026-12-17, user-adjudicated one by one)

- **Context**: Phase 3 kickoff walk of console O1 auth/ops, KMS signing-key custody, release review/canary, object-store/CDN test double, and audit model (O2), before any Phase 3 code; all seven cards ruled A; execution gate stays closed.
- **Rulings**: card 1 — local accounts + server-side sessions + fixed roles (admin/operator/reviewer), server-side permission checks, no public signup, one-time admin bootstrap, no default credentials; OIDC/SSO reserved for later. Card 2 — single-node console + PostgreSQL, `/healthz`, one-command logical backup/restore with automated round-trip test, structured logs, restore runbook; no HA/auto-failover/automatic alerting in MVP. Card 3 — local sign-only service separate from console process; private key externally supplied and never in console DB/backups/logs/frontend; console stores key metadata and signs approved manifest bytes via signer, failing closed when unavailable/unauthorized; single active keyId retained, dual-key rollover and real cloud KMS/HSM adapter deferred/unverified. Card 4 — mandatory human review, submitter != approver enforced server-side (admin not exempt), automated preflight, approved content immutable, only approved versions may be signed/published, rejection reason required, all transitions audited. Card 5 — device-level manual canary = explicit allowlist + deterministic percentage bucket by device id; missing/unmatched device gets stable only; publish canary/promote/rollback to previous approved version; pointer actions audited without re-sign/re-review; signed version-disable list as kill switch; user/region targeting, A/B metrics, auto promotion/rollback deferred. Card 6 — filesystem immutable object store + lightweight local HTTP CDN test double (no MinIO/nginx/Docker); container gains minimal HTTP update download to staging reusing existing verify/diff/atomic switch/rollback with named fail-closed errors; production CDN/HTTPS/cache unverified. Card 7 — PostgreSQL append-only audit table with fixed envelope (event id, UTC ts, actor, action, target type/id, outcome, safe detail), no secrets/tokens/private keys, admin-only read API/page, no update/delete, backed up with DB; container runtime JSONL stays local, central audit bus deferred.
- **Consequences**: Phase 3 plan Tasks 3.1-3.3 must map each card to acceptance tests; follow-ups registered: HA/auto-alerting, real cloud KMS/HSM + dual-key rollover, user/region canary and metric-driven rollout, production CDN/HTTPS/cache, container-to-console audit bus, audit retention policy.
- **Plan of record**: `docs/plans/mvp-roadmap/PLAN.md` (adjudication table 13-19 and Phase 3 Task 3.0); execution gate remains closed until explicit user go.

## D39: Phase 4 pre-phase adjudications — four cards, all A (2026-12-17, user-adjudicated one by one)

- **Context**: Phase 4 kickoff walk before any Phase 4 code, covering Worker L1/L2/L3 implementation boundary, mobile host embedding forms, C ABI surface boundary, and Android/macOS platform prerequisites; all four cards ruled A; Phase 4 execution gate stays closed until explicit user go.
- **Rulings**: card 1 — Worker three tiers in Phase 4: L1 pure-compute worker implemented on all supported platforms; L2 vtree-diff implemented as a dual-channel contract over the existing standard StructuredChannel (JSON) and HMI SharedRingBuffer binary layout, verified with in-memory/test-double view consumers; HMI L2 means contract verification only, not pixel rendering; L3 (HMI engine-internal layout/text/decode background threads) stays architecture-reserved and documented only, with no public API; full HMI renderer remains post-MVP Track H. Card 2 — mobile host embedding standard for Phase 4 is native-view embedding: Android View and iOS UIView, hosted inside a host Activity/ViewController that forwards lifecycle; container-owned Activity/VC, Fragment wrappers, and other forms are deferred thin wrappers and must not be claimed as supported yet. Card 3 — C ABI stays the single cross-language boundary as a minimal versioned v1 surface: opaque container handle, native view attach/detach, open/destroy, foreground/background, and host event callback; Android JNI and iOS Objective-C++ glue are thin translation/lifecycle layers over the C ABI; wider capability exports are deferred until real host consumers exist. Card 4 — Android prerequisite: provision the TL-1 `android-emulator` provider locally with official Android SDK command-line tools, pinned system image, headless AVD, and adb; the Android SDK license must be accepted by a human and recorded in evidence (agents never accept it); Task 4a gates on this provider being available. macOS prerequisite: no usable macOS resource is confirmed as of this ruling, so Phase 4b stays blocked/unverified and must never use a Linux-VM macOS path; `apple-local`/`apple-remote` resource confirmation remains an open prerequisite for 4b.
- **Consequences**: a future Phase 4 plan must map each card to acceptance tests and evidence: L1 worker across platforms, L2 contract tests for JSON and SharedRingBuffer envelopes, minimal C ABI v1 tests via Android/iOS demo hosts with open/foreground/background/destroy, and Android emulator E2E gated on TL-1; B1/F2 cannot be fully ticked until iOS is verified or explicitly recorded as blocked/unverified; follow-ups: macOS resource confirmation before 4b, swapping L2 HMI test-double consumer for the real Track H consumer, and expanding the C ABI only with real consumers.
- **Plan of record**: `docs/plans/mvp-roadmap/PLAN.md` (adjudication table 20-23 and Phase 4 Task 4.0); execution gate remains closed until explicit user go.

## D40: Phase 4 C ABI v1 host-to-core event dispatch — supplement to D39 card 3 (2026-12-17, user ruling A)

- **Context**: Phase 4 plan expert-panel conflict C1 found D39 card 3 enumerated the core-to-host event callback but no host-to-core exported event function, while B3 StructuredChannel requires WebView tap/input events to reach the core; the card was walked one by one and ruled A.
- **Ruling**: add `int32_t om_container_post_event(OmContainer* container, const char* event_json);` to minimal C ABI v1. It accepts a validated StructuredChannel JSON up-event (one UpEvent envelope), returns named ABI error codes on invalid argument/handle/JSON/schema/state, and is the only host-to-core event entry; all other D39 card 3 surface limits (opaque handle, view attach/detach, open/destroy, foreground/background, host event callback, thin JNI/Objective-C++ glue, no broader capability exports) remain unchanged.
- **Consequences**: Phase 4 plan `docs/plans/mvp-phase4/PLAN.md` Task 4.2 header/ABI tests and Task 4.4 channel wiring include the symbol; D39 card 3 is read together with this supplement; conflict C1 is closed.
- **Plan of record**: `docs/plans/mvp-roadmap/PLAN.md` (adjudication table row 24, rev 8) and `docs/plans/mvp-phase4/PLAN.md`.
