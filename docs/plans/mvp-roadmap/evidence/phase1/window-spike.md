# Phase 1 Task 1.0 — window-form spike

**Opened**: 2026-12-17 | **Timebox**: <= 1 day | **Operator**: opencode agent

## Pre-registered decision rule (written BEFORE any probe run)

Source: `docs/plans/_archive/mvp-phase1/PLAN.md` Task 1.0 Step 1.

Compare (A) existing OSR frame path + Rust window present/blit versus (B) CEF
native window mode. Choose **B only if** all five probes pass with no blocking
platform unknowns and with no more custom host glue than A; otherwise choose **A**.

The five probes (same compiled+signed counter fixture and same viewport for both):
1. open + resize + clean close
2. render the real compiled+signed counter package
3. read page state via debug channel
4. simulate click + assert state
5. save a screenshot under Xvfb

Measurement notes: glue = lines of host code written specifically to make the
window/presentation path work (excluding shared fixture/compile/verification
code). Any UNVERIFIED probe counts as a failed probe. No preference-based verdict.

## Environment

- Host: Linux x86_64, Xorg `:0` was running; Xvfb absent from system PATH, so
  Xvfb 1.20.13 was downloaded with `apt-get download xvfb` and extracted to
  `/tmp/opencode/xvfb-root` (no root installation).
- Fixture: compiler counter fixture compiled with `--target web --mode dev`
  from `compiler/tests/fixtures/counter` to `/tmp/opencode/counter-web`
  (9 artifacts, detached Ed25519 signature `manifest.sig`).

## Results

(pending)

### Pre-registered rule (verbatim from the file before any probe run)

> Compare (A) existing OSR frame path + Rust window present/blit versus (B) CEF
> native window mode. Choose **B only if** all five probes pass with no blocking
> platform unknowns and with no more custom host glue than A; otherwise choose **A**.

## Measurement table

| Probe | A: OSR + Rust X11 window blit | B: CEF native window |
|---|---|---|
| 1. open + resize + clean close | PASS (after spike fixes; see failures) | PASS |
| 2. render compiled+signed counter package | PASS (`0/a/b`) | PASS (`0/a/b`) |
| 3. read page state via debug channel (CDP) | PASS | PASS |
| 4. simulate click + assert state (CDP Input) | PASS (`1/a/b`) | PASS (`1/a/b`) |
| 5. screenshot under Xvfb | PASS (CDP PNG + X11 PNG) | PASS (CDP PNG + X11 PNG) |

Shared setup: viewport 800x600 -> resize 1024x768; fixture `/tmp/opencode/counter-web`
(compiled counter, 9 artifacts, manifest sha256 `642e92b9...`, sig sha256 `1b36c430...`);
`DISPLAY=:99` Xvfb 1024x768x24; CDP direct WebSocket (Node 26 built-in).

### A results (`window-spike-a.json`, `window-spike-a-*.png`)

- open 0.13 s, X11 window 800x600 (`omnilet-osr-spike`), clean close rc=0.
- CDP state `texts=["0","a","b"]`, click -> `["1","a","b"]`, url `omnilet://app/index.html`.
- initial X11 window snapshot nonwhite bbox `[13,16,44,88]` (same content as CDP screenshot).
- resize to 1024x768: page inner `[1024,768]`, xwininfo 1024x768 (requires `host.was_resized()`).
- stderr: click/CDP/snap/resize/close logged; one window only after boot-before-window fix.

### B results (`window-spike-b.json`, `window-spike-b-*.png`)

- open 0.16 s, CEF-created X11 top-level window 800x600 (`omnilet-native-spike`), clean close rc=0.
- CDP state `texts=["0","a","b"]`, click -> `["1","a","b"]`, url `file:///tmp/opencode/counter-web/index.html`.
- initial X11 window snapshot nonwhite bbox `[13,16,44,88]`.
- resize via XResizeWindow 1024x768: page inner `[1024,768]`, xwininfo 1024x768 with no host glue.

### Glue notes

- A: 133-line throwaway probe (X11 window creation, XPutImage blit loop, resize/close
  commands) plus temporary production edits: 5-line frame accessor and 1-line
  `host.was_resized()` resize fix. Presentation/painting is manual host code; input is
  not forwarded by the probe (CDP click), so production A would also need input forwarding.
- B: 140-line throwaway probe, of which window-specific glue is the settings flag
  (`windowless_rendering_enabled: false`), EngineApp skipping the three headless switches,
  and `WindowInfo` native bounds (~10-15 lines of production change); CEF creates/manages
  the native window and handles resize. 30-line snap helper + stdin loop are shared probe
  scaffolding. Sharing existing serving/bridge/cage handlers is a port of already-written
  code; the probe loaded the same package bytes via `file://` rather than duplicating them.
- Equal-or-less glue: B has less custom host glue than A.

### Failures encountered during measurement

- A attempt 1 created a window in every CEF child process because the X11 window was created
  before `CefBackend::boot()`; fixed by booting first (CEF-01 ordering).
- A attempt 2 (existing resize path) left page innerWidth at 800x600 after resizing to
  1024x768; adding `host.was_resized()` made it update to 1024x768. The OSR backend resize
  comment currently claims invalidate alone is sufficient — measured false.
- No failures on B. No blocking platform unknowns under the Phase 1 Xvfb/X11 gate.

## Verdict

**B wins: CEF native window mode.** All five probes pass for both; B has no blocking platform
unknowns and less custom host glue than A (CEF owns the native X11 window, resize and
presentation; no manual blit/frame-accessor/resize-fix path). A passes only after adding a
frame accessor, a `was_resized()` fix, and manual window/blit/input code; it is the losing
option. Per the task, the "if A wins register GPU-compositing review item" clause is not
triggered. Throwaway probe examples and temporary production probes were removed after the
verdict; Task 1.1 implements the B branch.
