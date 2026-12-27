# Track H D9 — Real X11 IME Service, Candidate Window, and Caret-x Geometry Implementation Plan

> Status: ✅ delivered 2026-12-27 | opened 2026-12-27 | archived 2026-12-27 at `docs/plans/_archive/track-h-d9-real-ime-caret/PLAN.md` | evidence `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log`
> Goal: connect the fixed Linux X11 winit XIM path to the system ibus/libpinyin service, verify real preedit/commit and candidate-window presence, and replace D8's full-input-box IME cursor area with exact caret-x geometry from the renderer layout.
> Attachments: none — PLAN.md only
> Rulings: D55 (2026-12-24: Track H opened; new DisplayList ops or version changes need a new ruling); D51 (2026-12-23: B performance/HMI foundation and C industrial HMI/configuration positioning); D28 (plan shape), D33/C4 (English-only), C2 (no circled glyphs); D8 delivered (`docs/plans/_archive/track-h-d8-host-input/PLAN.md`); Adjudications 1-6 (2026-12-27, user-adjudicated one by one; A/A/A/A/A/A; see Adjudication record); Panel review findings F1-F6 (2026-12-27, user-adjudicated one by one; A/A/A/A/A/A; see Panel finding adjudications).
> Program authority: `docs/plans/mvp-long-range/PLAN.md` Phase D Task D9; delivered dependency `docs/plans/_archive/track-h-d8-host-input/PLAN.md`.
> Execution gate: **OPENED 2026-12-27** — user authorized start of `track-h-d9-real-ime-caret`; Tasks 0-5 delivered and archived 2026-12-27 (Task 0/1 probe passed before Tasks 2-5).

## Adjudication record (2026-12-27, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | Real IME access path: keep winit's X11 XIM path and connect to system ibus + libpinyin (A) | No direct IBus D-Bus client or custom Xlib/XIM binding in D9; explicit `XMODIFIERS=@im=ibus`; accept winit X11 position-only cursor area and XIM spot limitations |
| 2 | Fixed-X11 environment: use system ibus on `DISPLAY=:0`; save/switch/restore the active engine through a command-level shell wrapper with trap (A) | Smoke stays pure test code; fail-closed when ibus/libpinyin unavailable; restore engine on success/failure/timeout; dedicated or quiescent desktop prerequisite remains |
| 3 | Caret-x geometry source: expose a pure caret-rect query in `omnilet-hmi-render` shared with the render path, with a thin session wrapper (A) | No `DynamicFrame` public field change, no DisplayList op or Renderer trait change; tests cover ASCII/CJK/preedit/cursor movement |
| 4 | IME cursor area semantics: caret marker `{x: rounded suffix_x, y: inner.y, width: 1, height: inner.height}`; recompute after each successful event and emit only on change (A) | Matches D7 rendered 1px caret; D7/D8 goldens and rendering unchanged; preedit internal composition-cursor geometry remains a follow-up non-goal |
| 5 | Service lifecycle/external disable: keep D8 focus-authority policy; do not auto-re-enable on `Ime::Disabled`; measure and document winit XIM service destroy/fallback behavior (A) | `Disabled` remains notification-only; automatic recovery is deferred to a later platform round with a real recovery signal; sync/async mode effects recorded |
| 6 | Verification contract: extend `window_smoke` keeping the eight lines unchanged and appending ninth `IME_SMOKE ...`; hard-assert real preedit/commit and exact caret-x actions, hard-assert candidate-window presence via before/during screenshot diff, record candidate bbox/offset without hard-asserting placement (A) | Do not lock a specific committed Hanzi (libpinyin frecency varies); fail-closed on missing ibus/engine/screenshot/preedit/commit/candidate; placeholder candidate position remains a documented XIM boundary |

### Panel finding adjudications (2026-12-27, user-adjudicated one by one; findings F1-F6)

