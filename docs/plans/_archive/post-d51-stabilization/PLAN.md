# Post-D51 stabilization, cleanup, and A1 renderer benchmark Implementation Plan

> Status: ✅ delivered | opened 2026-12-23 | delivered 2026-12-23
> Goal: restore a green gate chain, complete the D51 compiler cleanup, and produce the renderer-level A1 benchmark evidence so the B/C/D direction is backed by measured proof.
> Attachments: none — PLAN.md only
> Rulings: D51 (2026-12-23: retire external mini-program targets, B performance foundation/C industrial HMI wedge/D one-runtime architecture, A1 repurposed to renderer-level benchmark); D47 (G2 logic-only baseline); D44/D48/D49/D50 (platform and gate context); D24/D28/D33/C4 (anchors, plan shape, English-only). Known-risk register entry for RUSTSEC-2026-0709 is the P0 trigger.
> Execution gate: **OPENED** by user 2026-12-23 (explicit user go: "start execution"); execute Tasks 1-4 sequentially.
> Revision: rev 2 (2026-12-23) — expert-panel review fixes F1-F9 applied; Adjudication 1 (A1 pass criterion) ruled A by the user (see Adjudication record).

## Global Constraints

- All commands go through `pixi run` (D11); every task ends with a reviewable commit.
- Tracked docs are English-only (D33/C4); no circled-number glyphs (C2).
- Never weaken, skip, or bypass a gate. `gate-cargo-deny` must be made green by fixing the dependency, not by editing `deny.toml` or waiving the advisory (always-on constraints 2 and 5).
- `Cargo.toml` changes ship with `Cargo.lock`; `package.json` dependency removal ships with `pnpm-lock.yaml` (lockfile discipline).
- Files stay under 800 lines; no `unwrap()` outside Rust tests; strict TypeScript; clippy `-D warnings`; no secrets in code, fixtures, logs, or evidence.
- No broad `cargo fmt`; format only touched files with `rustfmt --edition 2024 <file>` when needed (edit-safety section 12).
- Evidence is tracked under the named evidence directory and never gitignored (PIT-17). T3-sim never ticks T4.
- External blockers stay honest: `B1/B2/B4` remain blocked until a real macOS/iOS resource exists (D44); `accept-mvp` and `release-gate` remain non-zero while any entry is open.
- D51 scope: external mini-program compilation targets are retired; the own runtime/Web package is the only live product target; WeChat-target cleanup is this plan's Task 2.
- Thresholds in `scripts/perf_baselines.json` are read-only; this plan invents no new performance pass/fail threshold. A1 records a reproducible renderer-level benchmark vs a baseline, not a marketing claim.
- A1 pass criterion (Adjudication 1, user ruled A, 2026-12-23): A1 passes only when a reproducible renderer-level benchmark record exists with complete environment metadata, non-empty raw samples for the own runtime and at least one WebView/CEF baseline, a baseline comparison, and explicit gaps. Pass means the evidence record is complete, not that performance is superior; any performance-superiority claim or numeric threshold requires a separate later ruling.
- Plan state authority is the header line plus the `docs/plans/README.md` row (D28), never checkbox counts.

## Review Focus

1. **rquickjs upgrade changes lite runtime semantics or bindgen output** — storageGet/storageSet, eval error reporting, worker isolation, and permission boundaries must behave identically after the 0.15.0 upgrade; pinned by `crates/omnilet-jsengine/tests/engine_contract.rs`, `pixi run engine-consistency`, `pixi run test-unit`, and the worker/permission tests.
2. **D51 cleanup leaves dangling WeChat imports, goldens, or locked dependencies, or breaks the Web/container chain** — a deleted target that still compiles into a test fixture is worse than a documented retired target; pinned by `compiler/src/d51-cleanup.test.ts`, `pixi run test-unit`, `pixi run test-ui-web`, `pixi run test-e2e-container`, and `pixi run check-goldens`.
3. **Gate bypass through cleanup** — deleting WeChat tests must not delete retained Web/container coverage, and dependency cleanup must not weaken `deny.toml`; pinned by the full `pixi run ci-all` and the A1/acceptance tests.
4. **A1 benchmark measures logic only or fabricates a threshold** — a benchmark that only times `setData` is not renderer-level; pinned by `scripts/test_renderer_benchmark.py` validator/resource tests and by the explicit gaps field in `a1-renderer-baseline.json`.
5. **Acceptance/docs drift after A1 closes** — `test_known_risks.py` and `accept-mvp` must tell the truth when A1 moves to pass while B1/B2/B4 remain blocked; pinned by updated `scripts/test_known_risks.py` assertions and a fresh `pixi run accept-mvp`.

---

