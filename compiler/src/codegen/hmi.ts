// Track H D2 Task 3: HMI static-target compiler. Reuses the web rule tables and
// template gates, then maps the strictly static template/CSS subset to
// DisplayList v2 bytes. Every unsupported construct fails closed with
// diagnostics 215-219; JS is validated through existing script gates then
// discarded.
import postcss from 'postcss'
import { hmiDiag } from '../diag'
import { buildTemplateAst } from '../ir'
import { classPrefixPolicy, rewrite, type OutNode } from '../rewrite'
import { RPX_BASIS, prefixClasses } from './css'
import { emitPageJsWeb } from './js'
import { HMI_MAX_FONT_SIZE, HMI_MAX_TEXT_BYTES, encodeDisplayList } from './displaylist'
import {
  HMI_VIEWPORT,
  layoutHmi,
  type HmiDirection,
  type HmiNode,
  type HmiRole,
  type HmiStyle,
} from './hmi-layout'
import type { TableSet } from '../tables'
import type { PageUnit } from '../ingest'
import type { Diag } from '../types'

const RPX_PX = 375 / RPX_BASIS
const HEX_COLOR = /^#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/
const SIMPLE_SELECTOR = /^([a-zA-Z][\w-]*)?(?:\.([A-Za-z_][\w-]*))?$/
const DYNAMIC_ATTRS = new Set([
  'data-if',
  'data-for',
  'data-for-item',
  'data-for-index',
  'data-key',
  'click',
])

export type HmiCssDecl =
  | { kind: 'display'; value: 'flex' }
  | { kind: 'flexDirection'; value: HmiDirection }
  | { kind: 'width' | 'height'; value: number }
  | { kind: 'padding' | 'gap'; value: number }
  | { kind: 'fill' | 'color'; value: string }
  | { kind: 'fontSize'; value: number }
  | { kind: 'borderWidth'; value: number }
  | { kind: 'borderColor'; value: string }

export type HmiCssRule = {
  tag?: string
  className?: string
  decls: HmiCssDecl[]
  priority: 0 | 1
  order: number
}

export type ResolvedHmiStyle = {
  width?: number
  height?: number
  flexDirection: HmiDirection
  padding: number
  gap: number
  fill?: string
  stroke?: string
  strokeWidth?: number
  textColor?: string
  fontSize?: number
}

function locOf(file: string, source?: { start?: { line?: number; column?: number } }): Diag['loc'] {
  return {
    file,
    line: source?.start?.line ?? 0,
    col: source?.start?.column ?? 0,
  }
}

export function normalizeHexColor(value: string): string | null {
  const trimmed = value.trim()
  if (!HEX_COLOR.test(trimmed)) return null
  const h = trimmed.slice(1).toLowerCase()
  if (h.length === 3) return `#${h[0]}${h[0]}${h[1]}${h[1]}${h[2]}${h[2]}`
  return `#${h}`
}

function parseLengthPx(
  value: string,
  file: string,
  loc: Diag['loc'],
  diagnostics: Diag[],
  opts: { positive: boolean },
): number | null {
  const m = /^(-?\d+(?:\.\d+)?)(px|rpx)$/.exec(value.trim())
  if (!m) {
    diagnostics.push(hmiDiag(216, `length '${value}' must be integer px/rpx`, loc))
    return null
  }
  const raw = Number(m[1])
  const px = m[2] === 'rpx' ? raw * RPX_PX : raw
  if (!Number.isFinite(px) || !Number.isInteger(px)) {
    diagnostics.push(hmiDiag(219, `length '${value}' is fractional after px conversion`, loc))
    return null
  }
  if (opts.positive ? px <= 0 : px < 0) {
    diagnostics.push(hmiDiag(219, `length '${value}' must be ${opts.positive ? 'positive' : 'non-negative'}`, loc))
    return null
  }
  void file
  return px
}

function parseColorValue(value: string, loc: Diag['loc'], diagnostics: Diag[]): string | null {
  const normalized = normalizeHexColor(value)
  if (normalized === null) {
    diagnostics.push(hmiDiag(216, `color '${value.trim()}' must be #rgb or #rrggbb`, loc))
    return null
  }
  return normalized
}

