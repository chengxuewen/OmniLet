# Track H D11 — Scope and Fallback Priority Adjudication Plan

> Status: ⏳ planned | opened 2026-12-27 | Adjudications 1-2 ruled A/A one by one (2026-12-27); detailed Tasks/acceptance and panel review pending
> Goal: settle the Track H D11 scope and the fallback priority order for the remaining post-D10 candidates in one plan before any implementation plan is detailed or any execution gate opens.
> Attachments: none — PLAN.md only; this single document holds the scope adjudications, fallback priority and the future resolved record/Tasks/acceptance extension.
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops or version changes need a new ruling); D51 (2026-12-23: B performance/HMI foundation, C industrial HMI/configuration wedge design-partner gated, D one runtime across OS/hosts); D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs), C11 (decision-lenses web search); D10 delivered/archived (`docs/plans/_archive/track-h-d10-input-edit-closure/PLAN.md`).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D; delivered predecessor `docs/plans/_archive/track-h-d10-input-edit-closure/PLAN.md`.
> Execution gate: **NOT opened** — no implementation starts until both adjudications are ruled, detailed D11 Tasks/acceptance are appended to this plan, panel review is recorded, and the user explicitly authorizes the start.

## Drafting baseline (2026-12-27)

- D1-D10 are delivered and archived; there is no active Track H execution round. D10 closed selection, pointer click/live drag, per-input coalesced undo/redo, the minimal shortcut allowlist, v3 selection highlighting and the fixed-X11 tenth `EDIT_CLOSURE_SMOKE` line; its measured baseline is hmi-render 77, hmi-host 91 default + 15 ignored, workspace 315 passed + 15 ignored, compiler 267, ci-all 23/23, accept-mvp pass, fixed-X11 ten-line smoke green.
- D10 explicitly deferred system/internal clipboard, word movement/deletion, a configurable keybinding layer, multiline editing, AT-SPI, preedit internal cursor geometry, exact candidate placement, direct IBus/custom candidate windows, non-X11 hosts, WebView OSR, DisplayList v4/new ops and performance thresholds (`docs/plans/_archive/track-h-d10-input-edit-closure/PLAN.md:20`, `docs/plans/_archive/track-h-d10-input-edit-closure/PLAN.md:59`; living contract `docs/modules/hmi-input.md:14`, `docs/modules/hmi-input.md:465`).
- The remaining post-plan candidates are the open Track H/Track-slice directions named in the repo: binary-envelope performance (`docs/plans/_archive/mvp-phase4/PLAN.md:17`, `docs/plans/_archive/mvp-phase4/PLAN.md:28`), winmac-wry (`docs/plans/container-core-wry/tasks.md:72`; external runners still unconfirmed per `docs/plans/mvp-long-range/PLAN.md:16`), HMI-Renderer consumer, plus the D11 input-editing follow-up. D51 makes B the performance/HMI foundation and C the design-partner-gated industrial wedge (`docs/plans/mvp-long-range/PLAN.md:27`; `.agents/memorys/status.md:35`).
- Single-plan rule (user request): both scope and fallback priority stay in this `PLAN.md`. After rulings are recorded, append the resolved Adjudication record and the detailed Tasks/acceptance/review sections here; do not create a second D11 plan document. An evidence directory is added only if a delivered task earns one.

## Adjudication 1/2: D11 primary scope

> Ruling (2026-12-27, user-adjudicated one by one): **A — input editing follow-up**. Scope boundary is system/internal clipboard, word movement/deletion and a configurable keybinding layer; detailed Tasks/acceptance are appended to this plan after both rulings are written back.

**One-sentence version:** choose what the next Track H round should actually build — finish the input editor, prove a real HMI consumer, measure binary patch transport performance, or start the Windows/macOS host lane.

### Details

This decides one primary capability boundary for D11. A chosen option becomes the D11 round; the other options remain fallback candidates ordered by Adjudication 2. Write-in or combined scope is allowed if stated with boundaries. This card does not choose detailed implementation steps, dependencies, smoke line count or acceptance thresholds; those are written after the scope ruling.

### Options with Pros/Cons