### Task 1: Upgrade rquickjs for RUSTSEC-2026-0709 (P0 security gate)

**Files:**
- Modify: `crates/omnilet-jsengine/Cargo.toml`
- Modify: `Cargo.lock`
- Modify: `crates/omnilet-jsengine/src/rquickjs_backend.rs` (only API adaptations required by 0.15.0)
- Modify: `docs/governance/known-risk-register.md`
- Modify: `.agents/memorys/status.md`
- Test: existing `crates/omnilet-jsengine/tests/engine_contract.rs`, `scripts/engine_consistency.py`, and the real `gate-cargo-deny` task

**Interfaces:**
- Consumes: current `ScriptEngine` / `ScriptEngineFactory` contract and `RQuickJsFactory` / `RQuickJsEngine` exports in `crates/omnilet-jsengine`.
- Produces: `rquickjs = { version = "=0.15.0", features = ["loader"], optional = true }` in `crates/omnilet-jsengine/Cargo.toml`; `Cargo.lock` resolves `rquickjs`, `rquickjs-core`, `rquickjs-macro`, and `rquickjs-sys` at `0.15.0`; `gate-cargo-deny` advisories green; known-risk register moves RUSTSEC-2026-0709 from release blockers to resolved.

- [x] **Step 1: Observe the failing security gate**

Run: `pixi run gate-cargo-deny`
Expected: FAIL with `error[vulnerability]` for `RUSTSEC-2026-0709` on `rquickjs-sys 0.11.0` (fixed in `rquickjs-sys >= 0.15.0`). Save the advisory lines in the task log; do not edit `deny.toml`.

- [x] **Step 2: Upgrade the dependency and lockfile**

Change the `rquickjs` line in `crates/omnilet-jsengine/Cargo.toml` to `rquickjs = { version = "=0.15.0", features = ["loader"], optional = true }`, then run:

```bash
pixi run cargo update -p rquickjs --precise 0.15.0
```

Expected: `Cargo.lock` contains `rquickjs 0.15.0` and `rquickjs-sys 0.15.0`; no other unrelated dependency upgrades.

- [x] **Step 3: Adapt only the rquickjs glue from upstream source**

Read the fetched `rquickjs-0.15.0` source in the local Cargo registry before editing (never write the API from memory). Adapt `crates/omnilet-jsengine/src/rquickjs_backend.rs` for any 0.15.0 API changes while preserving: `NullableString` conversion, `storageGet` / `storageSet` bridge behavior, `eval` error reporting, and the `ScriptEngine` / `ScriptEngineFactory` surface. If `rquickjs/bindgen` or Android bindgen flags change, update `scripts/build_android_jni.sh` only for that compatibility and record it in the task log.

- [x] **Step 4: Verify behavior and gates**

Run:
```bash
pixi run cargo test -p omnilet-jsengine -p omnilet-worker -p omnilet-container
pixi run engine-consistency
pixi run gate-cargo-deny
pixi run ci-all
```
Expected: tests pass; engine consistency reports all three engines matching both fixtures (`rquickjs`, `v8`, `jsc`); `gate-cargo-deny` exits 0 with `advisories ok`; `ci-all` 23/23 green. Then always rebuild the lite JNI artifact (`bash scripts/build_android_jni.sh --flavor lite`) and run `pixi run test-e2e-mobile --platform android` (the `mobile-android` lite AVD scenario), recording the result: the rquickjs-sys upgrade changes vendored QuickJS C sources, so host tests alone do not preserve the Android lite/B2/F2 evidence. If the Android NDK/AVD resource is unavailable, record a blocked result and do not claim Android verification; update `known-risk-register.md`/`status.md` accordingly.

- [x] **Step 5: Update the register and commit**

Move the RUSTSEC-2026-0709 bullet in `docs/governance/known-risk-register.md` from Release blockers to Resolved during closeout with the fixed version and verification commands; update `.agents/memorys/status.md` item 8 to state the gate is green. Commit:
```bash
git add crates/omnilet-jsengine/Cargo.toml Cargo.lock crates/omnilet-jsengine/src/rquickjs_backend.rs docs/governance/known-risk-register.md .agents/memorys/status.md
git commit -m "fix(jsengine): upgrade rquickjs to 0.15.0 for RUSTSEC-2026-0709" -m "- Memory: status.md known-risk"
```
Expected: commit-msg hook passes; `git status --short` is clean.

---

### Task 2: Remove the WeChat compiler target per D51 (P1 cleanup)

