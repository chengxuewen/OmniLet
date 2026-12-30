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
import { emitModuleJs, emitPageJsWeb } from './js'
import { buildDynamicTemplate, emitDynamicRenderJs, validateHmiTemplate } from './hmi-dynamic'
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

export type HmiLength = number | string // integer px, "NN%" percent, or "fill"
export type HmiMediaCondition = {
  minWidth?: number
  maxWidth?: number
  minHeight?: number
  maxHeight?: number
}
export type HmiMediaStyle = { condition: HmiMediaCondition; style: Partial<ResolvedHmiStyle> }

export type HmiLineHeightRaw = { unit: 'px' | 'number'; value: number }
export type HmiLetterSpacingRaw = { unit: 'px' | 'em'; value: number }

export type HmiCssDecl =
  | { kind: 'display'; value: 'flex' | 'none' }
  | { kind: 'flexDirection'; value: HmiDirection }
  | { kind: 'flexGrow'; value: number }
  | { kind: 'width' | 'height'; value: HmiLength }
  | { kind: 'padding' | 'gap'; value: number }
  | { kind: 'fill' | 'color'; value: string }
  | { kind: 'fontSize'; value: number }
  | { kind: 'lineHeight'; value: HmiLineHeightRaw }
  | { kind: 'letterSpacing'; value: HmiLetterSpacingRaw }
  | { kind: 'fontWeight'; value: number }
  | { kind: 'radius'; value: number }
  | { kind: 'borderWidth'; value: number }
  | { kind: 'borderColor'; value: string }

export type HmiCssRule = {
  tag?: string
  className?: string
  decls: HmiCssDecl[]
  priority: 0 | 1
  order: number
  media?: HmiMediaCondition
}

