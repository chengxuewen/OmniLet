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

## Evidence

- `docs/plans/mvp-roadmap/evidence/phase5/perf/g1-lite.json`
- `docs/plans/mvp-roadmap/evidence/phase5/perf/g2-standard.json`
- `docs/plans/mvp-roadmap/evidence/phase5/perf/task-5.1.log`