| # | Finding | Decision (all A) |
|---|---|---|
| F1 | HIGH: no pre-implementation winit XIM + ibus/libpinyin feasibility probe | Add Task 0/1 feasibility probe measuring real `Ime` events and candidate observability before production changes; fail-stop if the path fails |
| F2 | HIGH: candidate-window screenshot assertion under-specified | Fixed contract: precheck `gnome-screenshot` and Python Pillow, wait for real non-empty `Ime::Preedit`, capture before/during with unchanged window origin, require changed pixels outside the focused input rect, record bbox/outside-bbox/pixel count/offset in evidence; fail-closed diagnostics |
| F3 | MEDIUM: caret rounding, API and `Ime::Enabled` old path not closed | `omnilet-hmi-render` exposes float caret geometry plus integer-pixel conversion helper with a rasterized 1px-caret pixel-alignment test; `DynamicSession` thin wrapper; update both `dispatch_ime(Enabled)` and `resync`, cover ASCII/CJK/preedit/cursor moves and failure bounds |
| F4 | MEDIUM: post-eighth-line lifecycle and ninth `IME_SMOKE` contract missing | Same event loop explicit two-stage state machine: D8 host stage prints eighth line without exiting, then independent `ImeStage` with bounded deadline; success prints exact `IME_SMOKE preedit=1 commit=1 candidate=1 caret=exact`; failure/timeout prints `WINDOW_SMOKE_ERROR ime ...` and no ninth line |
| F5 | MEDIUM: engine wrapper env/restore details and sync mode undefined | Tracked shell wrapper script under `scripts/`: require caller-provided `DISPLAY`/`XAUTHORITY`, export `XMODIFIERS=@im=ibus`/`IBUS_ENABLE_SYNC_MODE=1`, precheck ibus/libpinyin/screenshot/Pillow before switching, capture/switch/verify/restore engine via trap on EXIT/INT/TERM, stderr-only diagnostics, stdout only smoke lines, propagate exit code |
| F6 | MEDIUM: XIM destroy/fallback measurement has no task/evidence artifact | Include one controlled ibus service interruption/restart phase in the feasibility probe with trap recovery, record winit event trace and recovery behavior in evidence, default smoke never restarts ibus; if restore cannot be guaranteed record blocked and label source-read/unverified, never measured |

Open items: none skipped. Follow-up items intentionally outside D9: preedit internal composition-cursor rendering/geometry, direct IBus D-Bus/custom candidate-window implementation, exact candidate-window placement assertion, non-X11 hosts, clipboard/selection/undo/multiline, local WebView OSR.

## Global Constraints