**Files:**
- Modify: `compiler/src/compileProject.ts`, `compiler/src/cli.ts`, `compiler/src/ingest.ts`, `compiler/src/vendor.ts`
- Modify: `compiler/package.json`, `pnpm-lock.yaml`, `pixi.toml` (update `test-int`)
- Modify: `compiler/src/structure.test.ts`, `compiler/src/same-source.test.ts`, `compiler/src/codegen.test.ts`, `compiler/src/ingest.test.ts`, `compiler/src/rewrite.test.ts`, `compiler/src/rewrite.negative.test.ts`, `compiler/src/primitives.test.ts`, `compiler/src/tables.test.ts`
- Delete: `compiler/rules/wechat.ts`, `compiler/src/codegen/wxml.ts`, `compiler/src/codegen/wxss.ts`, `compiler/src/codegen/appjson.ts`, `compiler/runtime/wechat/` (all 3 files), `compiler/src/behavior.test.ts`, `compiler/src/device-detach.test.ts`, and every non-`g-web-*` directory under `compiler/tests/golden/`
- Create: `compiler/src/d51-cleanup.test.ts`, `compiler/src/device-detach-web.test.ts` (bare-context Web-runtime detach regression replacing the deleted WeChat-only leg)
- Modify docs: `compiler/README.md`, `docs/contracts/test-matrix.md`, `docs/contracts/devtools-spec.md`, `docs/contracts/dsl-spec.md`, `docs/acceptance/mvp-checklist.md`, `docs/acceptance/mvp-evidence.json` (A4 note only if wording changes), `docs/modules/README.md`, `docs/governance/known-risk-register.md`, `.agents/memorys/status.md`, `docs/plans/README.md` (closeout row only when delivered)

**Interfaces:**
- Consumes: web rule table `compiler/rules/web.ts`, web runtime `compiler/runtime/web/*`, existing `compileProject`, `parseArgs`, `ingest`, `buildVendor`.
- Produces:
  - `export type CompileTarget = 'web'` and `CompileOptions.target?: 'web'` (default `'web'`); `CompileOptions.appId: string` is required for every compile; invalid/missing appId emits existing diag code 110 and writes no files.
  - CLI `omnilet build --dir <root> --out <dir> --app-id <id> [--mode dev|prod] [--package-version x.y.z] [--target web]`; `--target wechat` returns exit 1 with `--target takes web (got 'wechat')`; missing `--app-id` returns exit 1 with `missing --app-id <id>`.
  - `ingest` default platform is `'web'`; `buildVendor(mode)` emits only the Web runtime shim.
  - No `miniprogram-compiler` or `miniprogram-simulate` dependency; no WeChat runtime/codegen/rule/golden files in the tree.
  - `pixi.toml` `test-int` becomes `pnpm --dir compiler exec vitest run tests/gates.test.ts src/structure.test.ts src/same-source.test.ts src/device-detach-web.test.ts` (no reference to deleted `src/behavior.test.ts`).

- [x] **Step 1: Write the failing D51 cleanup tests**

Create `compiler/src/d51-cleanup.test.ts` with these cases:
```ts
// parseArgs: default target is web; --target wechat is rejected; --app-id is required
expect(parseArgs(['--dir', f, '--out', o, '--app-id', 'dev.omnilet.counter'])).toMatchObject({ target: 'web' })
expect(parseArgs(['--dir', f, '--out', o])).toBe('missing --app-id <id>')
expect(parseArgs(['--dir', f, '--out', o, '--app-id', 'dev.omnilet.counter', '--target', 'wechat']))
  .toBe("--target takes web (got 'wechat')")
// compileProject: no target needed; emits web artifacts; missing appId fails closed with code 110 and no emitted files
const ok = await compileProject({ root: counter, outDir: tmp, appId: 'dev.omnilet.counter' })
expect(ok.ok).toBe(true)
expect(ok.artifacts).toEqual(expect.arrayContaining(['index.html', 'manifest.json', 'manifest.sig', 'omnilet.manifest.json']))
const bad = await compileProject({ root: counter, outDir: tmp2, appId: '' })
expect(bad.ok).toBe(false)
expect(bad.diagnostics.some((d) => d.code === 110)).toBe(true)
expect(existsSync(tmp2)).toBe(false)
```
Match the existing `parseArgs`/`compileProject` import style used by `compiler/src/structure.test.ts`.

Run: `pixi run pnpm --dir compiler exec vitest run src/d51-cleanup.test.ts`
Expected: FAIL (current default is `wechat`, `--target wechat` is accepted, appId is optional for default).

- [x] **Step 2: Implement the Web-only compile contract**

In `compileProject.ts`: narrow `CompileTarget` to `'web'`; remove the WeChat imports/branches; always validate `appId` and `packageVersion`; always emit the Web package artifacts (`index.html`, `main.js` when `app.ts` exists, `omnilet.manifest.json`, `manifest.json`, `manifest.sig`, `omnilet.d.ts`, `omnilet-runtime.js`). In `cli.ts`: default target `web`, reject `--target wechat`, require `--app-id`, update usage line. In `ingest.ts`: `DEFAULT_PLATFORM = 'web'`. In `vendor.ts`: remove the target branch and WeChat vendor resolution.