function parseDeclarations(
  decls: readonly { prop: string; value: string; source?: { start?: { line?: number; column?: number } } }[],
  file: string,
  diagnostics: Diag[],
): HmiCssDecl[] {
  const out: HmiCssDecl[] = []
  for (const decl of decls) {
    const prop = decl.prop.trim().toLowerCase()
    const value = decl.value.trim()
    const loc = locOf(file, decl.source)
    switch (prop) {
      case 'display':
        if (value !== 'flex') {
          diagnostics.push(hmiDiag(216, `display '${value}' is outside the flex subset`, loc))
          continue
        }
        out.push({ kind: 'display', value: 'flex' })
        break
      case 'flex-direction':
        if (value !== 'row' && value !== 'column') {
          diagnostics.push(hmiDiag(216, `flex-direction '${value}' must be row|column`, loc))
          continue
        }
        out.push({ kind: 'flexDirection', value })
        break
      case 'width':
      case 'height': {
        const px = parseLengthPx(value, file, loc, diagnostics, { positive: true })
        if (px !== null) out.push({ kind: prop, value: px })
        break
      }
      case 'padding':
      case 'gap': {
        const px = parseLengthPx(value, file, loc, diagnostics, { positive: false })
        if (px !== null) out.push({ kind: prop, value: px })
        break
      }
      case 'background-color': {
        const color = parseColorValue(value, loc, diagnostics)
        if (color !== null) out.push({ kind: 'fill', value: color })
        break
      }
      case 'color': {
        const color = parseColorValue(value, loc, diagnostics)
        if (color !== null) out.push({ kind: 'color', value: color })
        break
      }
      case 'font-size': {
        const m = /^(\d+(?:\.\d+)?)(px|rpx)$/.exec(value)
        if (!m || m[2] !== 'px') {
          diagnostics.push(hmiDiag(216, `font-size '${value}' must be positive integer px`, loc))
          continue
        }
        const size = Number(m[1])
        if (!Number.isInteger(size) || size <= 0 || size > HMI_MAX_FONT_SIZE) {
          diagnostics.push(
            hmiDiag(216, `font-size '${value}' must be positive integer px in 1..=${HMI_MAX_FONT_SIZE}`, loc),
          )
          continue
        }
        out.push({ kind: 'fontSize', value: size })
        break
      }
      case 'border': {
        const m = /^(\d+)px\s+solid\s+(#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6}))$/.exec(value)
        if (!m) {
          diagnostics.push(hmiDiag(216, `border '${value}' must be '<int>px solid <hex>'`, loc))
          continue
        }
        const width = Number(m[1])
        if (!Number.isInteger(width) || width <= 0) {
          diagnostics.push(hmiDiag(216, `border width '${value}' must be positive integer px`, loc))
          continue
        }
        const color = normalizeHexColor(m[2]!)!
        out.push({ kind: 'borderWidth', value: width }, { kind: 'borderColor', value: color })
        break
      }
      case 'border-width': {
        const m = /^(\d+)px$/.exec(value)
        if (!m) {
          diagnostics.push(hmiDiag(216, `border-width '${value}' must be positive integer px`, loc))
          continue
        }
        const width = Number(m[1])
        if (!Number.isInteger(width) || width <= 0) {
          diagnostics.push(hmiDiag(216, `border-width '${value}' must be positive integer px`, loc))
          continue
        }
        out.push({ kind: 'borderWidth', value: width })
        break
      }
      case 'border-color': {
        const color = parseColorValue(value, loc, diagnostics)
        if (color !== null) out.push({ kind: 'borderColor', value: color })
        break
      }
      default:
        diagnostics.push(hmiDiag(216, `declaration '${prop}' is outside the static subset`, loc))
    }
  }
  return out
}

export function parseHmiCss(cssText: string | null, file: string, tables: TableSet): { rules: HmiCssRule[]; diagnostics: Diag[] } {
  const diagnostics: Diag[] = []
  const rules: HmiCssRule[] = []
  if (cssText === null) return { rules, diagnostics }
  let root: postcss.Root
  try {
    root = postcss.parse(cssText, { from: file })
  } catch (e) {
    const msg = e instanceof Error ? e.message.split('\n')[0] : String(e)
    return { rules, diagnostics: [hmiDiag(216, `css parse error: ${msg}`, { file, line: 0, col: 0 })] }
  }
  const policy = classPrefixPolicy(tables)
  let order = 0
  root.walkAtRules((at) => {
    diagnostics.push(hmiDiag(216, `at-rule '@${at.name}' is outside the static subset`, locOf(file, at.source)))
    at.remove()
  })
  root.walkRules((rule) => {
    const nestedChild = (rule.nodes ?? []).some(
      (node) => node.type === 'rule' || node.type === 'atrule',
    )
    const nestedRule = rule.parent !== undefined && rule.parent.type !== 'root'
    if (nestedChild || nestedRule) {
      diagnostics.push(
        hmiDiag(216, `nested rule '${rule.selector}' is outside the flat static subset`, locOf(file, rule.source)),
      )
      return
    }
    const declarationNodes = (rule.nodes ?? []).filter(
      (node): node is postcss.Declaration => node.type === 'decl',
    )
    const decls = parseDeclarations(declarationNodes, file, diagnostics)
    if (decls.length === 0) return
    for (const sel of rule.selectors) {
      const prefixed = prefixClasses(sel.trim(), policy)
      const m = SIMPLE_SELECTOR.exec(prefixed)
      if (!m || (!m[1] && !m[2])) {
        diagnostics.push(
          hmiDiag(216, `selector '${sel.trim()}' must be a simple tag, .class, or tag.class`, locOf(file, rule.source)),
        )
        continue
      }
      const tag = m[1]
      const className = m[2]
      rules.push({
        ...(tag ? { tag } : {}),
        ...(className ? { className } : {}),
        decls,
        priority: className ? 1 : 0,
        order: order++,
      })
    }
  })
  return { rules, diagnostics }
}

function ruleMatches(rule: HmiCssRule, tag: string, classes: readonly string[]): boolean {
  if (rule.tag !== undefined && rule.tag !== tag) return false
  if (rule.className !== undefined && !classes.includes(rule.className)) return false
  return rule.tag !== undefined || rule.className !== undefined
}

export function resolveHmiStyle(
  rules: readonly HmiCssRule[],
  element: { tag: string; classes: readonly string[] },
): { style: ResolvedHmiStyle; diagnostics: Diag[] } {
  const diagnostics: Diag[] = []
  const matched = rules
    .filter((rule) => ruleMatches(rule, element.tag, element.classes))
    .sort((a, b) => (a.priority === b.priority ? a.order - b.order : a.priority - b.priority))
  const style: ResolvedHmiStyle = { flexDirection: 'row', padding: 0, gap: 0 }
  let borderWidth: number | undefined
  for (const rule of matched) {
    for (const decl of rule.decls) {
      switch (decl.kind) {
        case 'display':
          break
        case 'flexDirection':
          style.flexDirection = decl.value
          break
        case 'width':
          style.width = decl.value
          break
        case 'height':
          style.height = decl.value
          break
        case 'padding':
          style.padding = decl.value
          break
        case 'gap':
          style.gap = decl.value
          break
        case 'fill':
          style.fill = decl.value
          break
        case 'color':
          style.textColor = decl.value
          break
        case 'fontSize':
          style.fontSize = decl.value
          break
        case 'borderWidth':
          borderWidth = decl.value
          break
        case 'borderColor':
          style.stroke = decl.value
          break
      }
    }
  }
  if (borderWidth !== undefined && style.stroke === undefined) {
    diagnostics.push(hmiDiag(216, 'border-width requires border-color in the static subset', { file: '<hmi-css>', line: 0, col: 0 }))
  } else if (borderWidth === undefined && style.stroke !== undefined) {
    diagnostics.push(hmiDiag(216, 'border-color requires border-width in the static subset', { file: '<hmi-css>', line: 0, col: 0 }))
  } else if (borderWidth !== undefined) {
    style.strokeWidth = borderWidth
  }
  return { style, diagnostics }
}

function tagWithFile(diags: readonly Diag[], file: string): Diag[] {
  return diags.map((d) => (d.loc ? d : { ...d, loc: { file, line: 0, col: 0 } }))
}

type VueNode = {
  type: number
  tag?: string
  props?: {
    type: number
    name?: string
    rawName?: string
    value?: { content?: string }
    arg?: { content?: string }
    exp?: { content?: string }
  }[]
  children?: VueNode[]
  content?: unknown
}

function checkOriginalTemplate(ast: unknown, file: string, diagnostics: Diag[]): boolean {
  let clean = true
  const fail = (what: string): void => {
    clean = false
    diagnostics.push(hmiDiag(215, what, { file, line: 0, col: 0 }))
  }
  const walk = (node: VueNode): void => {
    if (node.type === 5) fail('template interpolation is not supported by the static HMI target')
    if (node.type === 1 && node.props) {
      for (const prop of node.props) {
        if (prop.type === 7) {
          fail(`dynamic/event directive '${prop.rawName ?? prop.name ?? ''}' is not supported`)
        } else if (prop.type === 6) {
          const name = prop.name ?? ''
          if (
            name === 'click' ||
            name.startsWith('catch') ||
            name.startsWith('bind') ||
            name.startsWith('@') ||
            name.startsWith('v-')
          ) {
            fail(`event/dynamic attribute '${name}' is not supported`)
          }
          if (/\{\{/.test(prop.value?.content ?? '')) fail(`dynamic attribute '${name}' is not supported`)
        }
      }
    }
    for (const child of node.children ?? []) walk(child)
  }
  const root = ast as VueNode
  for (const child of root.children ?? []) walk(child)
  return clean
}

function buildHmiNode(
  out: OutNode,
  rules: readonly HmiCssRule[],
  isRoot: boolean,
  file: string,
  diagnostics: Diag[],
): HmiNode | null {
  if (out.kind === 'interp') {
    diagnostics.push(hmiDiag(215, 'template interpolation is not supported by the static HMI target', { file, line: 0, col: 0 }))
    return null
  }
  if (out.kind === 'text') {
    diagnostics.push(hmiDiag(216, 'text is not allowed as a child element position', { file, line: 0, col: 0 }))
    return null
  }
  const role: HmiRole | null = out.tag === 'div' ? 'box' : out.tag === 'span' ? 'text' : out.tag === 'button' ? 'button' : null
  if (role === null) {
    diagnostics.push(hmiDiag(216, `tag <${out.tag}> is outside the static HMI subset`, { file, line: 0, col: 0 }))
    return null
  }
  let classes: string[] = []
  for (const attr of out.attrs) {
    if (DYNAMIC_ATTRS.has(attr.k) || attr.k.startsWith('catch') || attr.k.startsWith('bind')) {
      diagnostics.push(hmiDiag(215, `dynamic/event attribute '${attr.k}' is not supported`, { file, line: 0, col: 0 }))
      return null
    }
    if (attr.k === 'class') {
      classes = attr.v.trim().split(/\s+/).filter((s) => s !== '')
    } else if (attr.k !== 'ol:requires') {
      diagnostics.push(hmiDiag(216, `attribute '${attr.k}' is outside the static HMI subset`, { file, line: 0, col: 0 }))
      return null
    }
  }
  const resolved = resolveHmiStyle(rules, { tag: out.tag, classes })
  for (const d of resolved.diagnostics) {
    diagnostics.push({ ...d, loc: { file, line: d.loc?.line ?? 0, col: d.loc?.col ?? 0 } })
  }
  if (resolved.diagnostics.length > 0) return null
  const css = resolved.style
  const width = isRoot ? (css.width ?? HMI_VIEWPORT.width) : css.width
  const height = isRoot ? (css.height ?? HMI_VIEWPORT.height) : css.height
  if (width === undefined || height === undefined) {
    diagnostics.push(
      hmiDiag(217, `element <${out.tag} class="${classes.join(' ')}"> needs explicit width/height`, { file, line: 0, col: 0 }),
    )
    return null
  }
  if (css.stroke !== undefined && css.strokeWidth !== undefined) {
    if (css.strokeWidth <= 0 || css.strokeWidth > Math.min(width, height)) {
      diagnostics.push(
        hmiDiag(219, `border width ${css.strokeWidth} exceeds min(${width},${height})`, { file, line: 0, col: 0 }),
      )
      return null
    }
  }

  let text: string | undefined
  const children: HmiNode[] = []
  const textParts: string[] = []
  for (const child of out.children) {
    if (child.kind === 'text') {
      textParts.push(child.value)
    } else if (child.kind === 'interp') {
      diagnostics.push(hmiDiag(215, 'template interpolation is not supported by the static HMI target', { file, line: 0, col: 0 }))
      return null
    } else {
      const built = buildHmiNode(child, rules, false, file, diagnostics)
      if (built === null) return null
      children.push(built)
    }
  }
  const joined = textParts.join('').trim()
  if (joined !== '') {
    const textBytes = Buffer.byteLength(joined, 'utf8')
    if (joined.includes('\0') || textBytes > HMI_MAX_TEXT_BYTES) {
      diagnostics.push(
        hmiDiag(218, `text '${joined.slice(0, 24)}' must be 1..1024 UTF-8 bytes without NUL`, { file, line: 0, col: 0 }),
      )
      return null
    }
    text = joined
  }

  const style: HmiStyle = {
    width,
    height,
    display: 'flex',
    flexDirection: css.flexDirection,
    padding: css.padding,
    gap: css.gap,
    ...(css.fill !== undefined ? { fill: css.fill } : {}),
    ...(css.stroke !== undefined ? { stroke: css.stroke } : {}),
    ...(css.strokeWidth !== undefined ? { strokeWidth: css.strokeWidth } : {}),
    ...(css.textColor !== undefined ? { textColor: css.textColor } : {}),
    ...(css.fontSize !== undefined ? { fontSize: css.fontSize } : {}),
  }
  return { role, style, ...(text !== undefined ? { text } : {}), children }
}

export function compileHmiPage(
  page: PageUnit,
  tables: TableSet,
  diagnostics: Diag[],
): { file: string; bytes: Buffer } | null {
  const startCount = diagnostics.length
  const htmlFile = `${page.name}.html`
  const cssFile = `${page.name}.css`

  const js = emitPageJsWeb(page.ts, page.name)
  diagnostics.push(...tagWithFile(js.diagnostics, `${page.name}.ts`))

  const ir = buildTemplateAst(page.html, htmlFile)
  diagnostics.push(...tagWithFile(ir.diagnostics, htmlFile))
  if (ir.diagnostics.length === 0 && !checkOriginalTemplate(ir.ast, htmlFile, diagnostics)) {
    return null
  }
  if (diagnostics.length > startCount) return null

  const rw = rewrite(ir.ast, tables)
  diagnostics.push(...tagWithFile(rw.diagnostics, htmlFile))
  if (rw.diagnostics.length > 0) return null

  const css = parseHmiCss(page.css, cssFile, tables)
  diagnostics.push(...css.diagnostics)
  if (css.diagnostics.length > 0) return null

  const rootEls = rw.outAst.filter((n): n is Extract<OutNode, { kind: 'el' }> => n.kind === 'el')
  const stray = rw.outAst.some((n) => n.kind !== 'el' && !(n.kind === 'text' && n.value.trim() === ''))
  if (rootEls.length !== 1 || stray) {
    diagnostics.push(hmiDiag(216, 'HMI template requires exactly one static root element', { file: htmlFile, line: 0, col: 0 }))
    return null
  }
  const root = buildHmiNode(rootEls[0]!, css.rules, true, htmlFile, diagnostics)
  if (root === null) return null

  const beforeLayout = diagnostics.length
  const layout = layoutHmi(root, HMI_VIEWPORT, diagnostics, htmlFile)
  if (diagnostics.length > beforeLayout) return null

  const bytes = encodeDisplayList({
    width: HMI_VIEWPORT.width,
    height: HMI_VIEWPORT.height,
    ops: layout.ops,
  })
  return { file: `${page.name}.hmi.bin`, bytes }
}