**A. Input editing follow-up (system/internal clipboard, word movement/deletion, configurable keybindings)**
- Pros: bounded continuation of the existing D7-D10 editor/session/adapter/host stack; reuses the established fixed-X11 XTEST harness and test layout; closes the most visible day-to-day editing gaps for industrial HMI text entry; requires no external design partner or Mac/Windows runner.
- Cons: system clipboard on X11 needs careful selection/ownership handling and may reopen the dependency question (D10 deliberately added no clipboard crate or external tool); without a real consumer, configurable keybindings could be speculative polish; multiline editing, AT-SPI and candidate-window work still remain outside this option.
- Sources: `docs/plans/_archive/track-h-d10-input-edit-closure/PLAN.md:14`, `docs/plans/_archive/track-h-d10-input-edit-closure/PLAN.md:20`, `docs/plans/_archive/track-h-d10-input-edit-closure/PLAN.md:59`; `docs/modules/hmi-input.md:14`; MDN Clipboard API (opened 2026-12-27, upstream source read): the Clipboard API extends `Navigator.clipboard` in secure contexts and exposes `copy`, `cut`, `paste` events plus `ClipboardItem`/`ClipboardChangeEvent`; clipboard is an explicit browser/platform editing surface, not a hidden detail.
- Impact: touches `editor.rs` (word/line movement and editing semantics, history coalescing), `session/edit.rs` (keybinding actions), `host_input.rs`/`winit_input.rs` (clipboard events, Ctrl+C/X/V enablement and word modifiers), possibly a host clipboard adapter and new dependency choice in the detailed plan; D7-D10 contracts remain additive; the existing ten-line fixed-X11 output must stay a prefix of any extended smoke.
- Lens 1 (community/mainstream): Editors and web runtimes treat copy/cut/paste as explicit event surfaces and expect platform keyboard shortcuts; the exact system-clipboard transport (event API vs native X11 selection) is implementation-specific. Evidence caliber: upstream source read — MDN Clipboard API, https://developer.mozilla.org/en-US/docs/Web/API/Clipboard_API (accessed 2026-12-27), search query recorded below.
- Lens 2 (long-term, anchored to D51 C wedge/B foundation): additive editor capability with low lock-in; the main cost to reverse is the clipboard dependency/adapter. Growth trigger to revisit the keybinding layer: first real consumer or design-partner feedback on shortcut customization; non-X11 hosts later require a platform clipboard abstraction.
- Recommendation signal: **Recommended D11 primary when no design-partner/demo demand is ready**, because it is the smallest always-actionable continuation of a green harness and finishes an explicitly deferred boundary.

**B. HMI-Renderer consumer / vertical proof slice**
- Pros: exercises the entire delivered D1-D10 stack (compiler target, dynamic runtime, layout, partial redraw, IME, editing closure) in a real page/scenario; surfaces integration gaps that unit tests and smoke stages can miss; gives a concrete artifact for design-partner conversations in the D51 C wedge.
- Cons: D51 makes C design-partner gated; without a named partner or demo scenario this risks speculative product work; acceptance criteria are less mechanical than editor tests; may pull in app-level design decisions beyond the Track H runtime boundary.
- Sources: `docs/plans/mvp-long-range/PLAN.md:27`, `.agents/memorys/status.md:35` (C wedge design-partner gated), `.agents/memorys/status.md:36` (HMI renderer follow-up); Slint homepage (opened 2026-12-27, upstream source read): embedded/desktop/mobile native GUI toolkit positioning with a named EV-charger HMI customer story and "Design to Deploy" workflow — evidence that embedded HMI frameworks invest in visible vertical proof alongside runtime primitives.
- Impact: likely adds a focused consumer/demo example or app-facing integration slice rather than changing core renderer contracts; defines a new acceptance scenario (interaction + input editing + partial redraw + fixed-X11 proof); provides the feedback loop that may reprioritize which input-editor follow-ups matter.
- Lens 1 (community/mainstream): Mature embedded HMI toolkits pair runtime primitives with vertical/customer proofs and end-to-end workflows rather than shipping only low-level primitives. Evidence caliber: upstream source read — Slint, https://slint.dev/ (accessed 2026-12-27), search query recorded below.
- Lens 2 (long-term, anchored to D51 C wedge): highest product learning and wedge leverage; locks in a consumer scenario's assumptions, but reversible if kept as an isolated example/consumer crate. Growth trigger: a named design partner or demo request; without that trigger this option should wait.
- Recommendation signal: **Strong alternative / priority 1 fallback when a design-partner or concrete demo scenario exists**; otherwise hold behind A or C.