- All commands go through `pixi run` (D11); every task ends with one reviewable commit.
- Tracked docs and source comments are English-only (D33/C4); no circled-number glyphs (C2).
- Never weaken, skip, or bypass a gate; evidence is tracked, never gitignored (PIT-17).
- Files stay under 800 lines; no `unwrap()` outside Rust tests; clippy `-D warnings`; edition 2024; do not run broad `cargo fmt` (edit-safety section 12); format only touched files with `pixi run rustfmt --edition 2024 <file>`.
- No new runtime dependency and no new Cargo dependency. `x11-dl = "=2.21.0"` dev-dependency already exists in `crates/omnilet-hmi-host/Cargo.toml`; external fixed-desktop tools `ibus`/libpinyin, `gnome-screenshot`, and `python3` with Pillow are runtime prerequisites checked fail-closed before engine switching, never silently skipped.
- Fixed Linux X11 baseline remains the only host target: Ubuntu 20.04 x86_64, `DISPLAY=:0`, `XAUTHORITY=/run/user/1000/gdm/Xauthority` passed explicitly in commands, never hardcoded in source. The wrapper requires the caller to export `DISPLAY` and `XAUTHORITY`; it exports `XMODIFIERS=@im=ibus` and `IBUS_ENABLE_SYNC_MODE=1` for the fixed baseline.
- Existing D1-D8 golden hashes, parity goldens, frozen Renderer three ops, and the exact eight-line fixed-X11 smoke prefix remain byte-identical in content and order. The ninth line is appended only on success: `IME_SMOKE preedit=1 commit=1 candidate=1 caret=exact`. Failure/timeout prints `WINDOW_SMOKE_ERROR ime ...` to stderr and exits nonzero without printing the ninth line; the first eight lines may already be on stdout.
- Task 0/1 probe is a hard gate: the Task 1 baseline winit XIM + ibus/libpinyin probe (non-empty Preedit observed, non-empty CJK Commit observed, candidate screenshot diff outside the input/window rect, exit 0) and the `--restart-service` lifecycle measurement must both pass on the fixed desktop before Task 2 production changes begin. If either fails, stop, record the exact failure in `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/task0-probe.log`, and return for adjudication. The default smoke never restarts ibus.
- Wrapper contract (`scripts/run_fixed_x11_ime.sh <example-name> [extra-args...]`): `set -euo pipefail`; fail before switching if `DISPLAY`/`XAUTHORITY` unset, `ibus` missing, `ibus list-engine` lacks `libpinyin`, `gnome-screenshot` missing, or `python3`/Pillow missing; capture current engine via `ibus engine`, require non-empty and rc 0; switch to `libpinyin`, verify current engine equals `libpinyin`; install `trap` on `EXIT`, `INT`, `TERM` that restores the old engine and verifies restoration (INT -> 130, TERM -> 143; restoration failure overrides success); run `pixi run cargo run -p omnilet-hmi-host --example "$example" "${extra_args[@]}"` and propagate its exit code; write environment/engine diagnostics to stderr only, keeping stdout reserved for the example's own output. Cleanup/restore must run on command failure and timeout.
- Screenshot-diff contract (`scripts/ime_screenshot_diff.py --before PATH --during PATH --input-rect X,Y,W,H`): load both PNGs with Pillow, require identical dimensions and valid non-negative input rect (zero width/height allowed = empty inside), compute changed pixels (any channel difference > 0) and print one JSON object to stdout: `{"bbox":[l,t,r,b]|null,"outside_bbox":[l,t,r,b]|null,"inside_pixels":N,"outside_pixels":N}`; exit nonzero with stderr diagnostics on missing file/PIL error/size mismatch/invalid rect. The outside region is the full image minus `input-rect`. Candidate presence in smoke requires `outside_bbox` non-null and `outside_pixels >= 16`; actual bbox/outside_pixels and offset relative to the focused input rect are recorded in `IME_CANDIDATE ...` diagnostics and evidence.
- Probe/smoke screenshot contract: capture before screenshot with `gnome-screenshot -f <temp-before.png>` before IME key injection; capture during screenshot synchronously on the first non-empty `Ime::Preedit` event with `gnome-screenshot -f <temp-during.png>`; assert `window.inner_position()` is unchanged between before and during captures; temp paths use `std::env::temp_dir()` with `omnilet-d9-ime-<pid>-before.png`/`-during.png`; smoke passes the focused input node rect converted to root coordinates (`inner_position + node.rect`) as `--input-rect`; remove temp PNGs after success, keep paths in failure diagnostics.
- Caret geometry contract (Task 2-3): `omnilet-hmi-render::dynamic_input` gains `InputCaretRect { x: f32, y: f32, width: f32, height: f32 }`, `InputCaretPixels { x: u32, y: u32, width: u32, height: u32 }`, `pub fn input_caret_rect(tree: &DynamicNode, frame: &DynamicFrame, state: &InputRenderState, fonts: &FontRegistry) -> Result<Option<InputCaretRect>, DynamicLayoutError>`, and `pub fn input_caret_pixels(caret: InputCaretRect) -> Result<InputCaretPixels, DynamicLayoutError>`; re-export them from `omnilet_hmi_render::dynamic`. Geometry uses the same prefix/preedit shaping and inner-rect calculation as the rendered 1px caret: `x = inner.x + prefix_width + preedit_width`, `y = inner.y`, `width = 1.0`, `height = inner.height`; no focused input returns `Ok(None)`. Integer conversion starts with `x.round()`/`y.round()`/`width.round()`/`height.round()` and rejects negative/NaN/overflow/non-positive dimensions with `DynamicLayoutError::InvalidInput`; the rasterized 1px-caret pixel-column test is authoritative: if Skia paints a different column, adjust `input_caret_pixels`, not the test.
- `DynamicSession::input_caret(&self) -> Result<Option<InputCaretPixels>, DynamicError>` wraps the renderer query using its current editor render state, tree, frame, and fonts. `HostInputAdapter` maps `InputCaretPixels` to `ImeCursorArea { x, y, width, height }`; `dispatch_ime(Enabled)` and `resync` both use this query (no remaining full-node `focused_area`), emit `SetImeCursorArea` only when the area differs from `last_area`, and fail closed on missing caret/error using existing D8 error atomicity.
- IME stage contract (Task 4): same `window_smoke` event loop, explicit two-stage progression. `HostStage` prints `HOST_INPUT_SMOKE focus=3 first=ac second=d input=5 confirm=1` and does not set `done`/exit; `Smoke` then creates a fresh `ImeStage` (fresh `EDIT_SCRIPT` session 360x240, full initial frame). `ImeStage` deadline is 8 seconds (`IME_TIMEOUT = Duration::from_secs(8)`), separate from D8's 5-second host deadline. XTEST sequence after focus gate: click first input center, wait 250 ms, inject `n`, `i` (40 ms between events), wait 800 ms, inject `space`, then `Completed`; all keymap/focus/coordinate/topmost guards from `x11_inject.rs` apply; failure sends `HostSmokeEvent::Failed`. `ImeStage` tracks observed non-empty `Ime::Preedit`, observed non-empty CJK `Ime::Commit` inserted into focused input uid 2 with `inputCalls == 1`, every `SetImeCursorArea` action exactly matching `session.input_caret()`, candidate screenshot diff passing (`outside_pixels >= 16`, `outside_bbox` non-null), final focused uid 2, session pixels equal full raster. Only then print `IME_SMOKE preedit=1 commit=1 candidate=1 caret=exact`, set `done = true`, exit 0.
- Shared-desktop residual risks remain: `focus_window()` steals focus; `XWarpPointer`/XTEST move the pointer and emit pointer events; a guard failure after `XWarpPointer` may leave the pointer moved; a small check-to-event race remains; temporary ibus engine switching and Task 0 service restart have side effects; use a dedicated or quiescent X11 desktop and keep engine restore fail-closed.
- Scope boundary: no real OS IME work on Wayland/Windows/macOS, no AT-SPI, no clipboard/global shortcuts/selection/undo/redo/multiline/textarea/select/checkbox/radio, no `v-model`/input types/validation/maxlength, no DisplayList v4 or new ops, no compiler/Web runtime/golden changes, no CSS/font manifest changes, no performance thresholds or WebView comparisons, no local WebView OSR, no OS-level partial presentation, no D6 full-surface-damage optimization.
- Plan state authority is the header line plus the `docs/plans/README.md` row (D28), never checkbox counts.
- Keep `.agents/memorys/status.md` under `gate-memory-budget` (18000 tokens); compress replaced text if needed.