export type ResolvedHmiStyle = {
  width?: HmiLength
  height?: HmiLength
  flexGrow?: number
  display?: 'flex' | 'none'
  flexDirection: HmiDirection
  padding: number
  gap: number
  fill?: string
  stroke?: string
  strokeWidth?: number
  radius?: number
  textColor?: string
  fontSize?: number
  lineHeightRaw?: HmiLineHeightRaw
  letterSpacingRaw?: HmiLetterSpacingRaw
  lineHeightMilli?: number
  letterSpacingMilli?: number
  fontWeight?: number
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
        if (value !== 'flex' && value !== 'none') {
          diagnostics.push(hmiDiag(216, `display '${value}' is outside the flex/none subset`, loc))
          continue
        }
        out.push({ kind: 'display', value })
        break
      case 'flex-direction':
        if (value !== 'row' && value !== 'column') {
          diagnostics.push(hmiDiag(216, `flex-direction '${value}' must be row|column`, loc))
          continue
        }
        out.push({ kind: 'flexDirection', value })
        break
      case 'flex':
      case 'flex-grow': {
        const raw = prop === 'flex' ? value.split(/\s+/)[0] ?? '' : value
        if (raw !== '1') {
          diagnostics.push(hmiDiag(216, `${prop} '${value}' must be 1 in the flex subset`, loc))
          continue
        }
        out.push({ kind: 'flexGrow', value: 1 })
        break
      }
      case 'width':
      case 'height': {
        const percent = /^(\d+)%$/.exec(value.trim())
        if (percent) {
          const n = Number(percent[1])
          if (!Number.isInteger(n) || n <= 0 || n > 100) {
            diagnostics.push(hmiDiag(216, `length '${value}' must be a positive integer percent in 1..=100`, loc))
            continue
          }
          out.push({ kind: prop, value: `${n}%` })
          break
        }
        if (value.trim() === 'fill') {
          out.push({ kind: prop, value: 'fill' })
          break
        }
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
      case 'line-height': {
        const m = /^(\d+(?:\.\d{1,3})?)(px)?$/.exec(value)
        if (!m) {
          diagnostics.push(hmiDiag(216, `line-height '${value}' must be a number or px with up to 3 decimals`, loc))
          continue
        }
        const n = Number(m[1])
        const unit: HmiLineHeightRaw['unit'] = m[2] === 'px' ? 'px' : 'number'
        const ok = unit === 'px' ? n >= 1 && n <= 512 : n >= 0.5 && n <= 3
        if (!Number.isFinite(n) || !ok) {
          diagnostics.push(hmiDiag(216, `line-height '${value}' is outside the supported range`, loc))
          continue
        }
        out.push({ kind: 'lineHeight', value: { unit, value: n } })
        break
      }
      case 'letter-spacing': {
        const m = /^(-?\d+(?:\.\d{1,3})?)(px|em)$/.exec(value)
        if (!m) {
          diagnostics.push(hmiDiag(216, `letter-spacing '${value}' must be px or em with up to 3 decimals`, loc))
          continue
        }
        const n = Number(m[1])
        const unit: HmiLetterSpacingRaw['unit'] = m[2] === 'em' ? 'em' : 'px'
        const ok = unit === 'px' ? n >= -8 && n <= 32 : n >= -0.5 && n <= 2
        if (!Number.isFinite(n) || !ok) {
          diagnostics.push(hmiDiag(216, `letter-spacing '${value}' is outside the supported range`, loc))
          continue
        }
        out.push({ kind: 'letterSpacing', value: { unit, value: n } })
        break
      }
      case 'font-weight': {
        if (value === 'normal' || value === '400') {
          out.push({ kind: 'fontWeight', value: 400 })
          break
        }
        if (value === 'bold' || value === '700') {
          out.push({ kind: 'fontWeight', value: 700 })
          break
        }
        diagnostics.push(hmiDiag(216, `font-weight '${value}' must be normal|400|bold|700`, loc))
        break
      }
      case 'border-radius': {
        const m = /^(\d+)px$/.exec(value.trim())
        if (!m) {
          diagnostics.push(hmiDiag(216, `border-radius '${value}' must be non-negative integer px`, loc))
          continue
        }
        const radius = Number(m[1])
        if (!Number.isInteger(radius) || radius < 0 || radius > 4096) {
          diagnostics.push(hmiDiag(216, `border-radius '${value}' must be integer px in 0..=4096`, loc))
          continue
        }
        out.push({ kind: 'radius', value: radius })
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

function parseMediaCondition(
  params: string,
  file: string,
  loc: Diag['loc'],
  diagnostics: Diag[],
): HmiMediaCondition | null {
  const text = params.trim()
  if (text === '') return {}
  const condition: HmiMediaCondition = {}
  const parts = text.split(/\s+and\s+/i)
  for (const raw of parts) {
    const m = /^\(\s*(min-width|max-width|min-height|max-height)\s*:\s*(\d+)px\s*\)$/.exec(raw.trim())
    if (!m) {
      diagnostics.push(hmiDiag(216, `media condition '${raw.trim()}' is outside width/height px subset`, loc))
      return null
    }
    const value = Number(m[2])
    if (!Number.isInteger(value) || value <= 0) {
      diagnostics.push(hmiDiag(216, `media condition '${raw.trim()}' needs positive integer px`, loc))
      return null
    }
    const key = m[1]!.replace(/-([a-z])/g, (_, c: string) => c.toUpperCase()) as keyof HmiMediaCondition
    condition[key] = value
  }
  return condition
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
  const collectRule = (rule: postcss.Rule, media: HmiMediaCondition | undefined): void => {
    const nestedChild = (rule.nodes ?? []).some(
      (node) => node.type === 'rule' || node.type === 'atrule',
    )
    if (nestedChild) {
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
        ...(media !== undefined ? { media } : {}),
      })
    }
  }
  for (const node of root.nodes ?? []) {
    if (node.type === 'rule') {
      collectRule(node, undefined)
      continue
    }
    if (node.type === 'atrule') {
      if (node.name.toLowerCase() !== 'media') {
        diagnostics.push(hmiDiag(216, `at-rule '@${node.name}' is outside the static subset`, locOf(file, node.source)))
        continue
      }
      const condition = parseMediaCondition(node.params, file, locOf(file, node.source), diagnostics)
      if (condition === null) continue
      for (const child of node.nodes ?? []) {
        if (child.type === 'rule') collectRule(child, condition)
        else diagnostics.push(hmiDiag(216, `@media only supports flat rules`, locOf(file, node.source)))
      }
      continue
    }
    diagnostics.push(hmiDiag(216, `top-level ${node.type} is outside the flat static subset`, locOf(file, node.source)))
  }
  return { rules, diagnostics }
}

function ruleMatches(rule: HmiCssRule, tag: string, classes: readonly string[]): boolean {
  if (rule.tag !== undefined && rule.tag !== tag) return false
  if (rule.className !== undefined && !classes.includes(rule.className)) return false
  return rule.tag !== undefined || rule.className !== undefined
}

function applyHmiDecls(
  style: Partial<ResolvedHmiStyle>,
  decls: readonly HmiCssDecl[],
  border: { width?: number },
): void {
  for (const decl of decls) {
    switch (decl.kind) {
      case 'display':
        style.display = decl.value
        break
      case 'flexDirection':
        style.flexDirection = decl.value
        break
      case 'flexGrow':
        style.flexGrow = decl.value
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
      case 'lineHeight':
        style.lineHeightRaw = decl.value
        break
      case 'letterSpacing':
        style.letterSpacingRaw = decl.value
        break
      case 'fontWeight':
        style.fontWeight = decl.value
        break
      case 'radius':
        style.radius = decl.value
        break
      case 'borderWidth':
        border.width = decl.value
        break
      case 'borderColor':
        style.stroke = decl.value
        break
    }
  }
}

const DEFAULT_TEXT_FONT_SIZE = 16

function finalizeTypography(
  style: Partial<ResolvedHmiStyle>,
  fallbackFontSize: number,
  diagnostics: Diag[],
): void {
  const fontPx = style.fontSize ?? fallbackFontSize
  const lineHeight = style.lineHeightRaw
  delete style.lineHeightRaw
  if (lineHeight !== undefined) {
    const px = lineHeight.unit === 'px' ? lineHeight.value : lineHeight.value * fontPx
    const milli = Math.round(px * 1000)
    if (milli < 1000 || milli > 512000) {
      diagnostics.push(hmiDiag(216, `line-height computes outside 1..=512px`, { file: '<hmi-css>', line: 0, col: 0 }))
    } else {
      style.lineHeightMilli = milli
    }
  }
  const letterSpacing = style.letterSpacingRaw
  delete style.letterSpacingRaw
  if (letterSpacing !== undefined) {
    const px = letterSpacing.unit === 'px' ? letterSpacing.value : letterSpacing.value * fontPx
    const milli = Math.round(px * 1000)
    if (milli < -32000 || milli > 32000) {
      diagnostics.push(hmiDiag(216, `letter-spacing computes outside -32..=32px`, { file: '<hmi-css>', line: 0, col: 0 }))
    } else {
      style.letterSpacingMilli = milli
    }
  }
}

export function resolveHmiStyle(
  rules: readonly HmiCssRule[],
  element: { tag: string; classes: readonly string[] },
): { style: ResolvedHmiStyle; media: HmiMediaStyle[]; diagnostics: Diag[] } {
  const diagnostics: Diag[] = []
  const matched = rules
    .filter((rule) => ruleMatches(rule, element.tag, element.classes))
    .sort((a, b) => (a.priority === b.priority ? a.order - b.order : a.priority - b.priority))
  const base: ResolvedHmiStyle = { flexDirection: 'row', padding: 0, gap: 0 }
  const border: { width?: number } = {}
  for (const rule of matched) {
    if (rule.media === undefined) applyHmiDecls(base, rule.decls, border)
  }
  finalizeTypography(base, DEFAULT_TEXT_FONT_SIZE, diagnostics)
  if (border.width !== undefined && base.stroke === undefined) {
    diagnostics.push(hmiDiag(216, 'border-width requires border-color in the static subset', { file: '<hmi-css>', line: 0, col: 0 }))
  } else if (border.width === undefined && base.stroke !== undefined) {
    diagnostics.push(hmiDiag(216, 'border-color requires border-width in the static subset', { file: '<hmi-css>', line: 0, col: 0 }))
  } else if (border.width !== undefined) {
    base.strokeWidth = border.width
  }
  const groups = new Map<string, HmiMediaStyle>()
  for (const rule of matched) {
    if (rule.media === undefined) continue
    const key = JSON.stringify(rule.media)
    if (!groups.has(key)) groups.set(key, { condition: rule.media, style: {} })
    const partial = groups.get(key)!.style
    const partialBorder: { width?: number } = {}
    applyHmiDecls(partial, rule.decls, partialBorder)
    finalizeTypography(partial, base.fontSize ?? DEFAULT_TEXT_FONT_SIZE, diagnostics)
    if (partialBorder.width !== undefined) partial.strokeWidth = partialBorder.width
  }
  return { style: base, media: [...groups.values()], diagnostics }
}

function tagWithFile(diags: readonly Diag[], file: string): Diag[] {
  return diags.map((d) => (d.loc ? d : { ...d, loc: { file, line: 0, col: 0 } }))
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
  if (resolved.media.length > 0) {
    diagnostics.push(
      hmiDiag(216, 'responsive @media rules require the dynamic HMI target', { file, line: 0, col: 0 }),
    )
    return null
  }
  const css = resolved.style
  const width = isRoot ? (css.width ?? HMI_VIEWPORT.width) : css.width
  const height = isRoot ? (css.height ?? HMI_VIEWPORT.height) : css.height
  if (width === undefined || height === undefined) {
    diagnostics.push(
      hmiDiag(217, `element <${out.tag} class="${classes.join(' ')}"> needs explicit width/height`, { file, line: 0, col: 0 }),
    )
    return null
  }
  if (typeof width !== 'number' || typeof height !== 'number' || css.flexGrow !== undefined || css.display === 'none') {
    diagnostics.push(
      hmiDiag(216, `responsive length/flex/display on <${out.tag}> requires the dynamic HMI target`, { file, line: 0, col: 0 }),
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
    ...(css.radius !== undefined ? { radius: css.radius } : {}),
    ...(css.textColor !== undefined ? { textColor: css.textColor } : {}),
    ...(css.fontSize !== undefined ? { fontSize: css.fontSize } : {}),
    ...(css.lineHeightMilli !== undefined ? { lineHeightMilli: css.lineHeightMilli } : {}),
    ...(css.letterSpacingMilli !== undefined ? { letterSpacingMilli: css.letterSpacingMilli } : {}),
    ...(css.fontWeight !== undefined ? { fontWeight: css.fontWeight } : {}),
  }
  return { role, style, ...(text !== undefined ? { text } : {}), children }
}

export function compileHmiPage(
  page: PageUnit,
  tables: TableSet,
  diagnostics: Diag[],
): { file: string; content: string | Buffer } | null {
  const startCount = diagnostics.length
  const htmlFile = `${page.name}.html`
  const cssFile = `${page.name}.css`

  const ir = buildTemplateAst(page.html, htmlFile)
  diagnostics.push(...tagWithFile(ir.diagnostics, htmlFile))
  let dynamic = false
  if (ir.diagnostics.length === 0) {
    const check = validateHmiTemplate(ir.ast, htmlFile, page.html)
    diagnostics.push(...check.diagnostics)
    dynamic = check.dynamic && check.diagnostics.length === 0
  }
  if (diagnostics.length > startCount) return null

  let pageCode: string | null = null
  if (dynamic) {
    const js = emitModuleJs(page.ts, {
      file: `${page.name}.ts`,
      factory: 'createPage',
      runtimeRel: 'omnilet-hmi-runtime.js',
    })
    diagnostics.push(...tagWithFile(js.diagnostics, `${page.name}.ts`))
    pageCode = js.code
  } else {
    const js = emitPageJsWeb(page.ts, page.name)
    diagnostics.push(...tagWithFile(js.diagnostics, `${page.name}.ts`))
  }
  if (diagnostics.length > startCount) return null

  const rw = rewrite(ir.ast, tables)
  diagnostics.push(...tagWithFile(rw.diagnostics, htmlFile))
  if (diagnostics.length > startCount) return null

  const css = parseHmiCss(page.css, cssFile, tables)
  diagnostics.push(...css.diagnostics)
  if (diagnostics.length > startCount) return null

  const rootEls = rw.outAst.filter((n): n is Extract<OutNode, { kind: 'el' }> => n.kind === 'el')
  const stray = rw.outAst.some((n) => n.kind !== 'el' && !(n.kind === 'text' && n.value.trim() === ''))
  if (rootEls.length !== 1 || stray) {
    diagnostics.push(hmiDiag(216, 'HMI template requires exactly one static root element', { file: htmlFile, line: 0, col: 0 }))
    return null
  }

  if (dynamic) {
    const template = buildDynamicTemplate(
      ir.ast,
      (tag, classes) => resolveHmiStyle(css.rules, { tag, classes }),
      tables,
      htmlFile,
      diagnostics,
    )
    if (template === null || pageCode === null || diagnostics.length > startCount) return null
    const code = `${pageCode}${emitDynamicRenderJs(template)}`
    return { file: `${page.name}.hmi.js`, content: code }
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
  return { file: `${page.name}.hmi.bin`, content: bytes }
}