**C. Binary-envelope performance slice**
- Pros: uses the existing D15 JSON/binary semantic-equality and SharedRingBuffer contracts as an objective correctness harness; measurable, benchmarkable and independent of design-partner availability; advances the D51 B performance foundation and resolves an explicitly deferred CEF-T11 perf slice.
- Cons: no new user-visible feature; risks premature optimization if no measured bottleneck exists yet; a benchmark baseline/record-only gate must be defined carefully to avoid invented thresholds; touches channel/patch wire contracts where regressions are subtle.
- Sources: `docs/plans/_archive/mvp-phase4/PLAN.md:17`, `docs/plans/_archive/mvp-phase4/PLAN.md:28` (semantic equality across JSON and binary envelopes; identical final tree, ordering, wraparound/corruption/overflow named errors); `docs/plans/_archive/cef-backend/proposal.md:15` (binary patch envelope deferred perf slice); Cap'n Proto homepage (opened 2026-12-27, upstream source read): zero-copy in-memory representation removes an encode/decode step in its own benchmark, while the page itself calls the comparison unfair because it measures only in-memory encode/decode — community practice supports measuring copy/encode/decode paths explicitly rather than assuming a format's claim.
- Impact: likely touches `omnilet-channel`/`omnilet-patch` binary envelope path plus benchmark/evidence harness; must preserve JSON/binary semantic equality, overflow/wraparound error contracts and D1-D10 goldens; no DisplayList op/version change; first acceptance step would be baseline measurement rather than an invented threshold.
- Lens 1 (community/mainstream): Binary protocols advertise zero-copy speed but credible practice separates in-memory encode/decode, copy, and end-to-end benchmark costs; measure before optimizing. Evidence caliber: upstream source read — Cap'n Proto, https://capnproto.org/ (accessed 2026-12-27), search query recorded below.
- Lens 2 (long-term, anchored to D51 B performance foundation): improves the runtime foundation for more targets and larger patch streams; reversibility is moderate because wire contracts are upstream of many consumers, so semantic-equality guards stay mandatory. Growth trigger to prioritize it over B: a measured transport bottleneck or consumer latency target; otherwise it remains a safe internal fallback.
- Recommendation signal: **Priority 2 fallback / always-actionable internal slice**, preferred if neither A nor B has a stronger trigger or if performance evidence calls for it.

**D. winmac-wry platform slice**
- Pros: advances the D51 D principle of one runtime across OS/hosts; parked wry-dependent tasks already exist; opens the large Windows/macOS desktop surface and the standard-mode wry host path.
- Cons: no real Mac or Windows runner/resources are confirmed (D41 T1/T2 and long-range external blockers); macOS Task 4.6 and Windows TL-2 remain blocked/unverified; multi-platform `pixi.toml` is deliberately deferred; writing platform code without a runner would produce unverified deliverables and a large CI cost; highest effort and lowest confidence now.
- Sources: `docs/plans/container-core-wry/tasks.md:72` (wry-dependent tasks parked for future winmac-wry slice), `docs/plans/mvp-long-range/PLAN.md:16` (external runner/license blockers), `.agents/memorys/status.md:10` (wry win/mac standard-mode stack), docs.rs wry (opened 2026-12-27, upstream source read): WRY is a cross-platform WebView rendering library in Rust supporting Windows, macOS and Linux — capability exists in the ecosystem, but platform verification remains a local prerequisite.
- Impact: adds Windows/macOS host build lanes, platform-specific WebView dependencies/configuration and external verification gates; could not be honestly closed on the current fixed-Linux-only environment; likely needs a separate platform-readiness decision first.
- Lens 1 (community/mainstream): Cross-platform Rust WebView libraries exist and cover the three desktop OSes; adopting one still requires per-platform build/runtime verification. Evidence caliber: upstream source read — docs.rs wry, https://docs.rs/wry/latest/wry/ (accessed 2026-12-27), search query recorded below.
- Lens 2 (long-term, anchored to D51 D architecture principle and post-MVP platforms): strategically necessary eventually; locks in platform host/API assumptions; reversal expensive once platform code spreads. Revisit trigger: concrete Windows and macOS runners/resources confirmed and a release/platform plan accepts the CI cost.
- Recommendation signal: **Not recommended for D11 now**; keep as a gated future slice rather than writing unverified platform code.

### Search evidence record (C11)

Executed web search queries (2026-12-27):
1. `clipboard events copy cut paste keyboard shortcuts web contenteditable accessibility best practices MDN W3C`
2. `wry cross-platform webview library Windows macOS Linux Tauri official docs`
3. `Slint embedded HMI UI framework architecture docs design partner industrial`
4. `Cap'n Proto serialization performance benchmark zero-copy official documentation`
5. `RICE prioritization framework product roadmap official guide Intercom`