## Review Focus

1. **Task 0/1 probe gates production work** — real ibus/libpinyin through winit XIM must produce non-empty preedit, non-empty CJK commit, and observable candidate screenshot diff on the fixed desktop; `--restart-service` must record actual winit `Ime` behaviour and restore engine/service; failure stops the round. Pinned by `scripts/run_fixed_x11_ime.sh` + `examples/ime_probe.rs` + `evidence/task0-probe.log`.
2. **Caret geometry stays single-source and pixel-aligned** — renderer caret, query, integer conversion, session wrapper, and both adapter paths agree for ASCII/CJK/preedit/cursor movement, and `Ime::Enabled` re-emits caret-marker area not the old full box; pinned by hmi-render pixel-column test and host_input action tests.
3. **Eight-line prefix and failure atomicity stay intact** — D8 host stage output/state remains unchanged; eighth line does not exit; IME failure/timeout produces `WINDOW_SMOKE_ERROR ime ...` and no ninth line; success prints exact ninth line and exits 0; pinned by `window_smoke`/`ImeStage` integration and `evidence/d9.log`.
4. **Candidate proof is honest and reproducible** — precheck tools before switching engine, wait for real preedit before during screenshot, window origin unchanged, outside-input pixel threshold and bbox recorded, no hard assertion of candidate placement, no false pass from preedit text inside input; pinned by screenshot diff unit tests and fixed-X11 smoke.
5. **Wrapper env/restore and lifecycle boundaries fail closed** — wrapper never pollutes stdout, restores old engine on success/failure/timeout, records `IBUS_ENABLE_SYNC_MODE=1`, and Task 0 services are restored; unsupported/unavailable cases are recorded as blocked/unverified, never claimed measured; pinned by Task 0/1 commands, wrapper diagnostics, and evidence logs.

---

### Task 0: Fixed-X11 IME environment wrapper and screenshot diff tools

**Files:**
- Create: `scripts/run_fixed_x11_ime.sh`
- Create: `scripts/ime_screenshot_diff.py`
- Create: `scripts/test_ime_screenshot_diff.py`

**Interfaces:**
- Produces: executable wrapper `bash scripts/run_fixed_x11_ime.sh <example-name> [extra-args...]` implementing the wrapper contract in Global Constraints.
- Produces: `python3 scripts/ime_screenshot_diff.py --before PATH --during PATH --input-rect X,Y,W,H` printing the JSON metrics object and exit status per Global Constraints.
- Consumes: system `ibus`, `libpinyin`, `gnome-screenshot`, `python3` + Pillow on fixed desktop; `pixi run cargo run -p omnilet-hmi-host --example ...` invocation.

- [x] **Step 1: Write failing screenshot-diff unit tests**
Create `scripts/test_ime_screenshot_diff.py` with unittest cases invoking `python3 scripts/ime_screenshot_diff.py` via subprocess on Pillow-generated temp PNGs (so the CLI contract is exercised despite the hyphenated script name):
- identical images -> `bbox` null, `outside_pixels == 0`, `inside_pixels == 0`;
- difference only inside `--input-rect` -> `outside_pixels == 0`, `outside_bbox` null, `inside_pixels` equals changed pixel count;
- difference outside input rect -> `outside_bbox` equals changed region, `outside_pixels` equals count, bbox includes it;
- zero-size input rect (`0,0,0,0`) counts all changes as outside;
- dimension mismatch/invalid rect/missing file -> nonzero exit and stderr diagnostic.
Run: `python3 -m unittest scripts.test_ime_screenshot_diff`
Expected: FAIL — script missing or CLI contract absent.

- [x] **Step 2: Implement `scripts/ime_screenshot_diff.py`**
Implement deterministic per-pixel diff with Pillow `Image`/`ImageChops.difference`, dimensions/rect validation, JSON stdout, nonzero error exit; keep the script under 800 lines and standard-library only besides Pillow.
Run: `python3 -m unittest scripts.test_ime_screenshot_diff`
Expected: PASS.

- [x] **Step 3: Implement `scripts/run_fixed_x11_ime.sh`**
Implement the Global Constraints wrapper contract: require non-empty `DISPLAY`/`XAUTHORITY`; export `XMODIFIERS=@im=ibus` and `IBUS_ENABLE_SYNC_MODE=1`; precheck commands/engine/candidate tools before engine mutation; capture/switch/verify/restore engine via EXIT/INT/TERM trap; stderr-only diagnostics; stdout clean; run `pixi run cargo run -p omnilet-hmi-host --example "$example" "${extra_args[@]}"`; propagate exit code. Ensure script has shebang and executable bit (`chmod +x`).
Run:
```bash
bash -n scripts/run_fixed_x11_ime.sh
pixi run gate-scripts-lint
```
Expected: both PASS.

