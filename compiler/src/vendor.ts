// Task 11 (compile-slice1) + D51 cleanup: the esbuild vendor leg — runtime/web/vendor-entry.ts
// -> the `omnilet-runtime.js` package-root artifact (RUNTIME_VENDOR slot that
// codegen/js.ts require-paths point at). esbuild is the compiler-side bundler
// assigned by spec §7 (D5: bundled with esbuild); per-mode bundle is cached in-process.
// mode semantics: dev = readable bundle; prod = same code, esbuild minify.
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { build } from 'esbuild'
import type { CompileMode } from './compileProject'

export const RUNTIME_VERSION = '0.1.0-slice2'
const VUE_REACTIVITY = '3.5.44' // must equal the pin in package.json (vendor header)
// string-path arithmetic on import.meta.url (NOT `new URL()`): under vitest's
// jsdom env the global URL is jsdom's realm and node's fileURLToPath rejects
// cross-realm URL objects ("URL must be of scheme file") — measured in T11.
const ENTRY = resolve(dirname(fileURLToPath(import.meta.url)), '..', 'runtime', 'web', 'vendor-entry.ts')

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

export async function buildVendor(mode: CompileMode): Promise<string> {
  const hit = cache.get(mode)
  if (hit) return hit
  const versionBanner = `/*! omnilet-runtime ${RUNTIME_VERSION} mode=${mode} target=web vendor=@vue/reactivity@${VUE_REACTIVITY} */`
  const res = await build({
    entryPoints: [ENTRY],
    bundle: true,
    format: 'iife',
    globalName: 'OmniletRuntime',
    platform: 'neutral',
    target: 'es2017',
    minify: mode === 'prod',
    // vue dev-code carries `process.env.NODE_ENV` guards; devices have no
    // `process` global (found via the no-DOM vm probe). define bakes the mode value in.
    define: { 'process.env.NODE_ENV': JSON.stringify(mode === 'prod' ? 'production' : 'development') },
    write: false,
    legalComments: 'none',
    banner: { js: `"use strict";\n${versionBanner}` },
    footer: { js: WEB_FOOTER },
  })
  const code = res.outputFiles[0]!.text
  cache.set(mode, code)
  return code
}
