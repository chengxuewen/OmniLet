# Why the browser tier never ran (2026-12-14 bisect, replaces the 2026-11-11 guess)

The 2026-11-11 note blamed a read-only `/tmp`. That was wrong. Two independent defects were
stacked, and neither is the spec.

## Defect 1 — Playwright 1.52's ESM loader path deadlocks under a `type: module` package

Every step below was run with a bounded timeout; `rc=124` means it hung until killed.

| Experiment | rc |
|---|---|
| `playwright test` in `compiler/` | 124 (300 s) |
| `playwright test --list` (collection only, no browser) | 124 — so the hang precedes any browser |
| `node node_modules/@playwright/test/cli.js …` (bypassing pixi and pnpm) | 124 — not the package manager |
| minimal **JS** spec in a scratch dir | **0, 1 passed** |
| minimal **TS** spec in a scratch dir | **0, 1 passed** |
| minimal probe spec inside `compiler/` | 124 — the difference is directory-level |
| scratch dir **plus `{"type":"module"}`** | **124** — decisive |
| same, on Node 24.15 instead of the env's 26.10 | 124 — not a Node-26 regression |
| `.cts` config + spec dir with `{"type":"commonjs"}` | **0, 1 passed** |

`compiler/package.json` is `type: module`, so the tier always took the deadlocking path.
The empty `DEBUG=pw:browser` log recorded in 2026-11-11 is exactly what this defect produces.

**Workaround applied**: `playwright.config.cts`, the spec moved to `tests/browser/` with its own
`{"type":"commonjs"}`, and `vitest.config.ts` excludes that directory. `import.meta.url` in the
spec had to become `__dirname`: seeing `import.meta` makes Playwright keep the file ESM, which
then fails with "require is not defined in ES module scope".

## Defect 2 — the installed Chromium was a stub

`~/.cache/ms-playwright/chromium-1169` measured **1.3 MB** (a full build is ~170 MB), and
`chromium_headless_shell-1169` — what `headless: true` actually launches in 1.52 — was absent.
With the loader fixed, the runner collected 6 tests and hung on the first browser launch.

`playwright install chromium` re-downloads the full 167.7 MiB build.

## What this means for the label

The tier's UNVERIFIED label (D24 card 5) washes off only on a real green run. The two defects
above are now named and one is fixed in the repo; the browser download is an environment step,
not a code change. Until a full run is green, nothing in this tier may be cited as proof.