- [x] **Step 4: Commit**
```bash
git add scripts/run_fixed_x11_ime.sh scripts/ime_screenshot_diff.py scripts/test_ime_screenshot_diff.py
git commit -m "feat(hmi-host): add fixed-X11 IME wrapper and screenshot diff tools"
```

---

### Task 1: Feasibility and lifecycle probe (hard gate)

**Files:**
- Create: `crates/omnilet-hmi-host/examples/ime_probe.rs`
- Create: `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/task0-probe.log`

**Interfaces:**
- Produces: `cargo run -p omnilet-hmi-host --example ime_probe` baseline mode and `--restart-service` mode, invoked through `scripts/run_fixed_x11_ime.sh`.
- Consumes: `winit 0.30.13`, existing dev-dependency `x11-dl = "=2.21.0"` (already in manifest/lock), Task 0 wrapper and `scripts/ime_screenshot_diff.py`, fixed X11 window event loop/focus/XTEST guard patterns from `examples/window_smoke.rs` and `examples/support/x11_inject.rs`.
- Probe output contract (stdout lines, stderr diagnostics allowed): `IME_PROBE before=<path> during=<path> window_rect=<x>,<y>,<w>,<h>`, `IME_PROBE event=Enabled|Preedit|Commit|Disabled ...`, `IME_PROBE candidate=<json>`, `IME_PROBE result=baseline_pass` on baseline success; `IME_PROBE restart_rc=<n> restart_ms=<n> events_after=<n> recovery_preedit=yes|no recovery_commit=yes|no result=lifecycle_measured` on restart measurement. Exit nonzero if window/scale/focus/XTEST/tool/diff setup fails or deadline expires.

- [x] **Step 1: Verify the probe entry is initially missing**
Run: `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh ime_probe`
Expected: FAIL nonzero (cargo reports missing example; wrapper restores engine; shows probe path is live).

- [x] **Step 2: Implement baseline probe**
Create `ime_probe.rs`: 360x240 winit window (scale==1.0 assertion, focus_window + bounded `has_focus` polling), `set_ime_allowed(true)`, `set_ime_cursor_area` test point, baseline `gnome-screenshot -f` before capture, guarded XTEST injector sending `n`, `i` and after 800 ms `space`, capture during screenshot on first non-empty `Ime::Preedit` with unchanged window origin assertion, run Task 0 diff script with empty input rect `0,0,0,0` (probe window renders no input text, so any before/during change is candidate/window evidence) and print `IME_PROBE candidate=<json>`, log all `WindowEvent::Ime` events, require non-empty Preedit and non-empty non-ASCII Commit and exit 0 within 8 s with `IME_PROBE result=baseline_pass`.
Run: `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh ime_probe`
Expected: PASS exit 0 with `IME_PROBE result=baseline_pass`, non-empty Preedit/Commit lines, candidate JSON with `outside_pixels > 0`; wrapper stderr reports engine restored.

- [x] **Step 3: Add `--restart-service` lifecycle measurement and record evidence**
Add restart mode: after initial focus/IME setup and first `n`,`i` preedit attempt, run `ibus restart --type=direct` (record rc/time), log all winit `Ime` events for up to 4 s (including whether `Enabled`/`Disabled`/preedit/commit occur), attempt post-restart `n`,`i`,`space` injection and record `recovery_preedit`/`recovery_commit`, print `result=lifecycle_measured`; if restart command/service fails to return, exit nonzero with diagnostic so wrapper restore fails closed and evidence records blocked. Record both baseline and restart outputs, `IME_CANDIDATE` metrics, and `ibus engine` before/after values into `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/task0-probe.log`.
Run:
```bash
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh ime_probe
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh ime_probe --restart-service
```
Expected: both PASS exit 0 with baseline result, lifecycle trace lines and engine restored (or STOP/blocked recorded in log and return to user; do not continue Task 2).

- [x] **Step 4: Commit**
```bash
git add crates/omnilet-hmi-host/examples/ime_probe.rs docs/plans/_archive/track-h-d9-real-ime-caret/evidence/task0-probe.log
git commit -m "test(hmi-host): add winit XIM ibus feasibility and lifecycle probe"
```

---

### Task 2: Renderer caret geometry query and pixel conversion helper

**Files:**
- Modify: `crates/omnilet-hmi-render/src/dynamic_input.rs`
- Modify: `crates/omnilet-hmi-render/src/dynamic.rs`
- Modify: `crates/omnilet-hmi-render/tests/dynamic_input.rs`
- Create: `crates/omnilet-hmi-render/tests/input_caret.rs` (new caret tests split out to stay under the 800-line cap)

**Interfaces:**
- Consumes: existing `DynamicNode`, `DynamicFrame`, `InputRenderState`, `FontRegistry`, `measure_width`, `validate_input_state`, `layout_dynamic_with_input`, `rasterize_pixels_with_fonts` in hmi-render tests.
- Produces: `InputCaretRect`, `InputCaretPixels`, `input_caret_rect(tree, frame, state, fonts)`, `input_caret_pixels(caret)` per Global Constraints; re-exported from `omnilet_hmi_render::dynamic`.