- [x] **Step 3: Delete WeChat-only code, tests, goldens, and dependencies**

Delete the files listed under Delete; migrate any retained Web assertions from `structure.test.ts`/`codegen.test.ts`/`ingest.test.ts`/`rewrite*.test.ts`/`primitives.test.ts`/`tables.test.ts` to `g-web-*` or inline expected Web values; keep `compiler/tests/golden-output/counter-web-dev/` intact (R3 baseline). Port the bare-context detach regression from `device-detach.test.ts` to the retained Web runtime bundle in `device-detach-web.test.ts` (same bare `node:vm` no-`window`/`document`/`process` discipline, using the Web vendor bundle from the compiled package), so removing WeChat coverage does not drop this guard. Remove `miniprogram-compiler` and `miniprogram-simulate` from `compiler/package.json`, then run `pixi run pnpm install --lockfile-only` and confirm `pnpm-lock.yaml` changes only for those removals. Do not remove Web behavior/browser coverage (`compiler/tests/browser/web-behavior.test.ts`, `dom-adapter.test.ts`, `web-expr.test.ts`, `storage.test.ts`).

- [x] **Step 4: Verify the retained chain**

Run:
```bash
pixi run pnpm --dir compiler exec vitest run src/d51-cleanup.test.ts src/device-detach-web.test.ts
pixi run test-unit
pixi run test-int
pixi run test-ui-web
pixi run test-e2e-container
pixi run check-goldens
pixi run agent-sync
pixi run ci-all
```
Expected: D51 cleanup tests and Web detach regression pass; compiler/Web/container suites pass; `test-int` resolves its updated file list; `check-goldens` passes; `agent-sync` syncs any generated projection touched by the `pixi.toml` change; `ci-all` 23/23 green (possible only after Task 1). Record the new compiler test count in the task log; update any test-count references in `status.md`.

- [x] **Step 5: Sync docs and commit**

Update `compiler/README.md` (remove the WeChat runbook/history; document Web-only CLI), `test-matrix.md`/`devtools-spec.md`/`dsl-spec.md` (remove "cleanup pending" wording; keep retained syntax aliases documented), `mvp-checklist.md` A4 note (`D51 cleanup landed`), `known-risk-register.md` (remove the "WeChat code remains until cleanup" phrase), `modules/README.md` and `.agents/memorys/status.md`. Review `git status --short`, stage the intended files with `git add`, and commit:
```bash
git add compiler pnpm-lock.yaml pixi.toml docs .agents/memorys/status.md CONSTRAINTS.md AGENTS.md
git commit -m "refactor(compiler): remove WeChat target per D51" -m "- Memory: status.md D51 cleanup"
```
Expected: `git status --short` clean; do not stage untracked scratch files or `compiler/tests/out` unless it was already tracked.

---

### Task 3: Add the A1 renderer-level benchmark harness and fixture

**Files:**
- Create: `compiler/tests/fixtures/perf-render/app.json`, `app.ts`, `pages/index/index.html`, `pages/index/index.ts`, `pages/index/index.css`, `pages/index/index.json`
- Create: `compiler/tests/browser/renderer-baseline.mjs` (Playwright Chromium baseline leg helper)
- Create: `scripts/renderer_benchmark.py`
- Create: `scripts/test_renderer_benchmark.py`
- Modify: `pixi.toml` (add `measure-renderer = "python3 scripts/renderer_benchmark.py"`)
- Modify: `docs/modules/performance.md` (document the renderer protocol; keep G1/G2 sections intact)
- Modify: `.agents/memorys/status.md` (record A1 harness state)

