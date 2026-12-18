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
```

The harness reads `scripts/perf_baselines.json` read-only and never rewrites
thresholds. Missing environment metadata or platform resources returns a
blocked JSON envelope and non-zero exit, never a fabricated pass.

## G2 standard and reference-only rows

`--profile standard` returns `status: "blocked"` with
`PLATFORM_RESOURCE_UNAVAILABLE` on this host until a standard environment is
provisioned; lite numbers are never copied into the standard column. Emulator
or T3-sim reference measurements use `--reference-sim`, which sets
`referenceOnly: true` and cannot produce a pass. G2 numbers require a later
document/decision backfill into `docs/tech-whitepaper.md` §9.

## Evidence

- `docs/plans/mvp-roadmap/evidence/phase5/perf/g1-lite.json`
- `docs/plans/mvp-roadmap/evidence/phase5/perf/task-5.1.log`
