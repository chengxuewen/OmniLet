# omnilet-container SDD (behavioral clauses)

> Clause heads `## CEF-NN:` are the trace anchors; test comments cite `// spec: CEF-NN`.
> Provenance marks: `crash-witnessed` = observed on the 2026-10-19 spike (cef_backend T1/T2), not second-hand knowledge.

## CEF-01: boot-order (process launch contract)

- **Precondition**: before any CEF C-API call
- **Operation**: strictly in this order: `load libcef.so` (loader resolution) → `api_hash(sys::CEF_API_VERSION_LAST, 0)` (context handshake) → `Args::new()` → `App` object construction (the wrap_app product exists before execute_process) → `execute_process(Some(main_args), Some(&mut app), null)`
- **Expected**: the browser process's execute_process returns -1; a child process returns >= 0 and then exits untouched (no further CEF calls)
- **Boundary** (all crash-witnessed):
  - calling `cef_command_line_create` before api_hash → internal wrap null → immediate_crash (SIGTRAP)
  - passing a `None` app to execute_process → `CefApp_CToCpp invalid version -1` crash (cef-rs examples/osr's `Some(&mut app)` form is the canonical shape)
- **Verification**: `crates/omnilet-cef/examples/cef_lifecycle.rs` (contract-API full lifecycle, 2026-10-19 painted=true)
- **Addendum (2026-10-19, crash-witnessed)**: **in-process cargo test is unusable** — libtest's `--ignored/--test-threads` flags are parsed by Chromium's command-line parser and CHECK-crash (`Unrecognized option: 'type'` + SIGTRAP). CEF lifecycle verification **can only run through the standalone example process**; test-matrix T1's coverage of omnilet-cef = compile/pure-function layer, behavioral verification lives in the example lane (CI automation = a future CEF-CI slice; the runner needs pixi deps + `cargo run --example`)

## CEF-02: headless-launch (no-X launch contract)

- **Precondition**: no `$DISPLAY` (server/CI/bare industrial box)
- **Operation**: `on_before_command_line_processing` injects two switches: `headless=new` **and** `ozone-platform=headless` (headless alone is not enough — the Ozone platform layer still selects x11, crash-witnessed)
- **Expected**: initialize returns 1; OSR frames arrive through `on_paint`
- **Boundary**: GPU/EGL logs a burst of `Could not open the default X display` ERROR lines and then **falls back to software GL successfully** — the error log is not a failure signal; judge by painted/pixels only (T2 measured: non-black sampling held across 1924 frames)
- **Verification**: spike rc=0 asserts `painted && nonblack>10`

## CEF-03: loader-path (library search contract)

- **Precondition**: dev environment `cargo run --example` (the binary sits in an examples/ subdirectory)
- **Operation**: `LD_LIBRARY_PATH=target/debug` (libcef.so lands there); CEF resource paths point explicitly at target/debug through `resources_dir_path`/`locales_dir_path`
- **Expected**: the loader resolves libcef.so
- **Boundary (productized 2026-12-17, Task 2.3 / D37 card 6)**: the install tree uses `bin/omnilet-container` (preflight wrapper) -> `bin/omnilet-container.bin` (rpath `$ORIGIN/../lib`) and `lib/` holding `libcef.so` plus CEF resources/locales next to it; CEF resource resolution is parameterized (env `OMNILET_CEF_RESOURCES_DIR` / `OMNILET_CEF_LOCALES_DIR`, then binary-adjacent `resources.pak`, then prefix `lib/resources.pak`, then the dev target fallback); dev-only RUNPATH entries are stripped from the packaged binary; `scripts/dist.sh` builds `omnilet-<version>-linux-x86_64.tar.gz` and an optional deb from the same tree.
- **Verification**: `pixi run test-dist` extracts the tar.gz into a temp prefix and runs a signed fixture with cleared `LD_LIBRARY_PATH` (rc=0, `probe=OK`); wrapper reports `ENGINE_MISSING_DEP` on the planted-red missing-library tree; `ldd` reports no "not found".

## CEF-04: runtime-deps (delivery dependency list)

- **Operation**: the target system's runtime = libcef.so's ldd closure (30+ here: libnss3/libgbm/libdrm/libasound/atk/cups/gtk3 family/gnutls family…, all satisfied by Ubuntu 20.04 minimal desktop)
- **Expected**: a slim desktop/industrial distribution runs after installing this list (absent conda/apt version conflicts)
- **Boundary (frozen 2026-12-17, Task 2.3 / D37 cards 6-7)**: `scripts/dist.sh` generates `install-manifest.json` (schema `scripts/dist/install-manifest.schema.json`) with `runtimeDeps` (soname + owning dpkg package where present), `debDepends`, file hashes/sizes, and `environmentFloor`; the optional deb's `Depends:` comes from the same `debDepends` list; the conda-forge path that provided webkit2gtk-4.1 is **dead** (glibc 2.34 wall; D16 settled on CEF, so that road is no longer needed)
- **Verification**: `pixi run test-dist` validates manifest fields, `dpkg-deb -I` metadata/Depends, and `dpkg-deb -c` contents without root; `ldd target/debug/libcef.so | grep 'not found'` is empty

## CEF-05: security-stance (sandbox position statement)

- **Operation**: `Settings.no_sandbox = true` (cef-rs's default posture; the feature=sandbox flag is what turns on Chromium's process sandbox)
- **Expected**: OmniLet's security promise is **always and only** at the omnilet layer (D8 chain: signature fail-closed / three-layer permissions / allowlist filter / renderer crash-domain isolation); the CEF process sandbox is an internal hardening option and is **not, and is not to be treated as,** the product's security boundary
- **Boundary**: enabling the CEF sandbox feature later (distribution security audit requirement) is a separate decision, not a change here
- **Verification**: Settings field construction + this clause's review record

## CEF-06: offline serving lane (directory-level offline package serving)

- **Operation (2026-10-20 revision, synchronous in-memory serving)**: `load_offline_dir(dir)` holds the directory; the RRH `resource_handler` callback → `resolve_omnilet(url)` (traversal guard = omnilet-protocol semantics) → whole file read into memory → `OfflineResHandler` (`wrap_resource_handler!`) serves synchronously: `process_request` calls `cont()` and returns 1 immediately; `response_headers` sets status 200 + **bare mime** (see PIT-1) + `set_charset("utf-8")` + `response_length` = real byte count; `read` copies chunks, returns 0 at EOF. The scheme is registered at boot (STANDARD|LOCAL|SECURE|CORS bit combination, CEF-01 ordering).
  - The old ResourceManager async directory-provider route is **abandoned**: under the external-pump headless setup the provider never completes (2026-10-19 root-cause); the StreamResourceHandler route is **abandoned**: it serves an empty stream (proven by the paint probe in the same round).
- **Expected**: omnilet:// requests hit the serving counter (`offline_served()>0`) and the page's final pixels are provable — lifecycle example `green=true pixel=(0,170,68)` (2026-10-20 measured); `omnilet-protocol::resolve`'s traversal-guard semantics ARE the serving semantics (unit tests share both ends)
- **Boundary (cef-rs 154 string archaeology conclusion, do not re-trip)**: `Request::url()` returns `CefStringUserfreeUtf16` — **no as_str/Display**; the only string route is `CefStringUtf16::from(&u).as_slice() → String::from_utf16_lossy` (helper `cef_url_str`). Only the utf8 family has as_str
- **Verification**: `crates/omnilet-cef/examples/cef_lifecycle.rs` LIFECYCLE-RESULT (painted + served double assertion, 2026-10-19 measured `painted=true offline_served=1`)

## CEF-07: browser→render task channel behavior findings (T7 scene, 2026-10-19)

- **Measured (headless=new + OSR software rendering + external pump + no_sandbox, cef-rs 154.5 / cef 154.0.34 / Linux)**:
  - `CefFrame::SendProcessMessage`: **alive** (both directions, channel delivered, canary-proven)
  - `V8Context::eval` (render-local): **alive** (retval readable, typeof echoed back in the measurement)
  - `CefFrame::ExecuteJavaScript` (browser-initiated): **not sent** (no effect on the same IPC base; was_hidden/set_focus wakeups ineffective; with or without a script url)
  - cef-rs message_router wrapper `on_context_created`: **cefQuery was always installed** (V8 native registration succeeded; the old "absent" line was a misreading produced by probing through the dead frame-execute leg — overturned by the 2026-10-20 D20 probe)
- **Decision**: the omnilet bridge protocol is **built on the verified channels** (process message both directions + render-local V8Context::eval callback dispatch), not on frame-execute. The wrapper's cefQuery path IS used since D20 — see CEF-10 for its two hard requirements; the V8 function-injection leg waits on availability verification of a cef-rs V8 factory helper (without a helper, fall back to a fetch-shaped bridge: omnilet://__bridge XHR, RRH answering synchronously)
- **Verification face**: since 2026-10-20 (D20 ruling A, `6f18578`) the bridge lane is **live** — the lifecycle example reports `hits=3` + `echo_roundtrip=true`, and that is the formal gate. The earlier "expected-blocked (hits=0 is not a failure)" shape is history, kept only as the pre-D20 record.
- **Addendum**: the PAGE-PIXEL proof shape is kept (offline page center pixel exactly matches served content = end-to-end content verification, strengthened by T6)

## CEF-08: windowless OSR must disable GPU compositing (2026-10-20 black-frame investigation)

- **Rule**: `on_before_command_line_processing` must `append_switch("disable-gpu-compositing")` (alongside CEF-02's two switches).
- **Symptom signature**: the GPU compositor's commit surface and the OnPaint buffer are different memory — OnPaint receives a **full frame of alpha=0 transparent black**, or flickering white frames; an alpha-nonzero pixel count of 0 is the intrinsic fingerprint (center sampling is not enough, do not trust a single point).
- **Measured**: with the switch added, the navigation clear-to-white flash disappeared; the pixel proof is stable.

## CEF-09: cage — nav/resource/popup three gates fail-closed (2026-10-20, T8 landed)

- **Operation**: `on_before_browse` (top-nav outside the allowlist → return 1 + audit line), `on_before_resource_load` (sub-resource out of list → block), `OnQuery` (popup → deny + audit) — three gates wired to D13's default policy; the decision layer = `cage.rs` pure logic (decide_navigation/resource/popup + audit), zero CEF dependency.
- **Expected**: policy changes go through `set_request_filter`/`set_navigation_policy` (the WebViewBackend trait face) → cage.rs single-point read/write; gate decisions run inside the read lock (concurrency discipline same as the bridge registry).
- **Fail-closed on the error paths (2026-12-14, panel finding)**: a gate that cannot read its request, or cannot take the cage read lock (poisoned), **blocks** and records `rule=cage-unavailable`; it does not allow. A policy setter that cannot take the write lock records `[AUDIT] error kind=policy-set …` instead of failing silently — with the gates fail-closed, an unapplied policy leaves the process blocking, not open.
- **Boundary**: the audit line is one line per event on the process **stderr** — `[AUDIT] blocked kind=… app=… url=… rule=… ts=…` (app = the package directory name until manifest v1 carries a signed appId, open item P3; ts = epoch millis). A structured audit bus belongs to the console slice, not this layer.
- **Verification**: `cargo test -p omnilet-cef` (4 decide/audit cases green); live face = the lifecycle example shows no popup/cross-gate navigation misfire (rc=0 throughout).

## CEF-10: message_router wrapper's two-callback cefQuery requirement + non-null eval output slots (2026-10-20 D20 probe, final)

- **Rule one (PIT-3)**: cef-rs `RendererSideV8Handler` validates the cefQuery object's `onSuccess`/`onFailure` through `value_bykey → is_function`; a missing member reads back undefined and trips the type-function guard → **sends nothing, silently (JS sees no exception)**. The facade's BOOTSTRAP_JS must provide both callbacks (swallowing internally is fine).
- **Rule two (PIT-4)**: if either of `CefV8Context::eval`'s retval/exception output slots is null, the C layer **returns false and sets no exception**. Always pass `Some(&mut Option<...>)` containers for both slots.
- **Verification**: lifecycle example T7 acceptance (hits=3 + echo_roundtrip=true); violating either rule manifests as "eval succeeded but the message vanished" — this clause is the diagnostic manual.

## CEF-11: custom-scheme registration — the four privilege bits (2026-12-14, audit A16)

- **Rule**: `on_register_custom_schemes` registers `omnilet` with `STANDARD | LOCAL | SECURE | CORS_ENABLED` (`crates/omnilet-cef/src/lib.rs`). These bits are the wire-level privilege grant for every offline page: changing one changes what page JavaScript may do, so they are a contract, not a tuning knob.
- **What each bit grants**:
  - `STANDARD` — the scheme is a normal URL scheme (parsed, relative URLs resolve, ordinary origin semantics) instead of an opaque one.
  - `LOCAL` — pages load as local content, so the loader does not apply the network-origin restrictions that would otherwise block a handler-served origin.
  - `SECURE` — the origin is a trusted/secure context: `window.isSecureContext === true`, which is what makes `crypto.subtle`, service workers and the secure-only APIs reachable from an offline page.
  - `CORS_ENABLED` — the origin may take part in cross-origin requests under the usual CORS rules.
- **Why all four**: the lane serves a packaged app from `omnilet://`, so it needs both web-platform features (a secure context) and same-origin asset fetches; without `STANDARD`/`LOCAL` the local package reads as an opaque remote origin and the runtime's module loads fail. `SECURE` is what lets the facade touch `crypto` at all.
- **Attacker-facing consequence — read before widening anything**: `SECURE` + `CORS_ENABLED` mean code served by the offline handler runs with a trusted origin's privileges. The safety argument therefore rests entirely on (a) the handler being the only thing that can answer on that scheme — CEF-06 synchronous in-memory serving, guarded against `..` segments by `omnilet-protocol::resolve` — a **lexical** check, not canonicalization or symlink containment — and (b) the nav/resource/popup cage (CEF-09). Registering a second scheme with the same bits, or letting any remote origin answer on `omnilet://`, would hand trusted-origin privileges to foreign content.
- **Attribution note**: the in-code comment cites "D8 serving lane", but D8 never rules on scheme bits. This clause is their ruling surface (recorded 2026-12-14, audit item A16); a change lands here first, then in code.
- **Verification face**: no in-process unit test is possible — `SchemeRegistrar` is a CEF object and CEF forbids in-process test harnesses (CEF-01 addendum). The available proof is example-level: the lifecycle page asserts `window.isSecureContext === true` plus one cross-origin fetch. **Not yet asserted**; until it is, the bits are documented, not proven.

## CEF-12: failure and degradation contract (2026-12-14, audit A17)

- **Principle**: the container's obligation is to make a failure **observable** — one `WebviewEvent` plus one audit line — and never to invent a user interface. The host decides what the user sees; the engine decides what the host is told.
- **No interface change is needed**: `WebviewEvent::Failed { error }` already exists in `crates/omnilet-webview` (`LoadStarted` / `LoadFinished` / `Failed`), so this contract does not touch the D12-add4 freeze.

| Failure class | Host signal (contract) | User-visible fallback | Status 2026-12-14 |
|---|---|---|---|
| offline-package load refusal (missing manifest, path escape) | `Failed { error }` + audit line | host decides (typically an error frame) | the entry check is **existence-only** (`manifest.json` present); no signature, no schema validation, and a *malformed* manifest is refused nowhere at runtime. **No `Failed` is emitted** — not wired |
| renderer subprocess death | `Failed { error }` + relaunch policy | host re-creates the view or shows a crash surface | **not wired**: `on_render_process_terminated` has no implementation anywhere in the tree (the name survives only in design notes) |
| navigation / sub-resource / popup blocked by the cage | audit line only — a blocked sub-resource is not a page failure | page continues, degraded | wired (CEF-09, `cage.rs`) |
| hot-update failure | staging discarded, current version keeps running (D8-5) | none needed — the old version is the fallback | SDK-side design only (update slice, open item P2) |
| engine/manifest version mismatch | explicit error, never a crash | launch refused | the schema field exists and a validator runs **inside a test file**, not in the runtime; enforcement at the container entry is future work |

- **The honest summary**: of five failure classes, one is wired end-to-end (the cage); one refuses only a *missing* file and tells the host nothing; three are design-only. `WebviewEvent::Failed` is declared and **never produced** — a variant nobody emits is worse than a missing one, because it reads as coverage.
- **Verification face**: no in-process test is possible (CEF-01 addendum). Proving renderer death requires killing the child process from the example lane; until that exists, the row above stays "not wired".
- **Code-gap list (2026-12-14 expert panel; registered, NOT fixed by a doc audit)**: these are
  implementation gaps the panel verified in code, kept here so no clause reads as coverage.
  1. ~~No grant/authorization check in bridge dispatch — the registry is keyed by method name and
     `_browser`/`_frame` are discarded (open item P3).~~ **FIXED 2026-12-17 (Task 2.1 / CEF-16)**:
     a dispatch guard consults declared capabilities + sticky grants + host callback before handlers.
  2. The bridge is injected into every V8 context with no origin or app binding, and the cage lets
     `data:` through unconditionally as an "own lane" — latent until the web-view slice or an opened
     navigation policy makes third-party frames reachable.
  3. ~~The three cage gates fail OPEN on their error paths~~ — **FIXED 2026-12-14**: all three block
     on a poisoned lock or a missing request, the setters record an audit error instead of no-oping,
     and two unit tests pin the reason and the audit shape (CEF-09).
  4. ~~No runtime signature verification anywhere~~ — **FIXED 2026-12-14 (D30)**: see CEF-14.
  5. ~~The network filter is armed only in the lifecycle example, never in the shipped container.~~
     **FIXED 2026-12-17 (Task 2.4 / CEF-18)**: the shipped container arms the fail-closed
     omnilet-only request filter before create/load; non-omnilet URLs are blocked and audited.
  6. ~~The audit line carries no app/timestamp and goes to stdout~~ — **FIXED 2026-12-14**: the line
     is `kind/app/url/rule/ts` on stderr, and the formatter is a pure function with a unit test.
- **Registered gap**: the implementation is tracked as open item G5 in `.agents/memorys/status.md`; its trigger is the first host consumer that must react to a failure (at the latest the MVP monitoring acceptance, whitepaper §3.3 "crashes, white screens").

## CEF-13: runtime environment contract — what is proven, what is not (2026-12-14, audit A18)

- **Rule**: a support claim may cite only a row marked **proven** below. A row marked `unmeasured` is neither supported nor unsupported — it carries no promise, and no doc may round it up to one.

| Environment | Status | Evidence |
|---|---|---|
| Headless: no `$DISPLAY`, server/CI/bare industrial box | **proven** | CEF-02 (`headless=new` + `ozone-platform=headless`, software-GL fallback, non-black sampling over 1924 frames) |
| X11 display present | **proven** (Xvfb + Xorg :0, 2026-12-17) | CEF-15: native window host opened, rendered/clicked counter fixture, resized 800x600->1024x768, closed cleanly (Task 1.0/1.1 evidence); Wayland remains assumed |
| Wayland | **assumed** — XWayland path only, never measured here | design note in the cef-backend plan; not a test result |
| Ubuntu 20.04 minimal desktop satisfies the runtime closure | **proven, one point** — a measurement, not a distro matrix | CEF-04 (`libcef.so` ldd closure, 30+ entries) |
| Any other distribution | `unmeasured` | — |
| CPU floor (standard mode) | **proven** (Ubuntu 20.04 x86_64, 2026-12-17) | Task 2.3: `taskset -c 0` completed headless launch in 0.47s and windowed startup; manifest floor `cpuCoresMin=1` |
| RAM floor (standard mode) | **proven** (Ubuntu 20.04 x86_64, 2026-12-17) | Task 2.3: `/usr/bin/time -v` peak RSS 182 MiB headless, 201 MiB windowed X11; manifest floor `memoryMiBMin=512` (measured peak + headroom) |
| GPU floor for standard mode | **software path proven** (headless); no discrete GPU requirement | CEF-02 software-GL fallback; Task 2.3 host ran with software rendering; HMI GPU floor separate |
| GPU floor for the HMI self-draw mode (wgpu adapter class) | `unmeasured` | post-MVP Track H; not promised by the standard-mode floor |
| Machine-readable runtime dependency list | **produced** (2026-12-17, Task 2.3) | `install-manifest.json` `runtimeDeps` + `debDepends` generated from the ldd closure; `pixi run test-dist` validates deb metadata/contents |

- **Why this clause exists in this shape**: the table separates measured single-point claims from unmeasured rows so a support claim cites only proven entries; Task 2.3 measured the single-distro floor (CPU/RAM/software GPU) and recorded the manifest fields, while other distros/architectures/Wayland/HMI GPU remain explicitly unmeasured.
- **Consequence for docs**: `tech-whitepaper` §9 lists performance *targets*, not floors — do not cite them as minimum requirements.
- **Registered gap**: non-Ubuntu distributions, other architectures, Wayland, and HMI GPU floor remain unmeasured (G6 closed for the measured single-distro baseline per D37 card 7).

## CEF-14: package authentication at the entry (2026-12-14, D30)

- **Rule**: before anything loads, `--dir` authenticates the package. `manifest.sig` carries an
  Ed25519 signature over the **exact bytes** of `manifest.json` (detached, D30 F1 — neither side
  re-serializes, so there is no canonicalization to disagree about). The `keyId` selects a pinned
  public key; an unknown id is a refusal, never a fallback. Then every listed file's `sha256` and
  byte size are checked against the manifest.
- **Fail-closed**: a missing `manifest.sig`, a non-base64 or non-64-byte value, a bad signature, an
  unknown `keyId`, an unsupported `schemaVersion`, a missing listed file, or a hash/size mismatch
  each refuse the package with a named error and rc=1. Nothing is best-effort.
- **Key custody (D30 F3)**: debug builds pin the repository's TEST-ONLY `dev-1` key. A **release**
  build does not contain those bytes at all — it requires `OMNILET_RELEASE_KEY_ID` and
  `OMNILET_RELEASE_PUBLIC_KEY_FILE` at compile time, and the build fails without them. Measured:
  `cargo check --release` without them = rc=101 naming the variable; with them = rc=0.
- **Verification**: seven unit tests in `crates/omnilet-container/src/verify.rs` (accept, tampered
  file, tampered manifest, wrong key, missing sig, unknown keyId, the old 4-byte placeholder), plus
  the measured six-shape tamper matrix in the plan's evidence directory. The lifecycle example and
  the browser tier's container leg both still pass on a signed package.
- **Not implemented**: D8-2's second (standby) key slot and rollover notices — the verifier honours
  `keyId` but only one key is pinned per build; production custody (KMS/HSM) is the console slice (E2).

## CEF-15: windowed Linux host B0 — CEF native window mode (2026-12-17, Phase 1 Task 1.0/1.1/1.2)

- **Rule (B branch, measured winner)**: `BootOptions { windowed, debug_port }` selects the mode at
  process boot; `CefBackend::boot_with` stays CEF-01 ordered (a pre-scan only picks mode/port; no
  argument is rejected before `execute_process`). Windowed mode sets
  `windowless_rendering_enabled=false`, uses `WindowInfo { parent_window: 0, runtime_style: ALLOY,
  windowless_rendering_enabled: 0 }` so CEF owns the native X11 window, omits the three headless
  switches (`headless=new`, `ozone-platform=headless`, `disable-gpu-compositing`), and appends
  `disable-lcd-text` so glyph rasterization is identical under Xvfb and a real Xorg display.
- **CLI / dev shell**: existing `--dir <path>` stays the headless proof lane (`LOADED ... probe=OK`).
  `--window --dir <path>` opens the native window (800x600) and runs the same fail-closed
  `verify_package` check; `--dev-unpacked` is the explicit dev-only verification bypass;
  `--watch` enables bounded hot reload (<=512 files, depth<=8, 300ms quiet debounce; signed packages
  re-verify before reload; windowed only); `--debug-port <p>` is loopback-only CDP (default 9222
  windowed, 0 headless; 0 disables; 1024-65535 otherwise). Named errors: `ENGINE_BOOT_FAILED`,
  `PACKAGE_MISSING_MANIFEST`, `PACKAGE_MISSING_SIGNATURE`, `PACKAGE_BAD_SIGNATURE`,
  `PACKAGE_TAMPERED`, `INVALID_DEBUG_PORT`, `INVALID_ARGS`, `WATCH_REQUIRES_WINDOW`.
- **Shutdown / resize**: `Page.close` or native close reaches `LifeSpanHandler.on_before_close`,
  sets the shared closed flag, `destroy()` runs, and the host prints `WINDOW-CLOSED` rc=0; native
  window resize updates the page viewport directly (OSR `resize()` also calls `host.was_resized()`,
  spike-measured: invalidate alone left innerWidth stale).
- **Debug-only test hook**: `OMNILET_TEST_ENGINE_BOOT_FAIL=1` returns `ENGINE_BOOT_FAILED` rc=1
  (compiled out of release builds) for Task 1.2 engine-boot failure injection.
- **Verification**: `docs/plans/mvp-roadmap/evidence/phase1/window-spike.md` (both A/B five-probe matrix,
  B verdict), `task-1.1.log`, `e2e/report.json` + screenshot baselines; `cargo test -p
  omnilet-container` 21 tests; testlab `linux-host` provider with failure injections; T4 manual
  visual check passed 2026-12-17 (`t4-manual.md`).

## CEF-16: signed appId and P3 permission lane (2026-12-17, D37 cards 1-3)

- **Rule**: `manifest.json` v1 requires a signed `appId` matching
  `^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$`; missing/invalid ids refuse with
  `PACKAGE_MISSING_APP_ID` (D37 card 1). The single bridge dispatch guard (D29/D8-3)
  reads declared capabilities only from the verified signed sidecar, consults sticky
  per-(appId, capability word) grants, grants `storage` silently with audit, and routes
  other/unknown sensitivity through the host callback ABI with default deny (D37 card 3;
  no built-in dialog, MVP exclusion unchanged).
- **State**: per-app root `<state>/apps/<appId>/` (`OMNILET_STATE_DIR` override;
  `XDG_STATE_HOME/omnilet` or `$HOME/.local/state/omnilet` default) holds `grants.json`,
  `audit.jsonl`, and the out-of-package `storage/` root; package serving still serves only
  the package dir. Grants survive update/rollback/downgrade/remove-re-add (D37 card 2).
- **Testing hook**: `OMNILET_TEST_PERMISSION_DECISION=allow|deny` (debug builds only) scripts
  the non-interactive host decision for E2E; default host denies high-sensitivity words.
- **Verification**: `crates/omnilet-container/src/verify.rs` appId/capability tests,
  `permission.rs` grant-state/callback/audit tests, `crates/omnilet-cef/src/lib.rs` dispatch
  guard test, testlab `permissions` scenario; evidence
  `docs/plans/mvp-roadmap/evidence/phase2/task-2.1.log` and `evidence/e2e/report.json`.

## CEF-17: P2 update slice — atomic switch, dry-run, supervisor rollback, disable list (2026-12-17, D37 cards 4-5)

- **State**: per-app root `<state>/apps/<appId>/` holds `state.json` (`schemaVersion`, `current`,
  `previous`, `attempts`, `lastFailure`), `versions/<packageVersion>/`, `events.jsonl`, and the
  launch `ready.marker`. The launched `--dir` slot is a symlink switched atomically to the new
  version directory; N=1 retention keeps current + previous.
- **CLI**: `--dir <slot> --update <candidate> [--dry-run] [--disable-list <signed-json>]` verifies
  candidate/slot, enforces matching signed `appId`, applies manifest `files[]` diff into staging,
  verifies staging, switches atomically, and prints JSON; `--status --dir <slot>` prints state JSON;
  `--supervise --dir <slot>` counts attempts + ready marker and rolls back after 3 consecutive
  pre-ready failures; `--disable-list` verifies the detached signature (`<file>.sig`) and refuses
  listed app versions with `VERSION_DISABLED`. Dry-run shares verification/decision and mutates
  nothing. Named failures: `UPDATE_APP_ID_MISMATCH`, `UPDATE_BAD_SIGNATURE`, `UPDATE_BAD_HASH`,
  `UPDATE_TRUNCATED`, `UPDATE_STORAGE_FULL`, `UPDATE_SWITCH_FAILED`, `UPDATE_SAME_VERSION`,
  `UPDATE_INVALID_MANIFEST`, `UPDATE_INVALID_VERSION`, `VERSION_DISABLED`, `UPDATE_ROLLED_BACK`.
- **Verification**: `crates/omnilet-container/src/update.rs` unit tests (dry-run zero mutation,
  appId mismatch, storage-full/switch interruption leave current intact, atomic switch + rollback,
  disable-list signature/refusal); testlab `update` scenario 14/14 cases (install, dry-run, six
  fault injections, apply/switch, 3-strike crash rollback, healthy reset); evidence
  `docs/plans/mvp-roadmap/evidence/phase2/task-2.2.log` and `evidence/e2e/update/report.json`.

## CEF-18: D2 sandbox isolation — per-app storage, fail-closed network filter, path denial audit (2026-12-17, Task 2.4)

- **Rule**: each signed `appId` gets its own out-of-package storage root
  `<state>/apps/<appId>/storage` (`sandbox::storage_root_for`); invalid/traversal appIds fail
  closed with `SANDBOX_STORAGE_DENIED` (storage roots never shared, cross-app writes land in
  separate trees). The shipped container arms `sandbox::request_filter` before create/load:
  `omnilet://` is allowed, every other URL (http/https/ws/file/data) is blocked by the cage with
  `[AUDIT] blocked kind=resource app=<appId> url=<url> rule=request-filter`. Navigation policy
  stays default-closed. `OfflineProvider::resolve_omnilet` rejects traversal/absolute/encoded-dot
  paths before protocol resolution and audits `[AUDIT] blocked kind=path app=<appId> url=<url>
  rule=host-sensitive-path`; `omnilet-protocol::resolve` remains the traversal-proof serving gate.
- **Verification**: `crates/omnilet-container/src/sandbox.rs` filter/storage/path unit tests,
  `crates/omnilet-cef/src/lib.rs` path audit path, testlab `sandbox` scenario 5/5 (network blocked
  audit, path denial audit, per-app storage root, A/B isolation, no cross-app leak); evidence
  `docs/plans/mvp-roadmap/evidence/phase2/task-2.4.log` and `evidence/e2e/sandbox/report.json`.

## CEF-19: HTTP update download and retained-version rollback reuse (2026-12-17, Phase 3 Task 3.3 / D38 card 6)

- **Rule**: `--dir <slot> --update-url <base> [--dry-run] [--disable-list <signed-json>]`
  (mutually exclusive with `--update`) fetches `<base>/manifest.json`, `<base>/manifest.sig`,
  and every file listed in `manifest.files[]` over HTTP (`ureq`, 15s global timeout, redirects
  disabled) into a private temporary staging directory with per-body and total size caps,
  safe-relative-path validation, and manifest schema checks; then reuses `verify_package`,
  directory diff, atomic switch, state/events, and disable-list behavior. Named fail-closed
  errors: `UPDATE_DOWNLOAD_FAILED`, `UPDATE_DOWNLOAD_STATUS`, `UPDATE_DOWNLOAD_TOO_LARGE`,
  `UPDATE_TRUNCATED`, `UPDATE_INVALID_MANIFEST`; staging is removed on both success and failure
  and the current installed version stays untouched on error.
- **Retained-version reuse**: updating to a version already retained in `versions/<version>`
  (server rollback pointer) reuses the existing directory only when its detached signature
  verifies and its exact `manifest.json` bytes match the verified candidate; otherwise
  `UPDATE_VERSION_EXISTS` fails closed.
- **Test double boundary**: `scripts/cdn-server.mjs` is a read-only HTTP server over the
  filesystem object store (GET/HEAD only, no listings, traversal blocked). Production object
  storage/CDN, HTTPS, proxy, and cache behavior remain explicitly unverified (D38 card 6).
- **Verification**: `crates/omnilet-container/src/update_http.rs` tests (success/dry-run,
  404/truncated/tampered/traversal/oversize/scheme refusals, state untouched), `update.rs`
  retained-version reuse test; console full chain 25/25 cases (publish v1 -> HTTP update ->
  probe OK -> publish v2 -> update/probe -> console rollback -> update back to v1/probe OK) and
  testlab `full-release-chain` scenario; evidence under
  `docs/plans/mvp-roadmap/evidence/phase3/`.

## CEF-20: mobile bridge note — C ABI, Android storage lane, and engine runner (2026-12-18, Phase 4 Task 4.7)

- **Rule**: the Android host embeds the shared container through C ABI v1 over thin JNI glue;
  `ContainerView` serves only the verified package root and injects `omnilet-runtime.js` and
  `omnilet-bridge.js`. JS-engine `storageGet`/`storageSet` and Android WebView
  `OmniLetBridge.storageGet`/`storageSet` both route through `crates/omnilet-abi/src/mobile_storage.rs`
  on the shared `PermissionGate` and per-app state root (`storage/store.json`, grants, audit);
  undeclared capabilities fail closed with `CAPABILITY_DENIED` (no bridge bypass).
- **Engine runner**: `omnilet-engine-runner --engine <rquickjs|v8|jsc> --script <path>` prints
  canonical JSON or a blocked envelope with a named reason; `scripts/engine_consistency.py`
  (`pixi run engine-consistency`) compares the shared business/worker fixtures across engines
  and supports `--planted-bad`. JSC remains blocked (`JSC_REQUIRES_MACOS`) while Task 4.6 is
  blocked, so R1 stays open; rquickjs and V8 match on the host.
- **Status per D44**: Android lite E2E, C ABI, engine abstraction, dual channels, Worker
  contracts, permissions and Worker evidence are recorded; B1/B2/B4/F2/R1 and iOS boxes stay
  unchecked, and `accept-mvp` stays non-zero until real macOS verification. See
  `docs/modules/mobile.md` and `docs/plans/mvp-roadmap/evidence/phase4/task-4.7.log`.