Opened primary URLs (all accessed 2026-12-27, caliber `upstream source read`):
- https://developer.mozilla.org/en-US/docs/Web/API/Clipboard_API — option A.
- https://slint.dev/ — option B.
- https://capnproto.org/ — option C.
- https://docs.rs/wry/latest/wry/ — option D.
- https://www.intercom.com/blog/rice-simple-prioritization-for-product-managers/ — Adjudication 2 fallback-priority method.

### Impact summary

Choosing A extends the existing editor/host contracts and likely adds a clipboard transport decision; choosing B adds a consumer/demo proof and may reshape later input priorities; choosing C adds benchmarks and binary-envelope work while preserving D15 semantic contracts; choosing D opens platform build/verification work requiring resources not presently available.

### Recommendation

**A. Input editing follow-up** as D11 primary, because D10 left an explicit, bounded editing gap and the fixed-X11 test harness is already green; choose B instead only if a concrete design-partner/demo scenario is available now.

Reply: Adjudication 1 -- A / B / C / D (or state your own scope)

## Adjudication 2/2: fallback priority order

> Ruling (2026-12-27, user-adjudicated one by one): **A — trigger-aware product-first order**. HMI-Renderer consumer runs when a design-partner/demo trigger exists; otherwise binary-envelope performance runs next; winmac-wry stays last until Windows/macOS runners/resources are confirmed.

**One-sentence version:** decide which of the remaining candidate slices gets picked up first after D11, and when an external trigger changes that order.

### Details

This fixes a fallback order and its triggers for the candidates not chosen as the D11 primary scope. It does not authorize any work and does not change the D11 scope ruling. Priority is re-evaluated whenever a named trigger appears (design-partner demo request, measured transport bottleneck, or confirmed Windows/macOS runner resources).

### Options with Pros/Cons

**A. Trigger-aware product-first order: HMI-Renderer consumer when a design-partner/demo trigger exists; otherwise binary-envelope performance; winmac-wry last until platform resources exist**
- Pros: follows real demand instead of a speculative demo; keeps the always-actionable internal performance slice next when no partner trigger exists; keeps the unverified platform slice behind a hard readiness gate; maps cleanly to D51's B/C wedge.
- Cons: conditional policy needs a maintained trigger register; the next slice can vary between planning sessions; needs explicit trigger wording to avoid ambiguity.
- Sources: `docs/plans/mvp-long-range/PLAN.md:27` (C wedge design-partner gated), `docs/plans/mvp-long-range/PLAN.md:16` (platform blockers), `.agents/memorys/status.md:35`; Intercom RICE guide (opened 2026-12-27, upstream source read): RICE scores Reach, Impact, Confidence and Effort; confidence should fall when a required external resource is absent, supporting a trigger-gated order.
- Impact: the next-round choice stays aligned with real partner demand; binary performance becomes the default internal fallback; winmac-wry requires a recorded readiness trigger before planning.
- Lens 1 (community/mainstream): Product prioritization frameworks such as RICE make confidence and effort explicit, so options requiring unavailable platforms or unvalidated demand should not outrank actionable work. Evidence caliber: upstream source read — Intercom RICE, https://www.intercom.com/blog/rice-simple-prioritization-for-product-managers/ (accessed 2026-12-27), query recorded above.
- Lens 2 (long-term, anchored to D51 B/C/D): preserves the C wedge as the product pull, B performance as the measurable base, and D platform breadth as a later gated expansion; reversing the order is cheap because it changes only the next-round sequence. Revisit trigger: named partner/demo or confirmed platform runners.
- Recommendation signal: **Recommended order** — trigger-aware product-first.

**B. Fixed internal-foundation-first order: binary-envelope performance, then HMI-Renderer consumer, then winmac-wry**
- Pros: simple deterministic sequence; starts with measurable internally verifiable work; avoids planning a demo before a partner exists; no external dependency.
- Cons: defers the product-learning proof even when a design-partner trigger is ready; may optimize a path before a consumer exposes the real bottleneck; ignores demand signals.
- Sources: `docs/plans/_archive/mvp-phase4/PLAN.md:17` (binary envelope contract), `.agents/memorys/status.md:35` (B foundation); Intercom RICE guide (same opened source, 2026-12-27) shows Reach/Impact still matter, not only feasibility.
- Impact: binary performance work would be planned next regardless of product demand; consumer proof waits until after; platform lane remains last.
- Lens 1: RICE-style practice balances impact/reach with confidence, not feasibility alone. Evidence caliber: upstream source read — Intercom RICE URL above (accessed 2026-12-27).
- Lens 2: strong B-foundation sequencing, but could leave the C wedge without a proof artifact when a partner appears; reversible later.
- Recommendation signal: acceptable fallback if the project explicitly wants a fixed internal-only sequence.