**Interfaces:**
- Fixture `compiler/tests/fixtures/perf-render`: deterministic **large-data bar chart**: 1500+ bar elements rendered from core `view`/`text`/`:style` vocabulary with labels and a CSS transform animation; no network or external assets; `appId` `dev.omnilet.perf-render`, version `0.1.0`. This satisfies Gate A1's "large-data chart or 3D scenario" using existing core components.
- CLI: `pixi run measure-renderer -- --out <json-path> [--runs 5] [--warmup 2] [--fixture <dir>] [--container-bin <path>] [--chromium-bin <path>]`; default fixture is `compiler/tests/fixtures/perf-render`; default runs=5, warmup=2.
- Display contract: both legs run in **windowed mode under the same Xvfb/display** (reuse `linux_host.resolve_display`; record display mode and value). If only headless fallback is available (`allow_headless_fallback` path), return `{status: "blocked", reason: "HEADLESS_FALLBACK_NOT_ALLOWED"}` exit 3 and never record headless rAF numbers as benchmark evidence. Baseline helper `compiler/tests/browser/renderer-baseline.mjs` launches Playwright Chromium windowed on that display and serves the same compiled package over an ephemeral `127.0.0.1` HTTP server; run via `pixi run pnpm --dir compiler exec node tests/browser/renderer-baseline.mjs --url <url> --out <json>` and consume its raw arrays.
- Output JSON schema version 1:
  `{schemaVersion: 1, status: "pass"|"blocked", profile: "renderer", runs, warmup, environment: {os, arch, cpuModel, cpuCount, memoryBytes, rustVersion, nodeVersion, chromiumVersion, displayMode, display, commit}, fixture: {source, sha256, target: "web", mode: "prod"}, ownRuntime: {rendererMode: "standard-cef", startupMs: [..], firstPaintMs: [..], frameMs: {p50, p95, max}, memoryPeakMb: [..], sizeDeltaBytes, samples: [...]}, baseline: {name: "playwright-chromium", version, startupMs: [..], firstPaintMs: [..], frameMs: {p50, p95, max}, memoryPeakMb: [..], samples: [...]}, gaps: [..], reason?, detail?}`.
  Metrics are raw sample arrays; `startupMs`/`firstPaintMs`/`frameMs` use median for startup/first-paint and p50/p95/max over 120 `requestAnimationFrame` intervals collected while the window is visible; `memoryPeakMb` is the max summed RSS over the process tree sampled every 100ms from process spawn through 2s after ready (record metric definition; not the GNU time wait4 peak-RSS protocol); `sizeDeltaBytes` (recorded as `size_delta_b`) is stripped release own-runtime host binary bytes minus a stripped minimal stub built with the same toolchain (record both paths/hashes).
- `validate_payload(payload)` rejects missing environment/display fields, non-numeric metrics, empty raw sample arrays, missing baseline name/version, missing `size_delta_b`, missing gaps, and any payload that reports headless mode as pass; resource absence returns `{status: "blocked", reason: "RESOURCE_UNAVAILABLE"}` with exit code 3 and never `status: "pass"`. Record `gaps` including `HMI self-draw renderer not built; own runtime measured on standard CEF WebView path`.

- [x] **Step 1: Write the failing harness tests**

Create `scripts/test_renderer_benchmark.py` with unittest cases:
- `test_validate_payload_accepts_complete_payload` — a complete windowed payload with `size_delta_b` passes.
- `test_validate_payload_rejects_logic_only_or_missing_fields` — missing `environment`/`displayMode`, empty `ownRuntime.startupMs`, non-numeric metric, missing `baseline.version`, missing `size_delta_b`, missing `gaps`, and headless-as-pass each raise `ValidationError`.
- `test_summarize_samples` — known arrays produce median 2, p95/max expected values; empty input fails.
- `test_missing_resources_return_blocked_nonzero` — call `main(["--out", tmp, "--container-bin", "/nonexistent", "--chromium-bin", "/nonexistent"])`; expect rc=3 and JSON `status: "blocked"`, `reason: "RESOURCE_UNAVAILABLE"`, no `pass` text.
- `test_headless_fallback_is_blocked` — a display resolver returning only headless fallback produces `status: "blocked"`, `reason: "HEADLESS_FALLBACK_NOT_ALLOWED"`, exit 3, no `pass` text.

Run: `pixi run python3 -m unittest scripts.test_renderer_benchmark -v`
Expected: FAIL (module/script not found).

- [x] **Step 2: Create the deterministic fixture**

Create `compiler/tests/fixtures/perf-render/` matching the DSL file layout (`app.json`, `app.ts`, `pages/index/index.{html,ts,css,json}`), using only existing core components/directives (`view`, `text`, `v-for`, `:key`, `:style`, class/CSS subset). The TS state puts 1500 deterministic chart bar objects (`{id, label, heightPct}`) in reactive state; the HTML renders a large-data bar chart with labels (bars are `view` elements styled via `:style` height), and CSS defines the transform animation used by the CDP rAF probe. Verify the fixture compiles with the Web-only command:
```bash
pixi run pnpm --dir compiler exec tsx src/cli.ts --dir tests/fixtures/perf-render --out /tmp/omnilet-perf-render --app-id dev.omnilet.perf-render --package-version 0.1.0 --mode prod
```
Expected: exit 0 and package files written.

- [x] **Step 3: Implement the harness and tests**

