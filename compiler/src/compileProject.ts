// Task 10 (compile-slice1) + slice-2 Task 4: compileProject — the four-station
// pipeline assembly (spec §2: ingest -> IR -> table rewrite -> codegen+pack) and
// the fail-closed contract: ANY diagnostic (1xx/2xx/3xx-throw/4xx) blocks file
// emission entirely — a package with known defects is never written; the caller
// gets diagnostics. Target dispatch (Task 4): only the table set + codegen
// call-sites branch on target; stations/gates/emission are shared.
//
// Emitted tree (wechat target, counter fixture measured):
//   app.json                    mergeAppJson (author passthrough + pages injection)
//   app.js                      when author app.ts exists (createApp facade shape)
//   pages/<...>.wxml|.js|.wxss|.json   per ingest PageUnit (css/json optional)
//   omnilet.manifest.json       capability sidecar (401-gated before emit)
//   omnilet.d.ts                OUT-sidecar facade types (TYPE tier input;
//                               part of outDir, outside the PACKAGE file set —
//                               WeChat never loads it)
//   omnilet-runtime.js          esbuild vendor bundle (T11; the package-root
//                               slot the emitted js require-heads point at)
// Emitted tree (web target, g-web-g100-counter-out measured):
//   index.html                  shell + per-page template blocks (delivery seam (a))
//   main.js                     app entry when author app.ts exists (absent -> none)
//   pages/<...>.js|.css         CJS createPage pages + web css (rpx->px basis 750)
//   manifest.json               ENVELOPE LAST — sha256 of every other file's final bytes
//   omnilet.manifest.json / omnilet.d.ts / omnilet-runtime.js   unchanged shape
// mode='dev' ships a readable vendor bundle; mode='prod' ships the same code
// esbuild-minified (the leg the T10 prod-throw promised); all other bytes are
// mode-independent.
import { mkdirSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { loadCapabilities } from '../../packages/rule-schema/src/index'
import { checkCapabilities } from './capabilities'
import { emitAppEntryJs, emitAppJs, emitPageJs, emitPageJsWeb, RUNTIME_VENDOR } from './codegen/js'
import { emitPageJson, mergeAppJson } from './codegen/appjson'
import { DTS_FILE, emitDts } from './codegen/dts'
import { APP_ID_RE, ENVELOPE_FILE, MANIFEST_FILE, SIG_FILE, emitManifest, emitManifestEnvelope, emitManifestSignature } from './codegen/manifest'
import { emitHtml, emitPageTemplate } from './codegen/html'
import { emitCss } from './codegen/css'
import { emitWxml } from './codegen/wxml'
import { emitWxss } from './codegen/wxss'
import { buildTemplateAst } from './ir'
import { ingest } from './ingest'
import { rewrite } from './rewrite'
import { loadTables } from './tables'
import { wechatTables } from '../rules/wechat'
import { webTables } from '../rules/web'
import { buildVendor } from './vendor'
import type { PageUnit } from './ingest'
import type { Diag } from './types'
import { diag } from './diag'

export type CompileMode = 'dev' | 'prod'
export type CompileTarget = 'wechat' | 'web'

export type CompileOptions = {
  root: string
  outDir: string
  /** omitted = 'wechat'. 'web' dispatches the web rule tables + codegen family
   *  (slice-2 Task 4); both targets share stations 1-4 and the fail-closed
   *  contract (any diagnostic -> zero file emission, envelope last). */
  target?: CompileTarget
  /** omitted = 'dev'. 'prod' = minified vendor bundle; other artifacts identical. */
  mode?: CompileMode
  /** Required for target 'web': stable signed application identity (D37 card 1). */
  appId?: string
  /** Optional semver package version for update ordering (default 0.1.0, D37 card 4). */
  packageVersion?: string
}

export type CompileResult = {
  ok: boolean
  diagnostics: Diag[]
  /** package-root-relative artifact paths, sorted */
  artifacts: string[]
}

export async function compileProject(options: CompileOptions): Promise<CompileResult> {
  const { root, outDir } = options
  const mode: CompileMode = options.mode ?? 'dev'
  const diagnostics: Diag[] = []
  const isWeb = options.target === 'web'
  const appId = options.appId?.trim() ?? ''
  const packageVersion = options.packageVersion?.trim() ?? '0.1.0'
  if (isWeb && !APP_ID_RE.test(appId)) {
    diagnostics.push(diag(110, 'web 包清单 v1 必须携带签名的 appId（D37 卡片 1）', '通过 --app-id 传入稳定项目标识，格式 ^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$'))
  }
  if (isWeb && !/^\d+\.\d+\.\d+$/.test(packageVersion)) {
    diagnostics.push(diag(111, 'web 包 packageVersion 必须是 x.y.z 语义化版本', '通过 --package-version 传入如 1.0.1 的版本号'))
  }

  // [station 1] rule tables (throws TableGateError 301-303 — compile cannot
  // proceed without legal data; the CLI surfaces it) + ingest (throws IngestError).
  const tables = loadTables(isWeb ? webTables : wechatTables)
  const units = ingest(root, { platform: isWeb ? 'web' : 'wechat' })

  // [gate 4xx FIRST — spec §2] capability words must be registered (D17) before
  // anything emits: manifest refusal = whole-build refusal (fail-closed).
  const allRequires = units.pages.flatMap((p) => p.requires)
  diagnostics.push(...checkCapabilities(allRequires, loadCapabilities()))

  // [stations 2+3+4] per page: parse -> rewrite -> template/css/js/json codegen.
  // web target: the template rides index.html (delivery seam (a)), collected here.
  const files = new Map<string, string>()
  const webTemplates: { name: string; template: string; css: boolean }[] = []
  for (const page of units.pages) {
    for (const [rel, text] of compilePage(page, tables, diagnostics, webTemplates, isWeb)) files.set(rel, text)
  }

  // app level: wechat merges app.json (+ app.js); web emits no app.json — the
  // entry is main.js (app.ts present) and the shell index.html carries the
  // pages. app.ts absent -> no main.js (the web package has no app-level behavior, plan Task 4).
  if (isWeb) {
    if (units.app.ts !== null) {
      const appJs = emitAppEntryJs(units.app.ts)
      diagnostics.push(...tag(appJs.diagnostics, 'app.ts'))
      if (appJs.code !== null) files.set('main.js', appJs.code)
    }
    files.set('index.html', emitHtml(webTemplates, { title: webTitle(units.app.json) }))
  } else {
    const pageNames = units.pages.map((p) => p.name)
    const app = mergeAppJson(units.app.json, pageNames)
    diagnostics.push(...app.diagnostics)
    if (app.json !== null) files.set('app.json', app.json)
    if (units.app.ts !== null) {
      const appJs = emitAppJs(units.app.ts)
      diagnostics.push(...appJs.diagnostics)
      if (appJs.code !== null) files.set('app.js', appJs.code)
    }
  }

  files.set(MANIFEST_FILE, emitManifest(allRequires))
  files.set(DTS_FILE, emitDts())
  // vendor slot (T11): static across projects — cached per mode+target in vendor.ts.
  files.set(RUNTIME_VENDOR, await buildVendor(mode, isWeb ? 'web' : 'wechat'))

  // web envelope LAST (spec §2/§4): hashes the FINAL bytes of every other
  // package file — artifacts first, envelope second, no cycle.
  if (isWeb) {
    const envelopeFiles = [...files.entries()]
      .filter(([rel]) => rel !== ENVELOPE_FILE)
      .map(([path, bytes]) => ({ path, bytes }))
    const envelope = emitManifestEnvelope(envelopeFiles, { appId, packageVersion, minEngineVersion: '0.1.0' })
    files.set(ENVELOPE_FILE, envelope)
    // D30: sign the envelope's exact bytes; the sig is not itself hashed into the envelope.
    files.set(SIG_FILE, emitManifestSignature(envelope))
  }

  const ok = diagnostics.length === 0
  const artifacts = [...files.keys()].sort()
  if (ok) {
    for (const rel of artifacts) {
      const abs = join(outDir, rel)
      mkdirSync(dirname(abs), { recursive: true })
      writeFileSync(abs, files.get(rel)!)
    }
  }
  return { ok, diagnostics, ...(ok ? { artifacts } : { artifacts: [] }) }
}

function compilePage(
  page: PageUnit,
  tables: ReturnType<typeof loadTables>,
  diagnostics: Diag[],
  webTemplates: { name: string; template: string; css: boolean }[],
  isWeb: boolean,
): [string, string][] {
  const out: [string, string][] = []
  const htmlFile = `${page.name}.html`

  const ir = buildTemplateAst(page.html, htmlFile)
  diagnostics.push(...tag(ir.diagnostics, htmlFile))
  const rw = rewrite(ir.ast, tables)
  diagnostics.push(...tag(rw.diagnostics, htmlFile))
  // template-side escape: the page's output would ship a hole where the rejected
  // node was — the blocking diag already turns ok=false; skip the file itself.
  const templateClean = ir.diagnostics.length === 0 && rw.diagnostics.length === 0
  if (templateClean) {
    if (isWeb)
      webTemplates.push({ name: page.name, template: emitPageTemplate(page.name, rw.outAst), css: page.css !== null })
    else out.push([`${page.name}.wxml`, emitWxml(rw.outAst)])
  }

  const js = isWeb ? emitPageJsWeb(page.ts, page.name) : emitPageJs(page.ts, page.name)
  diagnostics.push(...tag(js.diagnostics, `${page.name}.ts`))
  if (js.code !== null) out.push([`${page.name}.js`, js.code])

  if (page.css !== null) {
    const css = isWeb ? emitCss(page.css, `${page.name}.css`, tables) : emitWxss(page.css, `${page.name}.css`, tables)
    diagnostics.push(...tag(css.diagnostics, `${page.name}.css`))
    if (css.code !== '') out.push([isWeb ? `${page.name}.css` : `${page.name}.wxss`, css.code])
  }

  if (!isWeb) {
    const pj = emitPageJson(page.json, `${page.name}.json`)
    diagnostics.push(...tag(pj.diagnostics, `${page.name}.json`))
    if (pj.json !== null) out.push([`${page.name}.json`, pj.json])
  }

  return out
}

/** index.html <title>: the author's app.json window title when parseable (same
 *  source of truth the wechat package reads via mergeAppJson), else neutral. */
function webTitle(appJson: string | null): string {
  try {
    const t = (JSON.parse(appJson ?? '{}') as { window?: { navigationBarTitleText?: string } }).window?.navigationBarTitleText
    return typeof t === 'string' && t !== '' ? t : 'omnilet'
  } catch {
    return 'omnilet'
  }
}

/** Negative/whitelist diags arrive location-free; label them with the source
 *  file (line 0 = "whole file", honest for shape-level rejections). */
function tag(diags: Diag[], file: string): Diag[] {
  return diags.map((d) => (d.loc ? d : { ...d, loc: { file, line: 0, col: 0 } }))
}