**C. Platform-first order: winmac-wry, then binary-envelope performance, then HMI-Renderer consumer**
- Pros: prioritizes the D architecture principle and platform coverage; forces platform infrastructure early.
- Cons: highest effort and lowest confidence now; Windows/macOS runners and resources are unconfirmed; would start with unverifiable deliverables and could stall the entire sequence; delays the B/C value.
- Sources: `docs/plans/mvp-long-range/PLAN.md:16` (blockers), `docs/plans/container-core-wry/tasks.md:72` (parked tasks); docs.rs wry (opened 2026-12-27, upstream source read) confirms cross-platform capability but not local verification.
- Impact: platform slice first; likely blocked on environment before useful closure; binary/consumer follow later.
- Lens 1: cross-platform libraries exist, but credible delivery needs per-platform verification resources. Evidence caliber: upstream source read — docs.rs wry URL above (accessed 2026-12-27).
- Lens 2: platform breadth matters under D, but sequencing it before a runnable verification path creates lock-in with low confidence; revisit only when runners/resources are confirmed.
- Recommendation signal: not recommended now.

### Sources

- Repo anchors: `docs/plans/mvp-long-range/PLAN.md:16`, `docs/plans/mvp-long-range/PLAN.md:27`, `.agents/memorys/status.md:35`, `docs/plans/container-core-wry/tasks.md:72`, `docs/plans/_archive/mvp-phase4/PLAN.md:17`.
- Web: Intercom RICE guide, https://www.intercom.com/blog/rice-simple-prioritization-for-product-managers/ (accessed 2026-12-27, upstream source read); search query above.

### Impact summary

This card only orders future work. A trigger-aware order keeps HMI consumer demand and platform readiness explicit while making binary performance the deterministic fallback; fixed orders trade adaptability for predictability.

### Recommendation

**A. Trigger-aware product-first order**, because it respects D51's design-partner gating without making the next round wait for a partner when the measurable binary-envelope slice is available.

Reply: Adjudication 2 -- A / B / C (or state your own ordering)

## Adjudication record (2026-12-27, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | D11 primary scope: input editing follow-up (A) | System/internal clipboard, word movement/deletion, configurable keybinding layer; detailed Tasks/acceptance are the next in-plan extension |
| 2 | Fallback priority order: trigger-aware product-first (A) | HMI-Renderer consumer when a design-partner/demo trigger exists; otherwise binary-envelope performance; winmac-wry last until Windows/macOS runners/resources are confirmed |

### Resolved fallback priority ledger

| Priority | Candidate | Trigger |
|---|---|---|
| D11 primary | Input editing follow-up | Ruled A (2026-12-27); detailed plan pending |
| Fallback 1 | HMI-Renderer consumer | Named design-partner or concrete demo scenario exists |
| Fallback 2 | binary-envelope performance | No partner/demo trigger, or a measured transport bottleneck calls for it |
| Fallback 3 | winmac-wry | Windows/macOS runners and resources confirmed and platform CI cost accepted |

Open items: none skipped in the two adjudications; detailed Tasks/acceptance and panel review remain open below.

## Resolution and next-step protocol

1. User rules Adjudication 1 and Adjudication 2 (both can be answered in one message; a request for a one-card-at-a-time walkthrough is also supported).
2. Record the summary table and written-back rulings in this plan's `Adjudication record` section, dated and marked user-adjudicated; list any skipped item explicitly as open.
3. Append detailed D11 Tasks, exact commands, failing-first tests, automated acceptance matrix, Global Constraints, Review Focus and the chosen fallback trigger ledger to this same `PLAN.md`.
4. Run panel review/re-review and record findings in this plan.
5. Execution gate stays **NOT opened** until the user explicitly authorizes start after review; never start from this draft automatically.

## Open items (after adjudications, before execution)

- Adjudication 1 (D11 primary scope): ruled A on 2026-12-27 (input editing follow-up).
- Adjudication 2 (fallback priority order): ruled A on 2026-12-27 (trigger-aware product-first).
- Detailed D11 Tasks/acceptance matrix: not yet written; next in-plan extension (same `PLAN.md`).
- Panel review: not yet run; will be recorded after the detailed plan revision.
- Execution gate: NOT opened; no source/test implementation for D11 has started.
- Out of scope of this adjudication plan: choosing exact clipboard dependency/implementation, exact word/delete key semantics, exact configurable keybinding schema, demo scenario content, benchmark thresholds, platform build config, new DisplayList ops/version, or any MVP checklist change.
