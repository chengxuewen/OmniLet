# Track H D11 — Scope and Fallback Priority Adjudication Plan

> Status: ✅ delivered/archived 2026-12-27 | opened 2026-12-27 | Adjudications 1-2 ruled A/A one by one; Tasks 0-5 delivered; test/acceptance re-review pass; evidence `docs/plans/_archive/track-h-d11-scope/evidence/d11.log`
> Goal: settle the Track H D11 scope and the fallback priority order for the remaining post-D10 candidates in one plan before any implementation plan is detailed or any execution gate opens.
> Attachments: none — PLAN.md only; this single document holds the scope adjudications, fallback priority and the future resolved record/Tasks/acceptance extension.
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops or version changes need a new ruling); D51 (2026-12-23: B performance/HMI foundation, C industrial HMI/configuration wedge design-partner gated, D one runtime across OS/hosts); D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs), C11 (decision-lenses web search); D10 delivered/archived (`docs/plans/_archive/track-h-d10-input-edit-closure/PLAN.md`).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D; delivered predecessor `docs/plans/_archive/track-h-d10-input-edit-closure/PLAN.md`.
> Execution gate: **OPENED 2026-12-27** (user explicit start authorization) and closed by delivery/archive 2026-12-27 — Tasks 0-5 executed in order.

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
- Detailed D11 Tasks/acceptance matrix: written in this same `PLAN.md` (Tasks 0-5 and Automated Test Acceptance matrix).
- Test/acceptance re-review: recorded above (pass with no CRITICAL/HIGH/MEDIUM blocking findings; one LOW boundary note).
- Execution gate: OPENED 2026-12-27 (user explicit start authorization); closed by delivery/archive 2026-12-27; Tasks 0-5 delivered.
- Out of scope of this adjudication plan: choosing exact clipboard dependency/implementation, exact word/delete key semantics, exact configurable keybinding schema, demo scenario content, benchmark thresholds, platform build config, new DisplayList ops/version, or any MVP checklist change.

## Detailed D11 implementation plan (proposed, execution gate NOT opened)

### D11 contract pins

- **Configurable keybinding layer**: new `crates/omnilet-hmi-host/src/keymap.rs`:
  - `BindingKey::{Char(char), Named(EditKey)}`; `KeyChord { key: BindingKey, modifiers: HostModifiers }`.
  - `KeyChord::new` accepts ASCII alphabetic `Char` only and normalizes it to lowercase; non-ASCII or non-letter character bindings and other invalid keys return `KeybindingError::InvalidKey`. Modifier matching is exact over `HostModifiers` (`Ctrl+Alt+Z` is not `Ctrl+Z`; unbound Alt/Super combinations stay no-ops).
  - `EditAction::{SelectAll, Undo, Redo, Copy, Cut, Paste, WordLeft, WordRight, DeleteWordLeft, DeleteWordRight}`.
  - `KeybindingSet::default_editing()` binds exactly: Ctrl+A select all; Ctrl+Z undo; Ctrl+Y and Ctrl+Shift+Z redo; Ctrl+C copy; Ctrl+X cut; Ctrl+V paste; Ctrl+Left word-left; Ctrl+Right word-right; Ctrl+Backspace delete-word-left; Ctrl+Delete delete-word-right. Defaults preserve D10 behavior where not superseded and enable the D11 clipboard/word actions.
  - `KeybindingSet::bind(chord, action) -> Result<(), KeybindingError>` rejects any duplicate chord (`DuplicateChord`); `unbind(&chord) -> bool` removes a binding; `action_for(&chord) -> Option<EditAction>` returns the bound action. No persisted configuration file or manifest schema is added in D11 (programmatic configuration only; persistence is a follow-up).
  - `HostInputAdapter` owns a `KeybindingSet` (`new()` uses defaults) and exposes `with_keybindings(KeybindingSet)` plus a read-only accessor for tests; builder returns `Self`.
  - Repeat policy: any bound action with `repeat=true` is ignored (preserves D10 shortcut repeat semantics). IME precedence: while a non-empty/active preedit exists, no bound action applies; only non-repeat Escape cancels preedit. Unbound chords never insert text, delete, or alter selection.