Implement `scripts/renderer_benchmark.py` with pure functions `validate_payload`, `summarize_samples`, `blocked_payload`, and `main`; implement `compiler/tests/browser/renderer-baseline.mjs`; add `measure-renderer` to `pixi.toml`; document the protocol and gaps in `docs/modules/performance.md` (do not change `scripts/perf_baselines.json` or G1/G2 thresholds). The own-runtime and baseline legs must both use the same compiled `index.html` package, the same windowed/Xvfb display, and the same injected measurement script:
```js
// injected via CDP Runtime.evaluate: collect 120 rAF intervals
() => new Promise((resolve) => {
  const gaps = []; let last = performance.now(); let n = 0;
  function frame(now) { gaps.push(now - last); last = now; if (++n < 120) requestAnimationFrame(frame); else resolve(gaps); }
  requestAnimationFrame(frame);
})
```
First-paint is the rAF timestamp after the 1500+ chart-bar DOM marker is present and painted in the visible window; memory is max summed RSS sampled every 100ms from spawn through 2s after ready; if the display resolver can only provide headless fallback, stop with `HEADLESS_FALLBACK_NOT_ALLOWED` rather than collecting rAF data.

- [x] **Step 4: Verify harness tests and gates**

Run:
```bash
pixi run python3 -m unittest scripts.test_renderer_benchmark -v
pixi run agent-sync
pixi run gate-prose
pixi run language-gate
pixi run gate-generated
```
Expected: all tests pass; `pixi.toml` task addition is synced; docs links/paths resolve. Review `git status --short` and explicitly stage the new files plus every generated projection that `agent-sync` actually modified (do not swallow errors with `|| true`):
```bash
git add compiler/tests/fixtures/perf-render compiler/tests/browser/renderer-baseline.mjs scripts/renderer_benchmark.py scripts/test_renderer_benchmark.py pixi.toml docs/modules/performance.md .agents/memorys/status.md
# stage only the generated files listed by git status --short (for example CONSTRAINTS.md or AGENTS.md)
git commit -m "feat(perf): add A1 renderer benchmark harness and fixture" -m "- Memory: status.md A1 harness"
```
Expected: `git status --short` clean.

---

### Task 4: Run the A1 benchmark, record evidence, and close A1 honestly

**Files:**
- Create: `docs/plans/mvp-roadmap/evidence/phase5/perf/a1-renderer-baseline.json`
- Create: `docs/plans/mvp-roadmap/evidence/phase5/perf/a1-renderer-baseline.md`
- Modify: `docs/acceptance/mvp-evidence.json` (A1 only)
- Modify: `docs/acceptance/mvp-checklist.md` (A1 line only)
- Modify: `docs/contracts/manual-acceptance.md` (Gate A1 status/record plus intro/current-status prose distinguishing automated A1 from human A2/T4; keep A1/A2/T4 gate fields)
- Modify: `scripts/test_known_risks.py` (allow `pass` in manual gate status and update A1 open-entry assertion)
- Modify: `docs/governance/known-risk-register.md`, `.agents/memorys/status.md`, `docs/plans/README.md` (row state/link)
- Move at closeout: `docs/plans/post-d51-stabilization/PLAN.md` -> `docs/plans/_archive/post-d51-stabilization/PLAN.md` via `git mv` after all four tasks are delivered

**Interfaces:**
- Consumes: `pixi run measure-renderer`, `docs/contracts/manual-acceptance.md` A1 record format, checklist id `A1`, `accept_mvp.evaluate`.
- Produces: A1 status `pass` **only under Adjudication 1 ruling A (record-only pass)** with evidence paths `[a1-renderer-baseline.json, a1-renderer-baseline.md]`; pass note explicitly says evidence record complete, performance-superiority not claimed; `accept-mvp` still exits 3 blocked with open entries `B1/B2/B4`; `test_known_risks.py` assertions match the new truth.

- [x] **Step 1: Update the acceptance test expectation first**

In `scripts/test_known_risks.py` update `validate_manual_acceptance` to allow status `("unverified", "blocked", "pass")` (still requiring execute/evidence/record_format), and update `CloseoutTest.test_blocked_and_unverified_entries_never_count_as_pass` so open ids must include `B1/B2/B4`, `A1` must have status `pass` with evidence, and overall status remains `blocked`. Run:
```bash
pixi run python3 -m unittest scripts.test_known_risks -v
```
Expected: FAIL while A1 is still `unverified` (ACL evidence/status mismatch).

- [x] **Step 2: Run the benchmark on the fixed Linux host**

