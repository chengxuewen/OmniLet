// Task 11 (compile-slice1): the esbuild vendor leg — runtime/wechat/vendor-entry.ts
// -> the `omnilet-runtime.js` package-root artifact (RUNTIME_VENDOR slot that
// codegen/js.ts require-paths point at). esbuild is the compiler-side bundler
// assigned by spec §7 (D5: bundled with esbuild); per-mode bundle is cached in-process.
// mode semantics (slice 1): dev = readable bundle; prod = same code, esbuild
// minify (the leg promised by the T10 prod-throw comment). All other emitted
// bytes are mode-independent (js.ts `ponytail:` note stays true).
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { build } from 'esbuild'
import type { CompileMode, CompileTarget } from './compileProject'

export const RUNTIME_VERSION = '0.1.0-slice2'
const VUE_REACTIVITY = '3.5.44' // must equal the pin in package.json (vendor header)
// string-path arithmetic on import.meta.url (NOT `new URL()`): under vitest's
// jsdom env the global URL is jsdom's realm and node's fileURLToPath rejects
// cross-realm URL objects ("URL must be of scheme file") — measured in T11.
const ENTRY = (target: CompileTarget): string =>
  resolve(dirname(fileURLToPath(import.meta.url)), '..', 'runtime', target === 'web' ? 'web' : 'wechat', 'vendor-entry.ts')

const cache = new Map<string, string>()

// Web-target classic-script shims (F4, measured 2026-10-28): the shell loads the
// bundle via <script src> — a cjs bundle leaks its bundled top-level functions
// (function reactive etc.) as window globals, and the emitted pages' `const {
// reactive } = require(...)` then dies at PARSE time ("Identifier 'reactive' has
// already been declared"). Fix: iife + globalName scopes the whole bundle; the
// footer hands the api to (a) vm/test consumers via module.exports (guarded) and
// (b) the browser via the require shim every emitted require-head binds.
const WEB_FOOTER =
  ';(function () {\n' +
  '  if (typeof OmniletRuntime === "undefined") return;\n' +
  '  if (typeof module !== "undefined" && module.exports) Object.assign(module.exports, OmniletRuntime);\n' +
  '  if (typeof window === "object" && typeof window.require === "undefined") {\n' +
  '    window.require = function () { return OmniletRuntime; };\n' +
  '  }\n' +
  '})();\n'

export async function buildVendor(mode: CompileMode, target: CompileTarget = 'wechat'): Promise<string> {
  const key = `${target}:${mode}`
  const hit = cache.get(key)
  if (hit) return hit
  const web = target === 'web'
  const versionBanner = `/*! omnilet-runtime ${RUNTIME_VERSION} mode=${mode} target=${target} vendor=@vue/reactivity@${VUE_REACTIVITY} */`
  const res = await build({
    entryPoints: [ENTRY(target)],
    bundle: true,
    // wechat: cjs (simulate/jsthird execute CJS, T10 contract §2; ESM would need
    // build-npm — spec §2 forbids). web: iife — see WEB_BANNER/WEB_FOOTER above.
    format: web ? 'iife' : 'cjs',
    ...(web ? { globalName: 'OmniletRuntime' } : {}),
    platform: 'neutral',
    target: 'es2017', // WeChat base-library floor + node/jsdom both parse this
    minify: mode === 'prod',
    // vue dev-code carries `process.env.NODE_ENV` guards; WeChat devices have
    // no `process` global (found via the no-DOM vm probe — jsdom masked it
    // because node's process leaks through). define bakes the mode value in.
    define: { 'process.env.NODE_ENV': JSON.stringify(mode === 'prod' ? 'production' : 'development') },
    write: false,
    legalComments: 'none',
    banner: { js: web ? `"use strict";\n${versionBanner}` : versionBanner },
    ...(web ? { footer: { js: WEB_FOOTER } } : {}),
  })
  const code = res.outputFiles[0]!.text
  cache.set(key, code)
  return code
}
