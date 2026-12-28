# Performance measurement harness (Phase 5 Task 5.1)

Living module note for G1 lite and blocked-aware G2 measurement (D42 card P5-1,
D46 card 2). Thresholds are frozen in `scripts/perf_baselines.json`:
cold start `<50ms`, memory `<15MB`, size delta `<5MB`.

## G1 lite protocol (fixed Linux x86_64 host)

- Probe: `crates/omnilet-perf-probe` builds with `--features lite` against
  `omnilet-abi` `lite` only (rquickjs) and `--release`; the lite dependency is
  optional so workspace `test-unit` builds do not unify both `v8` and `lite`
  features into `omnilet-abi`. It loads a fixed signed package through the
  C ABI v1 (`create`, `attach_view`, `open`, `READY`, fixture `setData` frame,
  `destroy`).
- Fixture: `compiler/tests/fixtures/counter` compiled with pinned args
  `--target web --mode dev --app-id dev.omnilet.counter --package-version 0.1.0`,
  then `app.js` adds `omnilet.setData('/perf', 1)` and the package is signed
  with an ephemeral harness-only Ed25519 key via `scripts/sign-package.mjs`.
  The same key is passed to the probe release build through
  `OMNILET_RELEASE_KEY_ID`/`OMNILET_RELEASE_PUBLIC_KEY_FILE`, so the release
  probe never embeds the TEST-ONLY dev-1 key.
- Sampling: 2 warmup runs excluded from metrics, then 10 measured runs. Raw
  sample arrays are retained in the output JSON.
- Metric definitions:
  - `coldStartMs`: median from probe process spawn to the `READY` event.
  - `memoryPeakMb`: maximum probe child peak RSS across measured runs, read
    from GNU `time -f %M` (its `wait4` rusage for the probe child, KiB
    converted to MB). It runs from a tiny time parent because Python's own
    `wait4` inherits the interpreter's pre-exec RSS high-water mark and would
    measure the harness rather than the probe.
  - `firstFrameMs`: median from spawn to the first `OM_EVENT_FRAME`. This is a
    logic-to-host frame (`setData`), not rendered paint; the lite probe has no
    renderer and records that as a gap.
  - `sizeDeltaBytes`: stripped release probe binary bytes minus a stripped
    release minimal empty Rust host binary built with the same toolchain.
- Environment metadata in every output: `os`, `arch`, `cpuModel`, `cpuCount`,
  `memoryBytes`, `rustVersion`, `buildProfile`, `commit`.

## Command

```bash
pixi run measure-perf -- --profile lite --out docs/plans/mvp-roadmap/evidence/phase5/perf/g1-lite.json
pixi run measure-perf -- --profile standard --out docs/plans/mvp-roadmap/evidence/phase5/perf/g2-standard.json
```

The harness reads `scripts/perf_baselines.json` read-only and never rewrites
thresholds. Missing environment metadata or platform resources returns a
blocked JSON envelope and non-zero exit, never a fabricated pass.

## G2 standard and reference-only rows

D47 (2026-12-18) defines the standard baseline protocol: the same minimal
C-ABI probe and fixed signed counter fixture, built with `omnilet-perf-probe
--features standard` (omnilet-abi v8 only, release, stripped), 2 warmup + 10
measured runs, GNU `time %M` child RSS, on the fixed Linux x86_64 host. G2
records measured-and-locked baseline numbers with explicit gaps (no
renderer/CEF, no V8 snapshot/code-cache tuning, JSC/iOS not measured under
D44) and invents no pass/fail thresholds; `validate_output` applies the frozen
G1 thresholds to the lite profile only. Where the standard target or build
resources are unavailable the harness returns `status: "blocked"` with
`PLATFORM_RESOURCE_UNAVAILABLE` and never copies lite numbers. Measured
baseline (2026-12-18): cold start 6.319ms, memory 17.223MB, size delta
50,312,032B (48.0MiB). Emulator or T3-sim reference measurements use
`--reference-sim`, which sets `referenceOnly: true` and cannot produce a pass.
G2 numbers are backfilled into `docs/tech-whitepaper.md` §9 via D47.

## A1 renderer-level benchmark (D51 + Adjudication 1 ruling A)

`pixi run measure-renderer -- --out <json> [--runs 5] [--warmup 2]` measures the
**renderer-level** path separately from the G1/G2 C-ABI probes:

- Fixture: `compiler/tests/fixtures/perf-render` (1500-bar large-data chart from
  core DSL vocabulary, compiled prod Web package, signed with the dev key).
- Display contract: windowed only. The harness reuses the `linux-host` Xvfb
  resolution; if no windowed display is available it returns blocked
  `HEADLESS_FALLBACK_NOT_ALLOWED` (exit 3), never headless rAF numbers.
- Legs: own runtime = Linux CEF container (`--window --dir pkg --debug-port`);
  baseline = pinned Playwright Chromium executable resolved by
  `compiler/tests/browser/renderer-baseline.mjs`, launched windowed under the
  same Xvfb display; both measured over CDP with the same 1500-bar marker and
  120 rAF intervals while a CDP transform mutates the chart.
- Metrics: `startupMs` (spawn to CDP page target), `firstPaintMs` (spawn to first
  rAF after chart marker), `frameMs` p50/p95/max over raw intervals,
  `memoryPeakMb` max summed process-tree RSS sampled every 100ms from spawn
  through 2s after ready, `size_delta_b` = stripped release container binary
  minus stripped minimal Rust stub (same toolchain; record hashes).
- Adjudication 1 (2026-12-23, user ruled A): **record-only pass** — A1 passes
  when this record is complete/reproducible with explicit gaps; it does not
  claim performance superiority. A numeric threshold or superiority claim needs
  a later ruling. Gaps recorded in the JSON include: HMI self-draw renderer not
  built (standard CEF WebView path measured), rAF method not a paint-breakdown
  trace, memory not GNU time wait4 peak RSS, baseline Chromium version may
  differ from CEF Chromium version.
- Evidence: `docs/plans/mvp-roadmap/evidence/phase5/perf/a1-renderer-baseline.{json,md}`.

## Binary envelope benchmark (2026-12-28)

`pixi run measure-envelope -- --iterations 20000 --warmup 1000 --out <json>`
runs the six pinned fixtures from `crates/omnilet-channel/tests/binary_envelope.rs`
through `StructuredChannel` JSON and `BinaryChannel` binary, recording payload
bytes and average ns per encode/decode/ring push-pop. The deterministic test gate
asserts binary bytes are strictly smaller than JSON per fixture and in total;
timing fields are record-only measurements from the fixed Linux host and carry no
latency threshold. Evidence:
`docs/plans/_archive/binary-envelope-perf/evidence/envelope-bench.json`.

## Evidence

- `docs/plans/mvp-roadmap/evidence/phase5/perf/g1-lite.json`
- `docs/plans/mvp-roadmap/evidence/phase5/perf/g2-standard.json`
- `docs/plans/mvp-roadmap/evidence/phase5/perf/task-5.1.log`