- [x] **Step 1: Write failing renderer tests**
Add tests in `crates/omnilet-hmi-render/tests/dynamic_input.rs`:
- `input_caret_query_matches_rendered_caret`: compare `input_caret_rect` result to the frame's 1px height `FillRect` caret for cursor at start/middle/end, ASCII/CJK value, and preedit active; assert x/y/width/height exact and None with no focused input.
- `input_caret_pixels_matches_rasterized_caret_column`: rasterize a focused frame with fractional `suffix_x` and the same DisplayList with the 1px caret `FillRect` removed; assert the changed pixel column(s) equal `input_caret_pixels` x/width and y/height coverage (this test decides the authoritative rounding rule).
- `input_caret_pixels_rejects_invalid_geometry`: negative/NaN/overflow/non-positive values return `Err(DynamicLayoutError::InvalidInput(_))`.
Run: `pixi run cargo test -p omnilet-hmi-render input_caret`
Expected: FAIL — new types/functions missing.

- [x] **Step 2: Implement caret query and pixel conversion**
Factor the existing prefix/preedit/inner-rect caret calculation in `dynamic_input.rs` into a shared private helper used by both rendering and `input_caret_rect`; add the public types/functions and `dynamic.rs` re-exports; implement initial `round()` conversion with bounds/error validation per Global Constraints; keep rendered DisplayList ops, layout output, and goldens identical.
Run: `pixi run cargo test -p omnilet-hmi-render input_caret`
Expected: PASS; if raster pixel-column test disagrees with initial rounding, adjust `input_caret_pixels` to match the rasterized column and rerun until PASS.

- [x] **Step 3: Run owning crate tests and clippy**
Run:
```bash
pixi run cargo test -p omnilet-hmi-render
pixi run cargo clippy -p omnilet-hmi-render --all-targets -- -D warnings
```
Expected: PASS and clippy clean; D7 golden/parity tests unchanged.

- [x] **Step 4: Commit**
```bash
git add crates/omnilet-hmi-render/src/dynamic_input.rs crates/omnilet-hmi-render/src/dynamic.rs crates/omnilet-hmi-render/tests/dynamic_input.rs
git commit -m "feat(hmi-render): add caret geometry query and pixel conversion"
```

---

### Task 3: Session caret wrapper and adapter caret-marker actions

**Files:**
- Modify: `crates/omnilet-hmi-host/src/session.rs`
- Modify: `crates/omnilet-hmi-host/src/host_input.rs`
- Modify: `crates/omnilet-hmi-host/tests/host_input.rs`
- Create: `crates/omnilet-hmi-host/tests/host_input_caret.rs` (new caret tests split out to stay under the 800-line cap)

**Interfaces:**
- Consumes: Task 2 `InputCaretPixels`, `input_caret_rect`, `input_caret_pixels`; `DynamicSession::{tree, frame, editor, render_state}`; D8 `HostInputAdapter`, `ImeCursorArea`, `HostWindowAction`, `HostImeEvent`.
- Produces: `DynamicSession::input_caret(&self) -> Result<Option<InputCaretPixels>, DynamicError>`; `HostInputAdapter` caret-marker `SetImeCursorArea` actions from both `dispatch_ime(Enabled)` and `resync`.

- [x] **Step 1: Write failing adapter/session tests**
Update `crates/omnilet-hmi-host/tests/host_input.rs` for caret-marker expectations and add `caret_x_tracks_cursor_text_and_preedit_actions`:
- first input focus emits `SetImeCursorArea { x: 16, y: 16, width: 1, height: 24 }` (inner rect of first 8x8-padded input), tap outside emits `SetImeAllowed(false)`;
- insert `a`/`b` changes area x; Left/Home/End/Right move caret x and emit area actions only when x changes; Backspace/Delete update x; preedit `ni` includes preedit width in x; commit/cancel update x; second input focus action sequence ends in new caret area with y 64/height 24; repeated unchanged event emits no duplicate area;
- `Ime::Enabled` after `Disabled` emits caret-marker area (not full node rect), restoring D8 notification behavior;
- failure atomicity tests keep no-actions/fail-closed behavior with caret geometry.
Run: `pixi run cargo test -p omnilet-hmi-host --test host_input caret_x`
Expected: FAIL — old full-rect area assertions fail/missing session caret method.

- [x] **Step 2: Implement `DynamicSession::input_caret` and adapter switch**
Add `input_caret` in `session.rs` using current editor render state/tree/frame/fonts and Task 2 query/helper, mapping errors to `DynamicError`; replace `focused_area` in `host_input.rs` with session caret lookup mapping `InputCaretPixels` to `ImeCursorArea`, call it from both `dispatch_ime(Enabled)` and `resync`; preserve D8 focus-authority/error-atomicity/last_area change-only behavior; remove old node-rect area path.
Run: `pixi run cargo test -p omnilet-hmi-host --test host_input`
Expected: PASS all host_input tests.

