# OmniLet DevTools / dev-shell spec (skeleton v0.1)

> English-only since 2026-12-15 (D33); the former Chinese original lives in git history.

> **Status**: skeleton (G3; the B0 implementation follows the container-SDK slices).
> **Ruling basis**: D9-1 (B0 into MVP), D9-3 (winit + wry + wgpu window layer), the D5 engine matrix (DevTools = rusty_v8 → CDP debug protocol).

## 1. B0 desktop dev shell

**Definition**: the standard-mode host (CefBackend on Linux per D18; wry on Windows/macOS) doubles as the dev tool — three dev-mode switches:

| switch | behavior | consumer |
|------|------|--------|
| load-unpacked-dir | load an unpacked project directory directly (no-package iteration) | developer daily loop |
| watch hot-reload | source change → recompile → auto reload (second-scale iteration) | developer daily loop |
| cdp-port | expose a Chrome DevTools Protocol port (built into the rusty_v8 flavor) | breakpoints/memory/flame graphs |

## 2. Dev loop (target shape)

```text
omnilet dev [--target web|container]
  ├── web:       artifact dir + watch → local static server + browser (HMR-grade experience)
  └── container: this shell loads it directly (load-unpacked + watch + CDP all on)
  (the former wechat target is retired by D51; the compiler flag cleanup lands with the WeChat-target removal slice)
```

## 3. Automator driver contract (T2/T3 test dependency)

Modeled on WeChat miniprogram-automator (launch → page → element → tap full-chain automation):

- driver channel = CDP (shares the debug port; the test mode adds a command domain)
- minimal operation surface: launch(config) / querySelector(selector) / tap(element) / getPageStack() / evaluate(js)
- consumers: test-matrix T2 container-tier behavior tests + T3 end-to-end

## 4. Non-goals (this shell does not)

- no full IDE (editing stays in the developer's own editor)
- no external mini-program target simulation; external mini-program compilation is retired by D51 (WeChat-target cleanup pending the implementation slice)
- no visual panels (Phase-2 evaluation item, same family as D5 add4)