- **Winit chord edge**: add `HostInputEvent::Chord { chord: KeyChord, repeat: bool }`. `WinitInputState` emits `Chord` for pressed non-modifier keys while any of control/alt/super is held, mapping ASCII alphabetic characters to lowercase `BindingKey::Char` and named Left/Right/Home/End/Backspace/Delete/Enter/Tab/BackTab/Escape to `BindingKey::Named(EditKey)`; unknown/non-ASCII chords are swallowed; shift-only text/key paths stay unchanged; repeat is preserved. Existing `HostInputEvent::Shortcut` remains accepted by the adapter as explicit action injection for compatibility/tests, but `WinitInputState` no longer emits it; D11 supersedes the D10 hardcoded Ctrl+C/X/V no-op behavior at the winit edge. Adapter `Key` events with control/alt/super remain no-op for legacy injected events; shift+Left/Right/Home/End still call `handle_key_extend` char-wise. Shift+Ctrl word selection is an explicit non-goal.
- **Word movement and deletion**: `EditKey` gains `WordLeft`, `WordRight`, `DeleteWordLeft`, `DeleteWordRight` (adapter resolves keymap actions to them; direct editor tests can call `handle_key`). Deterministic segmentation: a word consists of a run of ASCII alphanumeric or `_`; each non-ASCII Unicode scalar is its own word unit; ASCII whitespace/punctuation are separators. Boundaries are always UTF-8 char boundaries.
  - `WordLeft`: with selection `(start, end)`, collapse to `start` and clear selection; otherwise scan backward over separators then word units to the previous word start (inside a word, move to that word's start; at start/bounds, stay). No input callback.
  - `WordRight`: with selection, collapse to `end` and clear selection; otherwise scan forward: inside a word move to the word end; in separators skip separators then move to the end of the next word; at end stay. No input callback.
  - `DeleteWordLeft`: with selection, delete the selected range; otherwise compute the `WordLeft` target and delete `target..cursor` (no-op if equal). `DeleteWordRight`: with selection, delete the selected range; otherwise delete `cursor..WordRight target` (no-op if equal). Deletions record one history snapshot, clear redo, clear selection, cancel preedit, return one input callback, and leave value/cursor/selection/history unchanged on invalid/no-op calls. Movement and deletion break coalescing. Max 1024-byte value invariant automatically holds because deletions only shrink.
- **Clipboard contract**: new `crates/omnilet-hmi-host/src/clipboard.rs`:
  - `ClipboardBackend` trait (`Send`): `read_text(&mut self) -> Result<Option<String>, ClipboardError>` and `write_text(&mut self, text: &str) -> Result<(), ClipboardError>`; `ClipboardError` distinguishes `Unavailable(String)` and `Io(String)`.
  - `HostClipboard` owns the authoritative internal clipboard (`Option<String>`) and an optional boxed system backend. Internal is updated on every successful Copy/Cut. System write is a best-effort mirror: a backend error never fails or rolls back Copy/Cut; Paste prefers non-empty system text when readable, otherwise falls back to internal clipboard; both empty/absent -> no-op. `HostInputAdapter::with_clipboard_backend(Box<dyn ClipboardBackend>)` injects a backend; `HostInputAdapter::new()` uses the internal clipboard only. The adapter exposes no new host action variant for clipboard; all existing caret actions/resync remain.
  - Copy: non-empty selection required; copies selected text (no value/cursor/selection change, no input callback, no history, no preedit change; selection stays); empty selection is a no-op and writes nothing. Cut: non-empty selection required; captures selected text, performs one selection-delete through the session transaction (one input callback, one history step, frame/pixels/damage updated atomically); clipboard internal update and system mirror happen only after the deletion succeeds; handler/layout failure leaves value/selection/history/frame/pixels/internal clipboard unchanged. Paste: reads clipboard text; empty text or no clipboard is a no-op; text with NUL or resulting value >1024 bytes fails closed with `DynamicError::Input` leaving value/cursor/selection/history/clipboard unchanged; valid text replaces an active selection or inserts at the cursor, becomes one history step, breaks coalescing, clears selection, cancels preedit, emits one input callback, and returns the normal transaction outcome. Bound clipboard actions ignore repeat and are blocked while preedit exists (D8/D10 precedence).
  - `InputEditor` adds `selected_text() -> Option<&str>` and `paste_text(tree, text)`; `DynamicSession` adds `paste_text(&str)` using the same `execute_grouped`/`finish_local_or_noop` transactional path. Paste uses edit origin Paste so it never coalesces with plain typing.
- **X11 system clipboard backend and fixed-X11 smoke**: promote existing pinned `x11-dl = "=2.21.0"` from dev-dependency to Linux dependency (already in `Cargo.lock`; no new crate/version) and add `crates/omnilet-hmi-host/src/x11_clipboard.rs` implementing `ClipboardBackend` over X11 `CLIPBOARD` / `UTF8_STRING`: a dedicated worker thread owns the selection and serves `SelectionRequest` while owning, reads via `XConvertSelection`/`SelectionNotify` with a bounded timeout, replaces text and releases ownership on Drop; backend errors are mapped to `ClipboardError`. The real fixed-X11 stage uses this backend through `HostInputAdapter::with_clipboard_backend`.
  - `InputFollowupStage` runs after D10 `EditClosureStage` success in the same event loop with a fresh 8 s `EDIT_SCRIPT` 360x240 session; it explicitly disables window IME (`set_ime_allowed(false)`), ignores `SetImeAllowed`, verifies every `SetImeCursorArea` action equals `session.input_caret()`, and applies partial updates with full-raster equality. D10 `EditClosureStage` prints its tenth line and transitions without exiting; on any D11 failure stderr is `WINDOW_SMOKE_ERROR input_followup ...`, exit is nonzero, and no eleventh line is printed; D10/D9/D8 failures keep their existing behavior and no later line.
  - The stage constructs `HostInputAdapter::with_keybindings` with one extra custom binding (`Ctrl+Shift+C -> Copy`) in addition to defaults and `with_clipboard_backend(X11ClipboardBackend)`. Guarded XTEST sequence: click first input center; type `a`,`b`,`space`,`c`,`d`; Ctrl+Left; Ctrl+Right; Ctrl+Backspace; Home; Ctrl+Delete; Ctrl+A + Backspace (clear); type `a`,`b`,`space`,`c`,`d`; Ctrl+A; custom Ctrl+Shift+C copy; End; Ctrl+V paste; Ctrl+A; Ctrl+X cut; Ctrl+V paste; release all keys/buttons before `Completed`. Keymap guards include `a,b,c,d,v,x,space,Left,Right,Home,BackSpace,Delete,Control_L,Shift_L`; deadline 8 s. Observed sequence requires word-left cursor 3, word-right cursor 5, word-delete-left value `"ab "`, word-delete-right value `" "`, clear back to empty, copy of `"ab cd"` in system clipboard, paste value `"ab cdab cd"`, cut to empty with clipboard `"ab cdab cd"`, final paste value `"ab cdab cd"`, focused uid 2, final cursor 10, selection None, `inputCalls == 16`, exact final caret, partial updates observed, system+internal clipboard equal `"ab cdab cd"`, and full-vs-partial pixel equality. Success prints exact eleventh line `EDIT_FOLLOWUP_SMOKE word=ok copy=ok cut=ok paste=ok keymap=ok caret=exact`. Residual shared-desktop side effects: clipboard content becomes the final smoke value and the stage briefly owns the X11 CLIPBOARD selection; dedicated/quiescent X11 desktop still required.
- **Scope boundary (D11 non-goals)**: no multiline/textarea/select, no persisted keybinding config file/manifest, no Shift+Ctrl word selection, no word-wise Ctrl+U/Ctrl+W shell bindings, no Primary-selection middle-click paste, no clipboard rich formats/images/HTML, no direct IBus/AT-SPI/candidate placement, no non-X11 hosts/Wayland, no WebView OSR, no DisplayList v4/new ops, no performance thresholds. Shared Web/HMI parity fixture/golden stays unchanged (editing follow-up is HMI-local); D10 archived contract clause that Ctrl+C/X/V are no-op is explicitly superseded only by D11; D1-D10 goldens and the first ten fixed-X11 smoke lines stay byte-identical.
- **File limits / formatting**: keep every touched source file <=800 lines. `editor.rs` is 799 lines after D10, so Task 1 extracts word methods into `src/editor/word.rs` (or extracts history helpers) rather than growing `editor.rs`; `window_smoke.rs` is 797 lines, so Task 4 extracts stage transition glue to keep it <=800. Format only touched files with `pixi run rustfmt --edition 2024 <file>`; never run broad `cargo fmt`.

### Automated Test Acceptance matrix

| Requirement | Test file / test focus (failing first) | Exact command | Pass criteria |
|---|---|---|---|
| Keymap defaults, exact modifiers, bind/unbind, duplicate rejection, case normalization | `crates/omnilet-hmi-host/tests/keymap_d11.rs`: `keymap_defaults_*`, `keymap_bind_unbind_*`, `keymap_rejects_*`, `keymap_case_and_modifiers` | `pixi run cargo test -p omnilet-hmi-host --test keymap_d11` | defaults match pinned table; custom extra binding works; duplicate/conflict rejected; unbind disables; Ctrl+Alt differs from Ctrl; non-ASCII/non-letter rejected |
| Editor word movement/deletion, selection/history/IME/limits | `crates/omnilet-hmi-host/tests/input_word_d11.rs`: `word_movement_*`, `word_delete_*`, `word_history_*` | `pixi run cargo test -p omnilet-hmi-host --test input_word_d11` | ASCII/CJK/mixed/separator boundaries exact UTF-8 offsets; selection collapse/delete; one callback/history step; no-op bounds; preedit/coalescing rules; undo/redo restore |
| Clipboard internal/system fallback, copy/cut/paste, callbacks, atomicity | `crates/omnilet-hmi-host/tests/host_input_d11.rs` + `input_session_d11.rs`: `clipboard_*`, `cut_*`, `paste_*`, `action_*` | `pixi run cargo test -p omnilet-hmi-host --test host_input_d11 --test input_session_d11` | copy preserves selection/value; cut deletes selection once and mirrors clipboard; paste replaces/inserts one history step; empty/absent no-op; fake backend error mirror/fallback; NUL/1024 fail closed; handler error leaves state/frame/pixels/history/internal clipboard unchanged; caret actions exact |
| Winit chord emission, configurable routing, no-op/repeat/preedit, D10 supersession | inline unit tests in `crates/omnilet-hmi-host/src/winit_input.rs` + `host_input_d11.rs` | `pixi run cargo test -p omnilet-hmi-host --lib` and `pixi run cargo test -p omnilet-hmi-host --test host_input_d11` | Ctrl/Alt/Super pressed keys emit Chord with exact chord/repeat; shift text and shift arrows unchanged; unbound chords swallowed with no text/delete/selection; custom binding resolves; repeat/preedit ignored; legacy Shortcut still accepted; D10 tests updated only for deliberate Ctrl+C/X/V/chord supersession |
| D7-D10 regressions incl. previous ten-line contracts | existing test suites + goldens | `pixi run cargo test -p omnilet-hmi-host`, `pixi run cargo test -p omnilet-hmi-render`, `pixi run check-goldens` | all existing tests green except explicitly superseded D10 Ctrl+C/X/V expectation updates; D1-D10 goldens/parity unchanged; hmi-render remains 77; no test deleted/weakened without documented supersession |
| Fixed-X11 D11 failure path: no eleventh line | Task 4 Step 1 placeholder stage | `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh window_smoke` | nonzero; stdout exactly first ten unchanged lines; stderr contains `WINDOW_SMOKE_ERROR input_followup ...`; no `EDIT_FOLLOWUP_SMOKE` line |
| Fixed-X11 D11 success: exact eleven-line smoke | Task 4 Step 2 full stage, repeated 3 times | same wrapper command | exit 0; exact first ten lines + exact eleventh `EDIT_FOLLOWUP_SMOKE word=ok copy=ok cut=ok paste=ok keymap=ok caret=exact`; one `IME_CANDIDATE` line; no input_followup/edit_closure error; ibus engine restored `xkb:us::eng`; clipboard/system cleanup noted |
| Workspace/full gates and evidence | repo gates + evidence log | `pixi run cargo test --workspace`, `pixi run cargo clippy --workspace --all-targets -- -D warnings`, `pixi run check-goldens`, `pixi run test-unit`, `pixi run ci-all`, `pixi run accept-mvp`, `pixi run language-gate`, `python3 scripts/check-memory-budget.py` | all exit 0; workspace tests >= D10 baseline 315 passed/15 ignored plus D11 tests; clippy clean; goldens pass; ci-all 0 red / 23; accept-mvp pass; memory <=18000; `evidence/d11.log` records failure proof, commands, exact output, counts, repeats |

Baseline counts at D11 plan revision (2026-12-27): hmi-render 77, hmi-host 91 default + 15 ignored, workspace 315 passed + 15 ignored, compiler 267, ci-all 23/23, ten-line fixed-X11 smoke green. D11 adds new tests without removing D1-D10 coverage; only the D10 tests whose expectation was "Ctrl+C/X/V is swallowed/no-op" and the winit Shortcut-event shape are deliberately updated for the ruled D11 clipboard/keybinding expansion.

---

### Task 0: Configurable keybinding module

**Files:**
- Create: `crates/omnilet-hmi-host/src/keymap.rs`
- Modify: `crates/omnilet-hmi-host/src/lib.rs`
- Create: `crates/omnilet-hmi-host/tests/keymap_d11.rs`

**Interfaces:** consumes `EditKey` and `HostModifiers`; produces `BindingKey`, `KeyChord`, `EditAction`, `KeybindingError`, `KeybindingSet::{default_editing, bind, unbind, action_for}`.

- [x] **Step 1: Write failing keymap tests** with `keymap_defaults_preserve_and_extend`, `keymap_bind_unbind_rejects_duplicates`, `keymap_case_and_modifier_exactness`, `keymap_rejects_invalid_keys`.
  Run: `pixi run cargo test -p omnilet-hmi-host --test keymap_d11`
  Expected: FAIL compile (module/types missing).
- [x] **Step 2: Implement keymap module and exports**, including default table, exact modifier matching, ASCII alpha normalization, duplicate conflict rejection, unbind, tests passing.
  Run: same command. Expected: PASS.
- [x] **Step 3: Owning crate tests and clippy**
  Run: `pixi run cargo test -p omnilet-hmi-host --lib` and `pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings`
  Expected: PASS.
- [x] **Step 4: Commit**
  `git add crates/omnilet-hmi-host/src/keymap.rs crates/omnilet-hmi-host/src/lib.rs crates/omnilet-hmi-host/tests/keymap_d11.rs`
  `git commit -m "feat(hmi-host): add configurable editing keybinding set"`

### Task 1: Word movement and deletion in the editor

**Files:**
- Create: `crates/omnilet-hmi-host/src/editor/word.rs` (child module of editor; extract/arrange to keep `editor.rs <=800` lines)
- Modify: `crates/omnilet-hmi-host/src/editor.rs` (`EditKey` variants, module wiring, dispatch)
- Create: `crates/omnilet-hmi-host/tests/input_word_d11.rs`

**Interfaces:** consumes `InputEditor` selection/cursor/history/IME helpers; produces `EditKey::{WordLeft, WordRight, DeleteWordLeft, DeleteWordRight}` and deterministic word-boundary/deletion behavior per D11 contract pins; session dispatches through `handle_key`.

- [x] **Step 1: Write failing word tests** with `word_movement_ascii_cjk_bounds`, `word_selection_collapse_and_delete`, `word_delete_left_right_history_callbacks`, `word_actions_noop_preedit_and_coalescing`, `word_limits_utf8_safe`.
  Run: `pixi run cargo test -p omnilet-hmi-host --test input_word_d11`
  Expected: FAIL (missing variants/behavior).
- [x] **Step 2: Implement word boundaries, movement, deletion, history/IME/selection integration**; keep file limits; preserve D7-D10 cursor/selection behavior.
  Run: same command. Expected: PASS.
- [x] **Step 3: Owning editor/session regression and clippy**
  Run: `pixi run cargo test -p omnilet-hmi-host --test input_editor --test input_editor_d10 --test input_session --test input_session_d10 --test input_word_d11`
  Run: `pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings`
  Expected: PASS.
- [x] **Step 4: Commit**
  `git add crates/omnilet-hmi-host/src/editor.rs crates/omnilet-hmi-host/src/editor/word.rs crates/omnilet-hmi-host/tests/input_word_d11.rs`
  `git commit -m "feat(hmi-host): add word movement and deletion editing actions"`

### Task 2: Clipboard contract and paste transaction

**Files:**
- Create: `crates/omnilet-hmi-host/src/clipboard.rs`
- Modify: `crates/omnilet-hmi-host/src/lib.rs`, `crates/omnilet-hmi-host/src/editor.rs` (`selected_text`, `paste_text` origin), `crates/omnilet-hmi-host/src/session/edit.rs` + `session.rs` (`DynamicSession::paste_text`)
- Create: `crates/omnilet-hmi-host/tests/input_session_d11.rs`

**Interfaces:** consumes `InputEditor`, `DynamicSession` transaction helpers; produces `ClipboardBackend`, `ClipboardError`, `HostClipboard`, `InputEditor::{selected_text, paste_text}`, `DynamicSession::paste_text`.

- [x] **Step 1: Write failing clipboard/session tests** with `clipboard_internal_system_precedence_and_fallback`, `paste_replaces_selection_and_breaks_coalescing`, `paste_rejects_nul_and_1025_bytes_atomically`, `cut_delete_error_atomicity`, `selected_text_utf8_exact`.
  Run: `pixi run cargo test -p omnilet-hmi-host --test input_session_d11`
  Expected: FAIL (missing types/methods).
- [x] **Step 2: Implement clipboard module, editor/session paste path**, one history step, callback and validation rules; keep transactional errors untouched.
  Run: same command. Expected: PASS.
- [x] **Step 3: Owning session/editor/IME regression and clippy**
  Run: `pixi run cargo test -p omnilet-hmi-host --test input_session --test input_session_d10 --test input_ime --test host_input_caret --test input_session_d11`
  Run: `pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings`
  Expected: PASS.
- [x] **Step 4: Commit**
  `git add crates/omnilet-hmi-host/src/clipboard.rs crates/omnilet-hmi-host/src/lib.rs crates/omnilet-hmi-host/src/editor.rs crates/omnilet-hmi-host/src/session.rs crates/omnilet-hmi-host/src/session/edit.rs crates/omnilet-hmi-host/tests/input_session_d11.rs`
  `git commit -m "feat(hmi-host): add clipboard contract and transactional paste"`

### Task 3: Winit chord edge and adapter keybinding/clipboard routing

**Files:**
- Modify: `crates/omnilet-hmi-host/src/host_input.rs`, `crates/omnilet-hmi-host/src/winit_input.rs`
- Create: `crates/omnilet-hmi-host/tests/host_input_d11.rs`
- Modify: `crates/omnilet-hmi-host/tests/host_input_d10.rs` and inline winit shortcut tests only for the deliberately superseded Ctrl+C/X/V and Shortcut-to-Chord expectations

**Interfaces:** consumes Task 0-2 types; produces `HostInputEvent::Chord { chord, repeat }`, adapter `with_keybindings`, `with_clipboard_backend`, action dispatch for all `EditAction` variants, legacy `Shortcut` acceptance, exact caret/action resync.

- [x] **Step 1: Write failing chord/adapter tests** with `winit_chord_emission_and_case`, `adapter_default_and_custom_keybindings`, `adapter_clipboard_actions_and_caret_actions`, `adapter_preedit_repeat_and_unbound_noop`, `adapter_legacy_shortcut_compatibility`.
  Run: `pixi run cargo test -p omnilet-hmi-host --test host_input_d11` and `pixi run cargo test -p omnilet-hmi-host --lib`
  Expected: FAIL (Chord/builder/action routing missing).
- [x] **Step 2: Implement winit chord translation and adapter routing**; update only superseded D10 expectation tests with documented replacements; preserve plain Key/Shift behavior, D8 focus/IME policy and exact caret-action derivation.
  Run: `pixi run cargo test -p omnilet-hmi-host --test host_input --test host_input_d10 --test host_input_caret --test host_input_d11` and `pixi run cargo test -p omnilet-hmi-host --lib`
  Expected: PASS.
- [x] **Step 3: Owning adapter/IME regression and clippy**
  Run: `pixi run cargo test -p omnilet-hmi-host --test input_parity --test input_ime --test host_input --test host_input_caret --test host_input_d10 --test host_input_d11`
  Run: `pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings`
  Expected: PASS.
- [x] **Step 4: Commit**
  `git add crates/omnilet-hmi-host/src/host_input.rs crates/omnilet-hmi-host/src/winit_input.rs crates/omnilet-hmi-host/tests/host_input_d11.rs crates/omnilet-hmi-host/tests/host_input_d10.rs`
  `git commit -m "feat(hmi-host): route configurable keybindings and clipboard actions"`

### Task 4: X11 system clipboard backend and eleventh-line fixed-X11 smoke

**Files:**
- Modify: `crates/omnilet-hmi-host/Cargo.toml` (promote pinned `x11-dl = "=2.21.0"` to dependency)
- Create: `crates/omnilet-hmi-host/src/x11_clipboard.rs`
- Create: `crates/omnilet-hmi-host/examples/support/input_followup_stage.rs`, `crates/omnilet-hmi-host/examples/support/stage_flow.rs` if needed for line budget
- Modify: `crates/omnilet-hmi-host/examples/support/x11_inject.rs`, `crates/omnilet-hmi-host/examples/window_smoke.rs`, `examples/support/edit_closure_stage.rs` (D10 success transition to D11 without exiting; D10 output/failure contracts preserved)
- Create: `docs/plans/track-h-d11-scope/evidence/d11.log`

**Interfaces:** consumes Task 0-3 adapter/clipboard/keymap APIs; produces `X11ClipboardBackend`, `InputFollowupStage::{new, tick, handle_window_event, mark_completed, paths}`, `x11_inject::run_input_followup_sequence`, exact eleven-line success output and fail-closed eleventh-line absence.

- [x] **Step 1: Refactor stage glue and add fail-closed placeholder**: extract D8-D10 event/tick transition glue to keep `window_smoke.rs <=800`; wire D10 `EditClosureStage` tenth-line success to `InputFollowupStage` placeholder that returns an error after tenth line without exiting. Run wrapper command (same fixed-X11 command as D10). Expected: rc nonzero; stdout exact D10 ten lines; stderr contains `WINDOW_SMOKE_ERROR input_followup ...`; no `EDIT_FOLLOWUP_SMOKE` line. Record failure proof in `evidence/d11.log`.
- [x] **Step 2: Implement X11ClipboardBackend and full InputFollowupStage/XTEST sequence** per contract pins; guarded keymap/pointer/focus/topmost checks, PIT-32 release cleanup, exact observations; run wrapper command. Expected: rc=0, exact eleven lines, one `IME_CANDIDATE` line, zero input_followup/edit_closure errors, engine restored; repeat 3 times exact. Verify file limits <=800.
- [x] **Step 3: Owning tests, workspace gates and evidence**:
  `pixi run cargo test -p omnilet-hmi-host`
  `pixi run cargo test -p omnilet-hmi-render`
  `pixi run cargo clippy --workspace --all-targets -- -D warnings`
  `pixi run gate-cargo-deny`
  `pixi run check-goldens`
  `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh window_smoke`
  Expected: all rc=0; write `evidence/d11.log` with failure proof, commands, exact stdout/stderr, counts, repeats, clipboard cleanup note.
- [x] **Step 4: Commit**
  `git add ...` including Cargo.toml/Cargo.lock, library, examples, evidence
  `git commit -m "test(hmi-host): prove editing follow-up with eleventh X11 smoke line"`

### Task 5: Living docs, full gates, and archive closeout

**Files:** modify `docs/modules/hmi-input.md`, `hmi-host.md`, `docs/modules/README.md`, `docs/plans/README.md`, `docs/plans/mvp-long-range/PLAN.md`, `.agents/memorys/status.md`, `.agents/memorys/pitfalls.md` (only if a new pitfall occurs), append `evidence/d11.log`, then `git mv docs/plans/track-h-d11-scope docs/plans/_archive/track-h-d11-scope`.

**Interfaces:** consumes Tasks 0-4; produces documented D11 keybindings/word/clipboard/tenth-to-eleventh smoke contract, synced indexes/status, tracked evidence, archived plan, clean tree.

- [x] **Step 1: Update living docs/index/status/plan header**: document keybinding table and custom binding API, word segmentation and deletion semantics, clipboard backend/internal-system fallback and paste validation, D10 Ctrl+C/X/V supersession, eleven-line smoke/failure semantics, residual clipboard/desktop side effects; update D10 historical statements; update plan index and long-range D11 row; keep status <=18000 tokens; update D11 plan header delivered/archived.
- [x] **Step 2: Run full gates**:
  `pixi run cargo test --workspace`, `pixi run cargo clippy --workspace --all-targets -- -D warnings`, `pixi run check-goldens`, `pixi run test-unit`, `pixi run ci-all`, `pixi run accept-mvp`, `pixi run language-gate`, `python3 scripts/check-memory-budget.py`, fixed-X11 wrapper smoke. Expected all rc=0; workspace tests >= baseline 315 passed/15 ignored plus D11; ci-all 0 red/23; accept-mvp pass; memory <=18000; exact eleven lines with one `IME_CANDIDATE`; append exact outputs/counts to `evidence/d11.log`.
- [x] **Step 3: Archive and commit**: `git mv docs/plans/track-h-d11-scope docs/plans/_archive/track-h-d11-scope`; run `pixi run agent-sync` after status changes; ensure no stale active plan path; `git add ...`; commit `docs(hmi): close Track H D11 input follow-up round`; push and confirm clean tree.

## Review Focus

1. **Test/acceptance coverage is executable** — every D11 requirement maps to a named test file, exact command and pass criteria; no implementation task lacks failing-first tests or full-gate closure.
2. **Keybinding contract is deterministic** — default table, exact modifiers, duplicate rejection, unbind, repeat/preedit/unbound no-op, and WinIT chord shape are all pinned and tested.
3. **Word editing stays UTF-8 safe and history-consistent** — segmentation, selection collapse/delete, coalescing breaks, callbacks, undo/redo and bounds are covered for ASCII/CJK/mixed inputs.
4. **Clipboard semantics are explicit and atomic** — internal/system precedence, best-effort mirror, fallback, cut/paste handler rollback, paste NUL/1024 validation and selection replacement are tested with fake backends before the X11 backend.
5. **D1-D10 invariants and fixed-X11 prefix are honest** — first ten lines unchanged, exact eleventh line only on success, failure no eleventh line, full-vs-partial pixels, caret actions, file limits and evidence tracked.

## Test/acceptance re-review record (2026-12-27, sequential 3-role review)

Sequential review roles: Test & Acceptance officer, Correctness officer, Evidence & Integration officer. The first pass on the D11 extension identified the following gaps and all were folded into this plan: F1 word-selection extension scope was ambiguous -> explicitly deferred and selection collapse/delete pinned; F2 clipboard backend failure/atomicity semantics were under-specified -> internal-authoritative/system-mirror, fallback, cut rollback and paste validation pinned; F3 D10 Ctrl+C/X/V no-op tests would conflict with D11 -> superseded test list and preserved D1-D9/D10 invariants pinned; F4 eleventh smoke line/failure path and `window_smoke.rs` 800-line pressure were under-specified -> exact line, first-ten prefix, fail-closed path, file-budget extraction and XTEST observations pinned; F5 keybinding persistence/dependency uncertainty -> programmatic-only scope and existing pinned `x11-dl` promotion pinned; F6 acceptance matrix lacked exact test names/commands/counts -> matrix and baseline guard added.

Verdict: **pass with no CRITICAL/HIGH/MEDIUM blocking findings** on test and acceptance coverage; one LOW residual note remains: real system clipboard behavior depends on X11 selection ownership and the shared desktop, so backend timeout/ownership cleanup is verified through the fixed-X11 stage and not scripted as a separate failure harness. Execution gate remains **NOT opened** pending explicit user start authorization after this plan review.

## Closeout record (2026-12-27, delivered and archived)

- **Delivery**: Tasks 0-5 executed in order.
  - Task 0: `keymap.rs` (`BindingKey`, `KeyChord`, `EditAction`, `KeybindingError`, `KeybindingSet`) + `tests/keymap_d11.rs` (4 tests).
  - Task 1: word movement/deletion (`EditKey::WordLeft/Right/DeleteWordLeft/Right`, `editor/word.rs`) + `tests/input_word_d11.rs` (5 tests).
  - Task 2: clipboard contract (`clipboard.rs`), `InputEditor::{selected_text, paste_text}`, `DynamicSession::paste_text` + `tests/input_session_d11.rs` (5 tests).
  - Task 3: winit `Chord` emission, adapter keybinding/clipboard routing, legacy shortcut compatibility + `tests/host_input_d11.rs` (5 tests), winit chord test supersession.
  - Task 4: X11 CLIPBOARD/UTF8_STRING backend (`x11_clipboard.rs`, pinned `x11-dl = "=2.21.0"` promoted, no new crate/version), `InputFollowupStage`, `x11_followup.rs` guarded sequence, failure placeholder proof, exact eleventh fixed-X11 line, evidence `evidence/d11.log`.
  - Task 5: living docs (`hmi-input.md`, `hmi-host.md`, module index, plans index, long-range plan), full gates, archive move, status/memory sync.
- **Measured results**: hmi-render 77; hmi-host 110 default + 15 ignored; workspace 334 passed + 15 ignored; compiler 267; workspace clippy `-D warnings` clean; `check-goldens` pass with D1-D10 hashes unchanged; `test-unit` pass; `ci-all` 0 red / 23 tasks; `accept-mvp` pass; `language-gate` pass; memory budget <= 18000 tokens; fixed-X11 smoke exact eleven lines with one `IME_CANDIDATE` line, three repeated runs byte-identical; failure placeholder proof rc=1 with ten stdout lines and `WINDOW_SMOKE_ERROR input_followup placeholder` and no eleventh line.
- **Residual**: shared-desktop clipboard side effects (stage clears then leaves system clipboard `ab cdab cd`, briefly owns CLIPBOARD selection, releases ownership on Drop, requires dedicated/quiescent X11 desktop); worker timeout/cleanup proven through fixed-X11 stage rather than separate failure harness; persisted keybinding config, rich clipboard formats, multiline, Shift+Ctrl word selection, Primary middle-click paste, direct IBus/AT-SPI and non-X11 hosts remain non-goals.
- **Archived path**: `docs/plans/_archive/track-h-d11-scope/PLAN.md`; evidence `docs/plans/_archive/track-h-d11-scope/evidence/d11.log`.
