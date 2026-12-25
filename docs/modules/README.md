# Modules — implemented module docs

This is the docs-side index for the modules that exist today. It creates no placeholder pages:
a module earns a page only when there is real behavior to document.

| Module | Living doc | State |
|---|---|---|
| container (entry, package verification, CEF contracts) | [SDD](../../crates/omnilet-container/SDD.md) | landed (CEF-01..14) |
| compiler (TS compile-side) | [README](../../compiler/README.md) | compile-slice1 landed; D51 cleanup landed 2026-12-23: Web-only target, WeChat rules/codegen/vendor/deps/tests/goldens removed; D5 adds dynamic HMI template subset + `index.hmi.js` (`compiler/src/codegen/hmi-dynamic.ts`) and parity golden; D7 adds single-line input subset/events + Web/HMI parity golden; 267 tests green |
| console (TS management backend/auth/audit/ops) | [console.md](console.md) | Phase 3 delivered (D38) |
| contract crates (render/webview/patch/channel/protocol/jsengine) | [crates/](../../crates/) | frozen skeleton surfaces; no module docs yet |
| hmi renderer (DisplayList v1/v2/v3, taffy layout, skia-safe CPU headless proof, pointer hit test) | [hmi-renderer.md](hmi-renderer.md) | Track H D1 delivered 2026-12-24 (D55): displaylist v1 contract, hmi-render golden PNG; D2 2026-12-25 extends DisplayList v2 ASCII text/5x7 fallback; D3 adds lifecycle slots + public rasterize; D4 adds v3 real-font rendering (hmi-render 47 tests) |
| hmi compiler target (static HMI target, DisplayList v3 writer, semantic parity) | [hmi-compiler-target.md](hmi-compiler-target.md) | Track H D2 delivered 2026-12-25 (D55): compiler 235 tests, displaylist 27 tests, hmi-render 23 tests, static web/hmi parity + cross-language golden decode; D4 emits v3 UTF-8 default-font text and regenerates HMI goldens (compiler 241 tests, displaylist 33); dynamic/style/layout non-goals recorded |
| hmi host (wgpu offscreen/window presenter, X11 window state, input/IME/accessibility models, Renderer lifecycle slots) | [hmi-host.md](hmi-host.md) | Track H D3 delivered 2026-12-25 (D55): `omnilet-hmi-host` 29 tests (21 default + 8 adapter ignored), X11 smoke 360x240; D4 adds font registry wiring and `FONT_SMOKE font=default` (now 22 default + 10 ignored adapter tests), ci-all 23/23, accept-mvp pass; OSR, non-X11 surfaces, OS IME/AT-SPI blocked |
| hmi text (DisplayList v3 styled UTF-8 text, bundled/explicit font registry, cosmic-text shaping, Skia glyph raster) | [hmi-text.md](hmi-text.md) | Track H D4 delivered 2026-12-25 (D55, adjudications A/A/C/A/A): bundled OFL Noto Sans CJK SC default font + explicit font ids with no system scan, cosmic-text =0.19.0 explicit-database shaping, Skia CPU glyph drawing, compiler v3 emission + goldens, X11 smoke `FONT_SMOKE font=default`; CSS fonts, manifest registration, subsetting, OSR/non-X11/OS IME/AT-SPI and native GPU blocked |
| hmi partial (pixel/Frame split, damage state machine, partial CPU raster, session partial pixels, GPU persistent texture partial upload, X11 PARTIAL_SMOKE, record-only baseline) | [hmi-partial.md](hmi-partial.md) | Track H D6 delivered 2026-12-25 (D55; adjudications and re-review 1-6 A/A/A/A/A/A each): PixelFrame + partial raster byte parity, exact one-shot damage hints/fallback, DynamicSession/GpuRenderer integration, `PARTIAL_SMOKE partial=1 empty=0 full=0`, baseline JSON+md; hmi-render 63, hmi-host 50 default + 15 ignored, ci-all 23/23 |
| hmi dynamic (dynamic template subset, HMI page JS, rquickjs runtime facade, patch/channel session, dynamic layout v3 + damage rects, web/HMI parity) | [hmi-dynamic.md](hmi-dynamic.md) | Track H D5 delivered 2026-12-25 (D55; adjudications and re-review 1-6 A/A/A/A/A/A each): interpolation/v-if/v-for/:key/@tap/bindtap, `index.hmi.js` + facade, array-normalized patches + seq/view_seq candidate commits, tap dispatch, DisplayList v3 + damage metadata, jsdom/Rust shared dynamic parity golden, X11 smoke `DYNAMIC_SMOKE taps=1 patches=1`; 250 compiler tests, hmi-render 52, hmi-host 44 default + 11 ignored, ci-all 23/23 |
| hmi input (single-line input subset, normalized events, logical focus/keyboard/IME editor, v3 caret/preedit composition, session input damage, Web/HMI parity) | [hmi-input.md](hmi-input.md) | Track H D7 delivered 2026-12-25 (D55; adjudications and re-review 1-6 A/A/A/A/A/A each): compiler input subset + Web keys, Web DOM adapter safety/focus retention, InputEditor + input session transactions, `d7-input.png` + shared `d7-input-parity.json`, X11 `EDIT_SMOKE`; compiler 267, hmi-render 69, hmi-host 61 default + 15 ignored, ci-all 23/23; OS IME/winit/AT-SPI/clipboard/selection/undo/redo/multiline non-goals |
| testlab (Track T unified env/cache/provider CLI and manual) | [testlab.md](testlab.md) | Unified CLI delivered (D45): registry/help/env/cache/provider + acceptance suite (`testlab-accept`/`gate-testlab`); manual and help contracts green |
| channels + workers (JSON/ring envelopes, setData, Worker L1/L2/L3 boundary) | [channels-workers.md](channels-workers.md) | Task 4.4 landed: dual envelope semantic equality, unified setData, runtime TS helper, L1/L2 workers, ABI frame/event routing |
| mobile (C ABI v1, Android embedding, engine runner, R1/F2 evidence) | [mobile.md](mobile.md) | Task 4.7 landed: engine consistency runner; Android lite E2E and Android standard V8 source build + AVD E2E green; R1/F2/F3 green via host Linux JSC (D49); iOS remains blocked per D44 |
| performance (G1 lite probe, frozen thresholds, blocked-aware G2) | [performance.md](performance.md) | Phase 5 Task 5.1: release lite probe protocol, env metadata, read-only thresholds, G1 lite measured, G2 V8 C-ABI baseline measured per D47; renderer-level benchmark remains A1 (D51, unverified) |

## Manual package signing

For hand-written offline packages such as `examples/demo-app` (D30 F1), run
`node scripts/sign-package.mjs <package-dir>` (or `pixi run sign-package <package-dir>`).
The tool rewrites `manifest.json` with content hashes for every file except `manifest.json`
and `manifest.sig`, then signs those exact bytes into `manifest.sig` (Ed25519).

- The signing key comes from `OMNILET_SIGNING_KEY` (PEM path) or defaults to the repo's
  TEST-ONLY `packages/keys/dev-1.private.pem`; `OMNILET_SIGNING_KEY_ID` overrides `keyId`
  (default `dev-1`).
- With no package directory the script exits 2 and prints its usage line; it has no `--help`
  option, and a missing or invalid directory is reported by the script's own error.