- [x] **Step 3: Run owning tests and clippy**
Run:
```bash
pixi run cargo test -p omnilet-hmi-host
pixi run cargo test -p omnilet-hmi-render
pixi run cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings
```
Expected: PASS and clippy clean.

- [x] **Step 4: Commit**
```bash
git add crates/omnilet-hmi-host/src/session.rs crates/omnilet-hmi-host/src/host_input.rs crates/omnilet-hmi-host/tests/host_input.rs
git commit -m "feat(hmi-host): emit caret-marker IME cursor areas"
```

---

### Task 4: `window_smoke` IME stage, ninth line, and candidate evidence

**Files:**
- Create: `crates/omnilet-hmi-host/examples/support/ime_stage.rs`
- Modify: `crates/omnilet-hmi-host/examples/window_smoke.rs`
- Modify: `crates/omnilet-hmi-host/examples/support/x11_inject.rs`
- Modify: `crates/omnilet-hmi-host/examples/support/host_stage.rs` (D8 host stage leaves window IME disabled while real ibus is active; ImeStage owns window IME actions)
- Create: `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log`

**Interfaces:**
- Consumes: Task 0 `scripts/ime_screenshot_diff.py`, Task 0 wrapper, Task 1 probe findings/constants, Task 2/3 caret query/actions, existing `HostStage`/`Tick`/`HostSmokeEvent`, `WinitInputState`, `HostInputAdapter`, `DynamicSession`, `edit_helpers::submit_edit_partial`, `x11_inject` guard helpers.
- Produces: `ImeStage::{new, tick, handle_window_event, mark_completed}` in `support/ime_stage.rs`; `x11_inject::run_ime_sequence(proxy, window_xid, first_target)`; `Smoke` two-phase host→IME lifecycle; exact ninth line `IME_SMOKE preedit=1 commit=1 candidate=1 caret=exact`; `IME_CANDIDATE ...` stderr diagnostic and `evidence/d9.log`.

- [x] **Step 1: Add lifecycle transition placeholder and prove failure path**
Add `ImeStage` module skeleton returning an error after eighth line; modify `Smoke` so `HostStage` completion prints the unchanged eighth line and transitions without exiting, and a placeholder IME failure prints `WINDOW_SMOKE_ERROR ime ...` and exits nonzero with no ninth line. Keep existing D8 eight-line prefix output intact.
Run: `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh window_smoke`
Expected: FAIL nonzero with the exact first eight lines on stdout, `WINDOW_SMOKE_ERROR ime ...` on stderr, and no `IME_SMOKE` line (proves lifecycle transition and fail-closed contract).

- [x] **Step 2: Implement `ImeStage`, XTEST IME sequence, candidate screenshot, and ninth-line completion**
Implement `ImeStage` per Global Constraints:
- precheck screenshot/Pillow tools; load fresh `EDIT_SCRIPT` session 360x240, submit full initial frame; capture before screenshot; focus-gate and spawn XTEST helper (`click first input`, wait 250 ms, `n`, `i`, wait 800 ms, `space`, `Completed`; guard checks/keymap validation for `n`, `i`, `space`; failures via `HostSmokeEvent::Failed`).
- process winit events through `WinitInputState`/`HostInputAdapter`; apply `SetImeAllowed` and verify every `SetImeCursorArea` matches `session.input_caret()` before applying `set_ime_cursor_area`; submit partial frame on damage/outcome.
- on first non-empty `Preedit`: require same window origin, capture during screenshot, run `python3 scripts/ime_screenshot_diff.py` with focused input node root rect, require `outside_pixels >= 16` and `outside_bbox` non-null, store JSON and print `IME_CANDIDATE ...` (including bbox/offset relative to input rect) to stderr.
- on non-empty `Commit`: require non-ASCII CJK text present, session first input value equals committed text and `inputCalls == 1`; success requires preedit/commit/candidate/caret checks, focused uid 2, full pixels equality, then `IME_SMOKE preedit=1 commit=1 candidate=1 caret=exact`; set done/exit 0. Failure/timeout/helper error prints `WINDOW_SMOKE_ERROR ime ...`, no ninth line, nonzero.
Run: `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh window_smoke`
Expected: PASS exit 0 with exactly nine stdout lines (first eight unchanged + `IME_SMOKE preedit=1 commit=1 candidate=1 caret=exact`) and stderr containing exactly one `IME_CANDIDATE` JSON/metrics diagnostic.

- [x] **Step 3: Run owning tests, render golden tests, clippy, deny, and record evidence**
Run:
```bash
pixi run cargo test -p omnilet-hmi-host
pixi run cargo test -p omnilet-hmi-render
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run gate-cargo-deny
pixi run check-goldens
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh window_smoke
```
Expected: hmi-host tests pass (including Task 2-3 tests), hmi-render tests pass with D1-D8 golden/parity assertions unchanged, clippy/deny/goldens pass, wrapper smoke exit 0 with nine lines and candidate metrics; create `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log` with exact commands, full nine-line stdout/stderr, `IME_CANDIDATE` metrics, and test summary counts.

