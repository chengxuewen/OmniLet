# @omnilet/compiler

Table-driven compiler (D5). D51 cleanup (Task 2, 2026-12-23): the Web/own-runtime
package is the only live target; the former WeChat target (rules, codegen, vendor,
dependencies, tests, goldens) was removed. The authoring DSL keeps the existing
Vue-like vocabulary and inherited aliases/rpx/overrides as syntax compatibility.

## CLI / compileProject

```bash
pixi run pnpm --dir compiler exec tsx src/cli.ts \
  --dir tests/fixtures/counter --out /tmp/omnilet-pkg \
  --app-id dev.omnilet.counter --mode dev
```

- `--app-id <id>` is required (stable signed application identity, D37 card 1;
  missing/invalid emits diagnostic 110 and writes nothing).
- `--target web` is optional (only `web` accepted; `--target wechat` exits 1);
  no target defaults to `web`.
- `--mode dev|prod`: prod minifies the vendor bundle; all other artifact bytes
  are mode-independent.
- `--package-version x.y.z`: optional semver, default `0.1.0`.

`compileProject({root, outDir, appId, mode?, packageVersion?, target?})` is the
programmatic entry: ingest -> IR -> table rewrite -> codegen/packaging with the
fail-closed contract (any diagnostic blocks all file emission).

## Output (Web/own-runtime package)

- `index.html` — shell + per-page template blocks (`data-page` markers)
- `main.js` — app entry when `app.ts` exists (absent -> no file)
- `pages/<...>.js` and `pages/<...>.css` — web DOM runtime pages + CSS
- `manifest.json` — envelope (sha256 of every other package file)
- `manifest.sig` — detached signature over the exact manifest bytes (D30)
- `omnilet.manifest.json` / `omnilet.d.ts` / `omnilet-runtime.js` — sidecars and
  esbuild vendor bundle (iife; dev readable, prod minified)

The R3 baseline golden is `compiler/tests/golden-output/counter-web-dev/`; rule
table goldens live under `compiler/tests/golden/g-web-gNNN/` (31 web goldens;
the former WeChat `gNNN` goldens were removed by D51).

## Tests

- `pixi run test-unit` — workspace cargo + clippy + all pnpm package tests
- `pixi run test-int` — gate/structural/determinism/device-detach-web compiler tests
- `pixi run test-ui-web` — Playwright real-Chromium behavior + container loop
- Compiler suite: unit/golden, structural (manifest schema + `tsc` d.ts),
  browser behavior, and bare-vm Web runtime detach regression.

Record goldens only from measured runs (`RECORD_GOLDEN=1`); never hand-edit
golden bytes. A1 is the renderer-level performance benchmark (D51), tracked in
`docs/contracts/manual-acceptance.md`; the old WeChat DevTools runbook is gone.