Run:
```bash
pixi run test-e2e-container
pixi run measure-renderer -- --out docs/plans/mvp-roadmap/evidence/phase5/perf/a1-renderer-baseline.json
```
Expected: exit 0, JSON `status: "pass"` under the record-only criterion, full environment metadata incl. display mode/value, non-empty raw samples for both own runtime and Playwright Chromium baseline in windowed/Xvfb mode, `size_delta_b`, and explicit `gaps` naming the missing HMI self-draw path. Record the command, host, `chromiumVersion`, display mode, fixture sha256, raw medians/p95/max memory/frame numbers and `size_delta_b` in the Markdown record `a1-renderer-baseline.md` using the Gate A1 record format; mark `Result: pass` only as record-only evidence complete. If a resource is missing or headless fallback is the only display, stop at `status: "blocked"` and do not update A1; record the blocker instead.

- [x] **Step 3: Update acceptance docs and tests from fresh evidence**

Set `docs/acceptance/mvp-evidence.json` A1 to `status: "pass"` with the two evidence paths and a note stating: record-only pass per Adjudication 1 ruling A (evidence complete, not performance superiority), measured numbers, baseline, run count, `size_delta_b`, and gaps; change `docs/acceptance/mvp-checklist.md` A1 checkbox from `- [ ] A1` to `- [x] A1` and append the evidence summary (keep the leading id token); update `docs/contracts/manual-acceptance.md` Gate A1 status to `pass` and record path, and update the runbook intro/current-status prose to say A1 is an automated record-only benchmark gate while A2/T4 remain human gates; update `known-risk-register.md` (A1 no longer unverified; keep the B1/B2/B4 iOS blocker; keep HMI standard-path gap and note no performance-superiority claim); update `status.md`. At closeout mark the plan header delivered, `git mv docs/plans/post-d51-stabilization docs/plans/_archive/post-d51-stabilization`, and update the `docs/plans/README.md` row link/state.

- [x] **Step 4: Verify truthfulness and gates**

Run:
```bash
pixi run python3 -m unittest scripts.test_known_risks scripts.test_accept_mvp -v
pixi run accept-mvp
pixi run ci-all
```
Expected: tests pass; `accept-mvp` exits 3 with 3 open entries (`B1/B2/B4` blocked, A1 pass) and never prints pass; `ci-all` 23/23 green. Commit:
```bash
git add docs/plans/mvp-roadmap/evidence/phase5/perf/a1-renderer-baseline.json docs/plans/mvp-roadmap/evidence/phase5/perf/a1-renderer-baseline.md docs/acceptance/mvp-evidence.json docs/acceptance/mvp-checklist.md docs/contracts/manual-acceptance.md scripts/test_known_risks.py docs/governance/known-risk-register.md .agents/memorys/status.md docs/plans/README.md
git add -A docs/plans/post-d51-stabilization docs/plans/_archive/post-d51-stabilization
git commit -m "test(acceptance): record A1 renderer-level benchmark evidence" -m "- Memory: status.md A1 evidence"
```

---

## Adjudication record (2026-12-23, user-adjudicated one by one)

Expert-panel review identified conflict C1: whether A1 can pass on a complete benchmark record with no numeric threshold. One card was presented at a time with the three web-searched decision lenses; the user ruled **A**.

| # | Decision | Ruling | Key note |
|---|---|---|---|
| 1 | A1 pass criterion (panel conflict C1) | **A** | Record-only pass: A1 passes when a reproducible renderer-level benchmark record exists with complete environment metadata, non-empty raw samples for own runtime and at least one WebView/CEF baseline, baseline comparison, and explicit gaps; pass means evidence is complete, not performance superiority; any performance-superiority claim or numeric threshold needs a separate later ruling; revisit before an external performance claim or C-wedge customer commitment. |

Open items: none for the adjudication walk. Panel findings F1-F9 are addressed in rev 2 (mapping below).

## Panel review fix mapping (rev 2)

| Finding | Severity | Rev 2 change |
|---|---|---|
| F1 A1 benchmark protocol/fixture invalid | CRITICAL | Task 3 fixture becomes a large-data bar chart; windowed/Xvfb-only display with headless fallback blocked; baseline helper `compiler/tests/browser/renderer-baseline.mjs` added; memory spans spawn through 2s after ready; `size_delta_b` added to schema/tests |
| F2 A1 pass criterion undefined | CRITICAL | Adjudication 1 ruling A recorded; Global Constraints and Task 4 encode record-only pass and forbid performance-superiority wording |
| F3 Task 2 breaks `test-int` | HIGH | `pixi.toml` added to Task 2 files; `test-int` updated to drop deleted `behavior.test.ts`; staging and agent-sync updated |
| F4 Task 1 misses Android lite revalidation | HIGH | Task 1 always rebuilds lite JNI and runs the Android lite E2E (or records blocked honestly); host-only tests no longer suffice |
| F5 Task 1 does not verify `ci-all` | MEDIUM | Task 1 Step 4 runs `pixi run ci-all` expecting 23/23 green |
| F6 bare-context detach regression lost | MEDIUM | Task 2 ports it to `compiler/src/device-detach-web.test.ts` on the Web runtime bundle |
| F7 manual-acceptance prose stale | MEDIUM | Task 4 updates the runbook intro/current-status prose alongside Gate A1 |
| F8 `git add ... || true` swallows errors | LOW | Task 3 stages only files reported by `git status --short` |
| F9 self-review stale | LOW | This rev 2 self-review and mapping refreshed |