- [x] **Step 4: Commit**
```bash
git add crates/omnilet-hmi-host/examples/window_smoke.rs crates/omnilet-hmi-host/examples/support/ime_stage.rs crates/omnilet-hmi-host/examples/support/x11_inject.rs docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log
git commit -m "test(hmi-host): prove real ibus IME candidate and caret-x smoke"
```

---

### Task 5: Living docs, full gates, and archive closeout

**Files:**
- Modify: `docs/modules/hmi-input.md`
- Modify: `docs/modules/hmi-host.md`
- Modify: `docs/modules/hmi-dynamic.md`
- Modify: `docs/modules/hmi-partial.md`
- Modify: `docs/modules/README.md`
- Modify: `docs/plans/mvp-long-range/PLAN.md`
- Modify: `docs/plans/README.md`
- Modify: `docs/plans/_archive/track-h-d9-real-ime-caret/PLAN.md`
- Modify: `.agents/memorys/status.md`
- Modify (append): `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log` (then archive by `git mv` to `docs/plans/_archive/track-h-d9-real-ime-caret/`)
- Modify: `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/task0-probe.log` if Task 1 probe adds final measured notes (moves with directory on archive)

**Interfaces:**
- Consumes: Task 0-4 code/scripts/probe/evidence; D8 living module docs; `docs/plans/README.md`; long-range Phase D Task D9.
- Produces: delivered/archived D9 record and synced living contracts.

- [x] **Step 1: Update living module docs, index, and plan status**
Run `grep -rn "eight lines\|eight-line\|HOST_INPUT_SMOKE\|seven lines\|seven-line\|winit keyboard" docs/modules/` to enumerate living stale wording. Update `docs/modules/hmi-input.md` with a "Real X11 IME, candidate window, and caret-x geometry (D9)" section documenting:
- winit XIM + system ibus/libpinyin fixed baseline, Task 0 probe and lifecycle measurement result (measured vs source-read/blocked boundary), wrapper env/engine restore/sync mode, candidate screenshot diff contract/metrics, caret geometry query/rounding/pixel alignment, session/adapter caret-marker actions and `Enabled`/`resync`, `ImeStage` two-phase smoke and exact ninth line, failure semantics, engine-switch/shared-desktop residual side effects;
- update fixed-X11 smoke block to nine lines, mark D8 eight-line statements as D8 historical/superseded by D9, update non-goals (remove fixed-X11 real IME service/candidate-window/caret-x gap; keep preedit internal composition cursor, exact candidate placement assertion, direct IBus/custom candidate, non-X11 hosts, AT-SPI, clipboard/selection/undo/redo/multiline, OSR out of scope);
- update `docs/modules/hmi-host.md` status/counts/smoke block nine lines/non-goals and `docs/modules/hmi-dynamic.md`/`hmi-partial.md` historical eight-line statements as D8 historical/superseded by D9; update `docs/modules/README.md` hmi host/input rows; update long-range Task D9 status to delivered/archived with evidence path/dependency graph; update `docs/plans/README.md` D9 row to delivered/archived; update PLAN header to ✅ delivered 2026-12-27 with archival line; update `.agents/memorys/status.md` minimally (compress elsewhere if needed to stay <= 18000 tokens); append pitfalls for any newly discovered issue from Task 0-4 if applicable.
- [x] **Step 2: Run full verification gates**
Run:
```bash
grep -rn "eight lines\|eight-line\|HOST_INPUT_SMOKE\|seven lines\|seven-line\|winit keyboard" docs/modules/
pixi run cargo test --workspace
pixi run cargo clippy --workspace --all-targets -- -D warnings
pixi run check-goldens
pixi run test-unit
pixi run ci-all
pixi run accept-mvp
pixi run language-gate
python3 scripts/check-memory-budget.py
DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 30 bash scripts/run_fixed_x11_ime.sh window_smoke
```
Expected: grep hits only historical/superseded or D9 context sections; workspace tests/clippy pass; check-goldens pass with D1-D8 hashes unchanged; test-unit pass; ci-all 0 red / 23 tasks; accept-mvp pass; language-gate pass; memory budget <= 18000; fixed-X11 real IME smoke exit 0 with exact nine lines and candidate metrics; append exact commands and outputs (test counts, nine-line smoke output, golden/hash status, ci-all table) to `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log`.
- [x] **Step 3: Archive and commit**
```bash
git mv docs/plans/_archive/track-h-d9-real-ime-caret docs/plans/_archive/track-h-d9-real-ime-caret
git add docs .agents/memorys/status.md
git commit -m "docs(hmi): close Track H D9 real IME and caret-x round"
```
Ensure no stale active plan path remains in `docs/`/`.agents/`/`AGENTS.md` after the move, and the final working tree is clean.