---

## Gated follow-ups (not executed by this plan)

- **Track H opening decision (B foundation)**: D51 makes the self-draw HMI renderer the B foundation and C prerequisite, but D36 card 1 keeps it post-MVP; opening D1/D2/D3 requires a new user ruling/execution gate. Do not start Track H under this plan.
- **iOS/macOS resource (B1/B2/B4)**: requires a real Mac or cloud Mac runner per D41/D44; no Linux-VM macOS path. Keep blocked until the resource exists.
- **C industrial HMI/configuration wedge**: requires 1-2 design partners and a separate scope ruling for the designer/protocol/alarm slice; do not build the full SCADA suite under this plan.
- **Diagrams into repo docs**: the 2026-12-23 chat diagrams are not tracked; add them as English Mermaid/ASCII under `docs/architecture.md` only if the user requests, with a separate doc commit.

## Dependency graph

```text
Task 1 (rquickjs security gate) -> Task 2 (D51 compiler cleanup) -> Task 3 (A1 harness+fixture) -> Task 4 (A1 evidence + acceptance)
ci-all green requires Task 1 first; accept-mvp remains blocked until external B1/B2/B4 are unblocked outside this plan.
Track H / iOS / C wedge are gated follow-ups, not dependencies of Tasks 1-4.
```

## Out of scope

- New product positioning or D-decisions beyond D51; this plan executes the already-ruled D51 cleanup and the A1 acceptance.
- HMI self-draw renderer implementation, visual designer, industrial protocol drivers/alarm engine, C vertical suite.
- Real macOS/iOS/Windows resource acquisition or simulated substitutes.
- Threshold changes to G1/G2 (`scripts/perf_baselines.json`) or weakening `deny.toml`.

## Self-review (writing-plans)

| Check | Result | Confirmation |
|---|---|---|
| Every requirement maps to a task or non-goal | Pass | P0 security gate -> Task 1; D51 cleanup -> Task 2; A1 harness/fixture -> Task 3; A1 evidence/acceptance -> Task 4; Track H/iOS/C -> gated follow-ups and Out of scope. |
| Every task has a failing check first | Pass | Task 1 gate-cargo-deny advisory; Task 2 `d51-cleanup.test.ts` + `device-detach-web.test.ts`; Task 3 new unittest module; Task 4 updated test_known_risks expectation before evidence. |
| Every Produces name appears in a later Consumes | Pass | Task 1 produces 0.15.0 lock/known-risk resolution + Android lite revalidation; Task 2 consumes web-only compiler for Task 3 fixture + updated test-int; Task 3 produces `measure-renderer` + baseline helper + JSON schema for Task 4; Task 4 consumes acceptance contract and Adjudication 1 ruling A. |
| Every verification command is a real pixi task/documented invocation | Pass | `gate-cargo-deny`, `test-unit`, `test-int`, `test-ui-web`, `test-e2e-container`, `test-e2e-mobile`, `check-goldens`, `engine-consistency`, `accept-mvp`, `ci-all`, `agent-sync`, `gate-prose`, `language-gate`, `gate-generated`, `measure-renderer` (added in Task 3); cargo/pnpm/node invocations follow existing docs usage. |
| No step decides nothing; no code body written instead of decisions | Pass | Each step names exact files, behavior, assertions, expected outcomes; only the rAF measurement snippet is pinned because it defines the metric; the A1 pass decision is recorded as Adjudication 1 ruling A. |
| Global Constraints carry exact values | Pass | D11/D33/C2/C4, lockfile discipline, 800-line cap, no unwrap outside tests, clippy `-D warnings`, PIT-17, D44/D51, read-only baselines, Adjudication 1 record-only pass definition. |
| Review Focus lines each have an owning pinned test | Pass | 1 -> Task 1 tests/gate/Android lite; 2 -> Task 2 tests/chain/test-int/device-detach-web; 3 -> full `ci-all`/acceptance tests; 4 -> Task 3 unittest validator/resource/headless tests; 5 -> Task 4 test_known_risks/accept-mvp. |
| Panel findings F1-F9 and Adjudication 1 applied | Pass | See Adjudication record and Panel review fix mapping tables above; no open adjudication items. |
