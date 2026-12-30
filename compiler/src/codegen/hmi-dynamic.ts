// Track H D5 Task 1: dynamic HMI template subset validation and page render JS emission.
// Accepts interpolation, v-if, v-for with mandatory :key, and @tap/bindtap bare methods;
// unsupported dynamic syntax fails closed with diagnostic 215.
import { diag, hmiDiag } from '../diag'
import { parseExpr, type ExprNode } from '../expr'
import { classPrefix } from '../rewrite'
import { HMI_MAX_TEXT_BYTES } from './displaylist'
import { HMI_VIEWPORT, type HmiDirection, type HmiRole } from './hmi-layout'
import type { HmiLength, HmiMediaCondition, HmiMediaStyle, ResolvedHmiStyle } from './hmi'
import type { TableSet } from '../tables'
import type { Diag } from '../types'

const HANDLER_RE = /^[A-Za-z_$][\w$]*$/
const FOR_HEADER_RE = /^\(?\s*([A-Za-z_$][\w$]*)\s*(?:,\s*([A-Za-z_$][\w$]*)\s*)?\)?\s+in\s+([\s\S]+)$/
const SUPPORTED_TAGS = new Set(['view', 'text', 'button', 'canvas'])
const INPUT_EVENTS = new Set(['input', 'confirm', 'focus', 'blur'])
const POINTER_EVENTS = ['pointerenter', 'pointerleave', 'pointerdown', 'pointermove', 'pointerup'] as const

type VueExp = { content?: string } | undefined
type VueProp = {
  type: number
  name?: string
  rawName?: string
  value?: { content?: string }
  arg?: VueExp
  exp?: VueExp
  modifiers?: { content?: string }[]
}
type VueNode = {
  type: number
  tag?: string
  props?: VueProp[]
  children?: VueNode[]
  content?: unknown
}
type VueRoot = { children?: VueNode[] }

type ForHeader = { item: string; index: string; listRaw: string }

export type DynamicTextPart = { lit: string } | { expr: ExprNode }

export type DynamicInputTemplate = {
  value: DynamicTextPart[]
  placeholder?: DynamicTextPart[]
  input: string
  confirm?: string
  focus?: string
  blur?: string
}

export type DynamicTemplateNode = {
  id: number
  role: HmiRole | 'input' | 'canvas'
  style: DynamicStyle
  tap?: string
  ifExpr?: ExprNode
  loop?: { list: ExprNode; item: string; index: string; key: ExprNode }
  text?: DynamicTextPart[]
  input?: DynamicInputTemplate
  ready?: string
  pointer?: Record<string, string>
  media?: DynamicMediaStyle[]
  children: DynamicTemplateNode[]
}

export type DynamicStyle = {
  width: HmiLength
  height: HmiLength
  flexDirection: HmiDirection
  flexGrow?: number
  display?: 'flex' | 'none'
  padding: number
  gap: number
  fill?: string
  stroke?: string
  strokeWidth?: number
  radius?: number
  textColor?: string
  fontSize?: number
  lineHeightMilli?: number
  letterSpacingMilli?: number
  fontWeight?: number
}

export type DynamicMediaStyle = {
  condition: HmiMediaCondition
  style: Partial<DynamicStyle>
}

export type DynamicStyleResolver = (
  tag: string,
  classes: readonly string[],
) => { style: ResolvedHmiStyle; media?: HmiMediaStyle[]; diagnostics: Diag[] }

function propRawName(p: VueProp): string {
  return p.rawName ?? p.name ?? ''
}

function parseForHeader(raw: string): ForHeader | null {
  const m = FOR_HEADER_RE.exec(raw)
  if (!m) return null
  const listRaw = (m[3] ?? '').trim()
  if (listRaw === '') return null
  return { item: m[1]!, index: m[2] ?? 'index', listRaw }
}

function keyShapeOk(raw: string, item: string): boolean {
  const parsed = parseExpr(raw.trim())
  if (!parsed.ok) return false
  const node = parsed.node
  if (node.nt === 'lit') return node.lit === 'string'
  if (node.nt !== 'path') return false
  if (node.parts.length === 1) return true
  return node.parts.length === 2 && node.parts[0] === item
}

function isKeyProp(p: VueProp): boolean {
  return p.type === 7 && p.name === 'bind' && p.arg?.content === 'key'
}

function isForProp(p: VueProp): boolean {
  return p.type === 7 && p.name === 'for'
}

function isIfProp(p: VueProp): boolean {
  return p.type === 7 && p.name === 'if'
}

function isTapProp(p: VueProp): boolean {
  return p.type === 7 && p.name === 'on' && p.arg?.content === 'tap'
}

function validateEventProp(p: VueProp, dynamic: { value: boolean }, fail: (what: string) => void): void {
  dynamic.value = true
  if (propRawName(p) !== '@tap') {
    fail(`event directive '${propRawName(p)}' is outside the dynamic tap subset`)
    return
  }
  if ((p.modifiers ?? []).length > 0) {
    fail(`event modifier on '${propRawName(p)}' is outside the dynamic tap subset`)
    return
  }
  const raw = (p.exp?.content ?? '').trim()
  if (!HANDLER_RE.test(raw)) {
    fail(`tap handler '${raw}' must be a bare page method name`)
  }
}

function parseInputAttrParts(
  raw: string,
): { ok: true; parts: DynamicTextPart[] } | { ok: false; reason: string } {
  const parts: DynamicTextPart[] = []
  let i = 0
  while (i < raw.length) {
    const open = raw.indexOf('{{', i)
    if (open < 0) {
      parts.push({ lit: raw.slice(i) })
      break
    }
    if (open > i) parts.push({ lit: raw.slice(i, open) })
    const close = raw.indexOf('}}', open + 2)
    if (close < 0) return { ok: false, reason: 'unterminated interpolation' }
    const exprRaw = raw.slice(open + 2, close).trim()
    if (exprRaw === '') return { ok: false, reason: 'empty interpolation' }
    const parsed = parseExpr(exprRaw)
    if (!parsed.ok) return { ok: false, reason: parsed.reason }
    parts.push({ expr: parsed.node })
    i = close + 2
  }
  return { ok: true, parts }
}

function inputHasChildren(source: string): boolean {
  const openRe = /<input\b(?:"[^"]*"|'[^']*'|[^'">])*>/gi
  let match: RegExpExecArray | null
  while ((match = openRe.exec(source)) !== null) {
    const after = match.index + match[0].length
    const nextOpen = source.slice(after).search(/<input\b/i)
    const limit = nextOpen < 0 ? source.length : after + nextOpen
    const closeRel = source.slice(after, limit).search(/<\/input\s*>/i)
    if (closeRel >= 0 && source.slice(after, after + closeRel).trim() !== '') return true
  }
  return false
}

function validateInputProps(props: VueProp[], fail: (what: string) => void): void {
  const seen = new Map<string, string>()
  for (const p of props) {
    if (p.type === 7) {
      if (isIfProp(p) || isForProp(p) || isKeyProp(p)) continue
      if (p.name === 'on') {
        const arg = p.arg?.content ?? ''
        if (!INPUT_EVENTS.has(arg)) {
          fail(`event directive '${propRawName(p)}' is outside the input event subset`)
          continue
        }
        if ((p.modifiers ?? []).length > 0) {
          fail(`event modifier on '${propRawName(p)}' is outside the input subset`)
        }
        const raw = (p.exp?.content ?? '').trim()
        if (!HANDLER_RE.test(raw)) {
          fail(`${arg} handler '${raw}' must be a bare page method name`)
        }
        if (seen.has(arg)) fail(`duplicate ${arg} binding on <input>`)
        else seen.set(arg, propRawName(p))
        continue
      }
      if (p.name === 'model') {
        fail('v-model is not supported on <input>')
        continue
      }
      fail(`dynamic directive '${propRawName(p)}' is outside the input subset`)
      continue
    }
    if (p.type !== 6) continue
    const name = p.name ?? ''
    const value = p.value?.content ?? ''
    if (name === 'class' || name === 'ol:requires') continue
    if (name.startsWith('bind')) {
      const ev = name.slice(4)
      if (!INPUT_EVENTS.has(ev)) {
        fail(`event attribute '${name}' is outside the input event subset`)
        continue
      }
      if (!HANDLER_RE.test(value.trim())) {
        fail(`${name} handler '${value.trim()}' must be a bare page method name`)
      }
      if (seen.has(ev)) fail(`duplicate ${ev} binding on <input>`)
      else seen.set(ev, name)
      continue
    }
    if (name === 'value' || name === 'placeholder') {
      const parsed = parseInputAttrParts(value)
      if (!parsed.ok) {
        fail(`invalid ${name} interpolation: ${parsed.reason}`)
        continue
      }
      if (parsed.parts.some((part) => 'lit' in part && part.lit.includes('\0'))) {
        fail(`${name} must not contain NUL`)
        continue
      }
      const allLit = parsed.parts.every((part) => 'lit' in part)
      const literalBytes = parsed.parts.reduce(
        (sum, part) => sum + ('lit' in part ? Buffer.byteLength(part.lit, 'utf8') : 0),
        0,
      )
      if (allLit && literalBytes > HMI_MAX_TEXT_BYTES) {
        fail(`${name} must be 0..=1024 UTF-8 bytes`)
      }
      continue
    }
    fail(`attribute '${name}' is outside the input subset`)
  }
  if (!seen.has('input')) fail('input requires a bare @input or bindinput handler')
}

/** Structural HMI template gate shared by static and dynamic pages. */
export function validateHmiTemplate(
  ast: unknown,
  file: string,
  source?: string,
): { diagnostics: Diag[]; dynamic: boolean } {
  const diagnostics: Diag[] = []
  const dynamic = { value: false }
  const fail = (what: string): void => {
    diagnostics.push(hmiDiag(215, what, { file, line: 0, col: 0 }))
  }
  if (source !== undefined && inputHasChildren(source)) {
    fail('input must not contain children or text')
  }
  const walk = (node: VueNode): void => {
    if (node.type === 5) {
      dynamic.value = true
      return
    }
    if (node.type !== 1) return
    const tag = node.tag ?? ''
    const isInput = tag === 'input'
    if (tag === 'template' || (!SUPPORTED_TAGS.has(tag) && !isInput)) {
      fail(`tag <${tag}> is outside the dynamic HMI subset`)
    }
    if (isInput) dynamic.value = true
    const props = node.props ?? []
    const ifProps = props.filter(isIfProp)
    const forProps = props.filter(isForProp)
    const keyProps = props.filter(isKeyProp)

    if (ifProps.length > 1 || forProps.length > 1 || keyProps.length > 1) {
      fail(`duplicate directive on <${tag}>`)
    }
    if (ifProps.length > 0) dynamic.value = true
    if (forProps.length > 0) {
      dynamic.value = true
      const header = parseForHeader(forProps[0]!.exp?.content ?? '')
      if (!header) {
        fail(`malformed v-for on <${tag}> (expected '(item, index) in list' or 'item in list')`)
      } else if (keyProps.length === 0) {
        fail(`v-for on <${tag}> requires an explicit :key`)
      } else {
        const keyRaw = (keyProps[0]!.exp?.content ?? '').trim()
        if (!keyShapeOk(keyRaw, header.item)) {
          fail(`:key '${keyRaw}' on <${tag}> is malformed`)
        }
      }
    } else if (keyProps.length > 0) {
      fail(`:key on <${tag}> requires v-for on the same element`)
    }
    if (ifProps.length > 0 && forProps.length > 0) {
      fail(`v-if and v-for on the same element <${tag}> are not supported`)
    }

    if (isInput) {
      validateInputProps(props, fail)
    } else {
      const tapProps = props.filter((p) => p.type === 7 && p.name === 'on' && p.arg?.content === 'tap')
      const readyProps = props.filter((p) => p.type === 7 && p.name === 'on' && p.arg?.content === 'ready')
      const pointerProps = props.filter((p) => p.type === 7 && p.name === 'on' && p.arg?.content && (POINTER_EVENTS as readonly string[]).includes(p.arg.content))
      const otherOnProps = props.filter((p) => p.type === 7 && p.name === 'on' && p.arg?.content !== 'tap' && p.arg?.content !== 'ready' && !(p.arg?.content && (POINTER_EVENTS as readonly string[]).includes(p.arg.content)))
      let bindtapCount = 0
      for (const p of props) {
        if (p.type === 7) {
          if (isIfProp(p) || isForProp(p) || isKeyProp(p)) continue
          if (p.name === 'on' && (p.arg?.content === 'tap' || p.arg?.content === 'ready' || (p.arg?.content && (POINTER_EVENTS as readonly string[]).includes(p.arg.content)))) continue
          if (p.name === 'on') {
            fail(`event directive '${propRawName(p)}' is outside the dynamic tap subset`)
            continue
          }
          fail(`dynamic directive '${propRawName(p)}' is outside the dynamic HMI subset`)
        } else if (p.type === 6) {
          const name = p.name ?? ''
          const value = p.value?.content ?? ''
          if (name === 'class' || name === 'ol:requires') continue
          if (name === 'bindtap') {
            dynamic.value = true
            bindtapCount++
            if (!HANDLER_RE.test(value.trim())) {
              fail(`bindtap handler '${value.trim()}' must be a bare page method name`)
            }
            continue
          }
          if (name.startsWith('bindpointer')) {
            if (tag !== 'canvas') fail('pointer events are only allowed on <canvas>')
            dynamic.value = true
            if (!HANDLER_RE.test(value.trim())) fail(`${name} handler '${value.trim()}' must be a bare page method name`)
            continue
          }
          if (name === 'bindready') {
            if (tag !== 'canvas') fail('bindready is only allowed on <canvas>')
            dynamic.value = true
            if (!HANDLER_RE.test(value.trim())) fail(`bindready handler '${value.trim()}' must be a bare page method name`)
            continue
          }
          if (name === 'click' || name.startsWith('catch') || name.startsWith('bind') || name.startsWith('@') || name.startsWith('v-')) {
            fail(`event/dynamic attribute '${name}' is outside the dynamic tap subset`)
            continue
          }
          if (/\{\{/.test(value)) {
            fail(`dynamic attribute '${name}' is not supported`)
          }
        }
      }
      for (const p of otherOnProps) {
        fail(`event directive '${propRawName(p)}' is outside the dynamic tap subset`)
      }
      if (tapProps.length + bindtapCount > 1) {
        fail(`duplicate tap binding on <${tag}>`)
      }
      if (tapProps.length > 0) {
        for (const p of tapProps) validateEventProp(p, dynamic, fail)
      }
      if (pointerProps.length > 0) {
        if (tag !== 'canvas') fail('pointer events are only allowed on <canvas>')
        for (const p of pointerProps) {
          const raw = (p.exp?.content ?? '').trim()
          if (!HANDLER_RE.test(raw)) fail(`pointer handler '${raw}' must be a bare page method name`)
          dynamic.value = true
        }
      }
      if (readyProps.length > 0) {
        if (tag !== 'canvas') fail('@ready is only allowed on <canvas>')
        if (readyProps.length > 1) fail(`duplicate ready binding on <${tag}>`)
        for (const p of readyProps) {
          const raw = (p.exp?.content ?? '').trim()
          if (!HANDLER_RE.test(raw)) fail(`@ready handler '${raw}' must be a bare page method name`)
          dynamic.value = true
        }
      }
    }
    for (const child of node.children ?? []) walk(child)
  }
  const root = ast as VueRoot
  for (const child of root.children ?? []) walk(child)
  return { diagnostics, dynamic: dynamic.value }
}

function tagRole(tag: string): HmiRole | 'input' | 'canvas' | null {
  if (tag === 'view') return 'box'
  if (tag === 'text') return 'text'
  if (tag === 'button') return 'button'
  if (tag === 'input') return 'input'
  if (tag === 'canvas') return 'canvas'
  return null
}

function mappedTag(tag: string): string {
  if (tag === 'view') return 'div'
  if (tag === 'text') return 'span'
  if (tag === 'input') return 'input'
  if (tag === 'canvas') return 'canvas'
  return 'button'
}

function exprFromRaw(raw: string): ExprNode | null {
  const parsed = parseExpr(raw.trim())
  return parsed.ok ? parsed.node : null
}

/** Build the normalized dynamic template IR from the original Vue AST. */
export function buildDynamicTemplate(
  ast: unknown,
  resolveStyle: DynamicStyleResolver,
  tables: TableSet,
  file: string,
  diagnostics: Diag[],
): DynamicTemplateNode | null {
  const root = ast as VueRoot
  const elements = (root.children ?? []).filter((c) => c.type === 1)
  const stray = (root.children ?? []).some(
    (c) => c.type !== 1 && !(c.type === 2 && String(c.content ?? '').trim() === ''),
  )
  if (elements.length !== 1 || stray) {
    diagnostics.push(hmiDiag(216, 'HMI template requires exactly one static root element', { file, line: 0, col: 0 }))
    return null
  }
  let nextId = 1

  const build = (node: VueNode, isRoot: boolean): DynamicTemplateNode | null => {
    const tag = node.tag ?? ''
    const role = tagRole(tag)
    if (role === null) {
      diagnostics.push(hmiDiag(215, `tag <${tag}> is outside the dynamic HMI subset`, { file, line: 0, col: 0 }))
      return null
    }
    const props = node.props ?? []
    const isInput = tag === 'input'
    const isCanvas = tag === 'canvas'
    let classes: string[] = []
    let tap: string | undefined
    let ready: string | undefined
    const pointer: Record<string, string> = {}
    let ifRaw: string | undefined
    let forRaw: string | undefined
    let keyRaw: string | undefined
    const valueParts: DynamicTextPart[] = []
    let placeholderParts: DynamicTextPart[] | undefined
    const inputHandlers: Partial<Record<'input' | 'confirm' | 'focus' | 'blur', string>> = {}
    for (const p of props) {
      if (p.type === 6) {
        const name = p.name ?? ''
        const value = p.value?.content ?? ''
        if (name === 'ol:requires') continue
        if (name === 'class') {
          classes = classPrefix(value, tables).trim().split(/\s+/).filter((s) => s !== '')
          continue
        }
        if (isInput) {
          if (name === 'value' || name === 'placeholder') {
            const parsed = parseInputAttrParts(value)
            if (!parsed.ok) {
              diagnostics.push(hmiDiag(215, `invalid ${name} interpolation: ${parsed.reason}`, { file, line: 0, col: 0 }))
              return null
            }
            if (name === 'value') {
              valueParts.push(...parsed.parts)
            } else if (!(parsed.parts.every((part) => 'lit' in part) && parsed.parts.map((part) => ('lit' in part ? part.lit : '')).join('') === '')) {
              placeholderParts = parsed.parts
            }
            continue
          }
          if (name.startsWith('bind')) {
            const ev = name.slice(4)
            if (INPUT_EVENTS.has(ev)) {
              inputHandlers[ev as 'input' | 'confirm' | 'focus' | 'blur'] = value.trim()
              continue
            }
          }
        } else if (name === 'bindtap') {
          tap = value.trim()
          continue
        } else if (name.startsWith('bindpointer') && isCanvas) {
          const ev = name.slice(4)
          if ((POINTER_EVENTS as readonly string[]).indexOf(ev) < 0 || !HANDLER_RE.test(value.trim())) {
            diagnostics.push(hmiDiag(215, `invalid pointer binding '${name}'`, { file, line: 0, col: 0 }))
            return null
          }
          pointer[ev] = value.trim()
          continue
        } else if (name === 'bindready' && isCanvas) {
          if (ready !== undefined || !HANDLER_RE.test(value.trim())) {
            diagnostics.push(hmiDiag(215, `bindready handler '${value.trim()}' must be a bare page method name`, { file, line: 0, col: 0 }))
            return null
          }
          ready = value.trim()
          continue
        }
        diagnostics.push(hmiDiag(216, `attribute '${name}' is outside the static HMI subset`, { file, line: 0, col: 0 }))
        return null
      }
      if (p.type === 7) {
        if (isIfProp(p)) ifRaw = p.exp?.content ?? ''
        else if (isForProp(p)) forRaw = p.exp?.content ?? ''
        else if (isKeyProp(p)) keyRaw = p.exp?.content ?? ''
        else if (p.name === 'on' && p.arg?.content && INPUT_EVENTS.has(p.arg.content)) {
          if (!isInput) {
            diagnostics.push(hmiDiag(215, `event directive '${propRawName(p)}' is outside the input subset`, { file, line: 0, col: 0 }))
            return null
          }
          inputHandlers[p.arg.content as 'input' | 'confirm' | 'focus' | 'blur'] = (p.exp?.content ?? '').trim()
        } else if (isTapProp(p)) {
          if (isInput) {
            diagnostics.push(hmiDiag(215, '@tap is not supported on <input>', { file, line: 0, col: 0 }))
            return null
          }
          tap = (p.exp?.content ?? '').trim()
        } else if (p.name === 'on' && p.arg?.content && isCanvas && (POINTER_EVENTS as readonly string[]).indexOf(p.arg.content) >= 0) {
          const raw = (p.exp?.content ?? '').trim()
          if (!HANDLER_RE.test(raw)) { diagnostics.push(hmiDiag(215, `pointer handler '${raw}' must be a bare page method name`, { file, line: 0, col: 0 })); return null }
          pointer[p.arg.content] = raw
        } else if (p.name === 'on' && p.arg?.content === 'ready' && isCanvas) {
          const raw = (p.exp?.content ?? '').trim()
          if (ready !== undefined || !HANDLER_RE.test(raw)) {
            diagnostics.push(hmiDiag(215, `@ready handler '${raw}' must be a bare page method name`, { file, line: 0, col: 0 }))
            return null
          }
          ready = raw
        }
      }
    }
    const resolved = resolveStyle(mappedTag(tag), classes)
    for (const d of resolved.diagnostics) {
      diagnostics.push({ ...d, loc: { file, line: d.loc?.line ?? 0, col: d.loc?.col ?? 0 } })
    }
    if (resolved.diagnostics.length > 0) return null
    const css = resolved.style
    const width = isRoot ? (css.width ?? HMI_VIEWPORT.width) : css.width
    const height = isRoot ? (css.height ?? HMI_VIEWPORT.height) : css.height
    if (width === undefined || height === undefined) {
      diagnostics.push(
        hmiDiag(217, `element <${tag} class="${classes.join(' ')}"> needs explicit width/height`, { file, line: 0, col: 0 }),
      )
      return null
    }
    if (isCanvas) {
      if (typeof width !== 'number' || typeof height !== 'number' || !Number.isInteger(width) || !Number.isInteger(height) || width <= 0 || height <= 0) {
        diagnostics.push(hmiDiag(216, 'canvas width/height must resolve to integer px', { file, line: 0, col: 0 }))
        return null
      }
    }
    if (css.stroke !== undefined && css.strokeWidth !== undefined) {
      if (css.strokeWidth <= 0) {
        diagnostics.push(
          hmiDiag(219, `border width ${css.strokeWidth} exceeds min(${width},${height})`, { file, line: 0, col: 0 }),
        )
        return null
      }
      if (typeof width === 'number' && typeof height === 'number' && css.strokeWidth > Math.min(width, height)) {
        diagnostics.push(
          hmiDiag(219, `border width ${css.strokeWidth} exceeds min(${width},${height})`, { file, line: 0, col: 0 }),
        )
        return null
      }
    }
    const style: DynamicStyle = {
      width,
      height,
      flexDirection: css.flexDirection,
      ...(css.flexGrow !== undefined ? { flexGrow: css.flexGrow } : {}),
      ...(css.display !== undefined ? { display: css.display } : {}),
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
    const media: DynamicMediaStyle[] = (resolved.media ?? []).map(({ condition, style: partial }) => {
      const styleOut: Partial<DynamicStyle> = {}
      if (partial.width !== undefined) styleOut.width = partial.width
      if (partial.height !== undefined) styleOut.height = partial.height
      if (partial.flexDirection !== undefined) styleOut.flexDirection = partial.flexDirection
      if (partial.flexGrow !== undefined) styleOut.flexGrow = partial.flexGrow
      if (partial.display !== undefined) styleOut.display = partial.display
      if (partial.padding !== undefined) styleOut.padding = partial.padding
      if (partial.gap !== undefined) styleOut.gap = partial.gap
      if (partial.fill !== undefined) styleOut.fill = partial.fill
      if (partial.stroke !== undefined) styleOut.stroke = partial.stroke
      if (partial.strokeWidth !== undefined) styleOut.strokeWidth = partial.strokeWidth
      if (partial.radius !== undefined) styleOut.radius = partial.radius
      if (partial.textColor !== undefined) styleOut.textColor = partial.textColor
      if (partial.fontSize !== undefined) styleOut.fontSize = partial.fontSize
      if (partial.lineHeightMilli !== undefined) styleOut.lineHeightMilli = partial.lineHeightMilli
      if (partial.letterSpacingMilli !== undefined) styleOut.letterSpacingMilli = partial.letterSpacingMilli
      if (partial.fontWeight !== undefined) styleOut.fontWeight = partial.fontWeight
      return { condition, style: styleOut }
    })
    const id = nextId++
    let ifExpr: ExprNode | undefined
    if (ifRaw !== undefined) {
      const parsed = exprFromRaw(ifRaw)
      if (parsed === null) {
        diagnostics.push(diag(209, 'invalid v-if expression', 'check the template expression whitelist', { file, line: 0, col: 0 }))
        return null
      }
      ifExpr = parsed
    }
    let loop: DynamicTemplateNode['loop']
    if (forRaw !== undefined) {
      const header = parseForHeader(forRaw)
      if (!header) {
        diagnostics.push(hmiDiag(215, `malformed v-for on <${tag}>`, { file, line: 0, col: 0 }))
        return null
      }
      const list = exprFromRaw(header.listRaw)
      if (list === null) {
        diagnostics.push(diag(209, 'invalid v-for list expression', 'check the template expression whitelist', { file, line: 0, col: 0 }))
        return null
      }
      const key = exprFromRaw(keyRaw ?? '')
      if (key === null) {
        diagnostics.push(hmiDiag(215, `malformed :key on <${tag}>`, { file, line: 0, col: 0 }))
        return null
      }
      loop = { list, item: header.item, index: header.index, key }
    }
    const textParts: DynamicTextPart[] = []
    const children: DynamicTemplateNode[] = []
    if (isInput && (node.children ?? []).length > 0) {
      diagnostics.push(hmiDiag(215, 'input must not contain children or text', { file, line: 0, col: 0 }))
      return null
    }
    if (isCanvas && (node.children ?? []).length > 0) {
      diagnostics.push(hmiDiag(215, 'canvas must not contain children or text', { file, line: 0, col: 0 }))
      return null
    }
    for (const child of node.children ?? []) {
      if (child.type === 2) {
        textParts.push({ lit: String(child.content ?? '') })
      } else if (child.type === 5) {
        const raw = String((child.content as { content?: string } | undefined)?.content ?? '').trim()
        const expr = exprFromRaw(raw)
        if (expr === null) {
          diagnostics.push(diag(209, 'invalid interpolation expression', 'check the template expression whitelist', { file, line: 0, col: 0 }))
          return null
        }
        textParts.push({ expr })
      } else if (child.type === 1) {
        const built = build(child, false)
        if (built === null) return null
        children.push(built)
      }
    }
    const literalBytes = textParts.reduce(
      (sum, part) => sum + ('lit' in part ? Buffer.byteLength(part.lit, 'utf8') : 0),
      0,
    )
    const hasNul = textParts.some((part) => 'lit' in part && part.lit.includes('\0'))
    if (hasNul || literalBytes > HMI_MAX_TEXT_BYTES) {
      diagnostics.push(
        hmiDiag(218, `text must be 1..1024 UTF-8 bytes without NUL`, { file, line: 0, col: 0 }),
      )
      return null
    }
    let text: DynamicTextPart[] | undefined
    if (textParts.length > 0) {
      const staticOnly = textParts.every((part) => 'lit' in part)
      if (staticOnly) {
        const joined = textParts.map((part) => ('lit' in part ? part.lit : '')).join('').trim()
        if (joined !== '') {
          const bytes = Buffer.byteLength(joined, 'utf8')
          if (joined.includes('\0') || bytes > HMI_MAX_TEXT_BYTES) {
            diagnostics.push(
              hmiDiag(218, `text '${joined.slice(0, 24)}' must be 1..1024 UTF-8 bytes without NUL`, { file, line: 0, col: 0 }),
            )
            return null
          }
          text = [{ lit: joined }]
        }
      } else {
        text = textParts
      }
    }
    let inputMeta: DynamicInputTemplate | undefined
    if (isInput) {
      const inputHandler = inputHandlers.input
      if (inputHandler === undefined) {
        diagnostics.push(hmiDiag(215, 'input requires a bare @input or bindinput handler', { file, line: 0, col: 0 }))
        return null
      }
      inputMeta = {
        value: valueParts,
        ...(placeholderParts !== undefined ? { placeholder: placeholderParts } : {}),
        input: inputHandler,
        ...(inputHandlers.confirm !== undefined ? { confirm: inputHandlers.confirm } : {}),
        ...(inputHandlers.focus !== undefined ? { focus: inputHandlers.focus } : {}),
        ...(inputHandlers.blur !== undefined ? { blur: inputHandlers.blur } : {}),
      }
    }
    return {
      id,
      role,
      style,
      ...(tap !== undefined ? { tap } : {}),
      ...(ready !== undefined ? { ready } : {}),
      ...(Object.keys(pointer).length > 0 ? { pointer } : {}),
      ...(ifExpr !== undefined ? { ifExpr } : {}),
      ...(loop !== undefined ? { loop } : {}),
      ...(text !== undefined ? { text } : {}),
      ...(inputMeta !== undefined ? { input: inputMeta } : {}),
      ...(media.length > 0 ? { media } : {}),
      children,
    }
  }
  return build(elements[0]!, true)
}

type LoopBinding = { item: string; itemVar: string; index: string; indexVar: string }

function emitExpr(node: ExprNode, scopes: readonly LoopBinding[]): string {
  switch (node.nt) {
    case 'path': {
      const first = node.parts[0]!
      let rootVar = '__state'
      let rest = node.parts
      for (let i = scopes.length - 1; i >= 0; i--) {
        const scope = scopes[i]!
        if (scope.item === first) {
          rootVar = scope.itemVar
          rest = node.parts.slice(1)
          break
        }
        if (scope.index === first) {
          rootVar = scope.indexVar
          rest = node.parts.slice(1)
          break
        }
      }
      return `__get(${rootVar}, ${JSON.stringify(rest)})`
    }
    case 'lit':
      if (node.lit === 'string') return JSON.stringify(node.text)
      if (node.lit === 'number') return `Number(${JSON.stringify(node.text)})`
      if (node.lit === 'boolean') return node.text === 'true' ? 'true' : 'false'
      return 'null'
    case 'bin':
    case 'log':
      return `(${emitExpr(node.l, scopes)} ${node.op} ${emitExpr(node.r, scopes)})`
    case 'un':
      return `(${node.op}${emitExpr(node.e, scopes)})`
    case 'cond':
      return `(${emitExpr(node.test, scopes)} ? ${emitExpr(node.yes, scopes)} : ${emitExpr(node.no, scopes)})`
  }
}

function emitKeyExpr(node: ExprNode, binding: LoopBinding): string {
  if (node.nt === 'lit' && node.lit === 'string') return JSON.stringify(node.text)
  if (node.nt === 'path') {
    const parts = node.parts
    if (parts.length === 1) {
      if (parts[0] === binding.index) return binding.indexVar
      if (parts[0] === binding.item) return binding.itemVar
      return `__get(${binding.itemVar}, ${JSON.stringify([parts[0]])})`
    }
    if (parts.length === 2 && parts[0] === binding.item) {
      return `__get(${binding.itemVar}, ${JSON.stringify([parts[1]])})`
    }
  }
  throw new Error('unsupported :key expression')
}

function emitTextExpr(parts: readonly DynamicTextPart[], scopes: readonly LoopBinding[]): string {
  const pieces = parts.map((part) => ('lit' in part ? JSON.stringify(part.lit) : `__str(${emitExpr(part.expr, scopes)})`))
  if (pieces.length === 0) return '""'
  return pieces.length === 1 ? pieces[0]! : pieces.join(' + ')
}

/** Emit the deterministic __omniletRender function appended to the page script. */
export function emitDynamicRenderJs(root: DynamicTemplateNode): string {
  const lines: string[] = []
  let seq = 0
  const fresh = (prefix: string): string => `__${prefix}${seq++}`
  const indent = (depth: number): string => '  '.repeat(depth)
  lines.push('globalThis.__omniletRender = function (stateJson, viewport) {')
  lines.push('  var __vp = (viewport && typeof viewport.width === "number" && typeof viewport.height === "number") ? viewport : {"width":1024,"height":712};')
  lines.push('  var __state = JSON.parse(stateJson);')
  lines.push('  function __mediaOk(c) {')
  lines.push('    if (c.minWidth !== undefined && __vp.width < c.minWidth) { return false; }')
  lines.push('    if (c.maxWidth !== undefined && __vp.width > c.maxWidth) { return false; }')
  lines.push('    if (c.minHeight !== undefined && __vp.height < c.minHeight) { return false; }')
  lines.push('    if (c.maxHeight !== undefined && __vp.height > c.maxHeight) { return false; }')
  lines.push('    return true;')
  lines.push('  }')
  lines.push('  function __resolveStyle(base, media) {')
  lines.push('    var out = {};')
  lines.push('    for (var k in base) { out[k] = base[k]; }')
  lines.push('    for (var i = 0; i < media.length; i++) {')
  lines.push('      if (__mediaOk(media[i].condition)) {')
  lines.push('        for (var m in media[i].style) { out[m] = media[i].style[m]; }')
  lines.push('      }')
  lines.push('    }')
  lines.push('    return out;')
  lines.push('  }')
  lines.push('  function __str(v) { return v === undefined || v === null ? "" : String(v); }')
  lines.push('  function __get(v, parts) {')
  lines.push('    for (var i = 0; i < parts.length; i++) {')
  lines.push('      if (v === null || v === undefined) { return undefined; }')
  lines.push('      v = v[parts[i]];')
  lines.push('    }')
  lines.push('    return v;')
  lines.push('  }')
  lines.push('  function __enc(k) {')
  lines.push('    return String(k).replace(/%/g, "%25").replace(/\\//g, "%2F").replace(/:/g, "%3A");')
  lines.push('  }')
  lines.push('  function __key(v, used) {')
  lines.push('    if (v === undefined || v === null) { throw new Error("empty v-for key"); }')
  lines.push('    var k = String(v);')
  lines.push('    if (k === "") { throw new Error("empty v-for key"); }')
  lines.push('    if (used[k] === true) { throw new Error("duplicate v-for key: " + k); }')
  lines.push('    used[k] = true;')
  lines.push('    return k;')
  lines.push('  }')
  lines.push('  var __roots = [];')
  lines.push('')

  const emitNode = (
    node: DynamicTemplateNode,
    parentVar: string,
    loopPrefix: string,
    scopes: readonly LoopBinding[],
    depth: number,
  ): void => {
    const pad = indent(depth)
    if (node.loop !== undefined) {
      const listVar = fresh('list')
      const usedVar = fresh('used')
      const idxVar = fresh('j')
      const itemVar = fresh('item')
      const indexVar = fresh('idx')
      const keyVar = fresh('key')
      const binding: LoopBinding = {
        item: node.loop.item,
        itemVar,
        index: node.loop.index,
        indexVar,
      }
      lines.push(`${pad}var ${listVar} = ${emitExpr(node.loop.list, scopes)};`)
      lines.push(`${pad}if (!Array.isArray(${listVar})) { ${listVar} = []; }`)
      lines.push(`${pad}var ${usedVar} = Object.create(null);`)
      lines.push(`${pad}for (var ${idxVar} = 0; ${idxVar} < ${listVar}.length; ${idxVar}++) {`)
      const innerPad = indent(depth + 1)
      lines.push(`${innerPad}var ${itemVar} = ${listVar}[${idxVar}];`)
      lines.push(`${innerPad}var ${indexVar} = ${idxVar};`)
      const innerScopes = [...scopes, binding]
      lines.push(`${innerPad}var ${keyVar} = __key(${emitKeyExpr(node.loop.key, binding)}, ${usedVar});`)
      const nextPrefix =
        loopPrefix === ''
          ? `("/" + __enc(${keyVar}))`
          : `((${loopPrefix}) + "/" + __enc(${keyVar}))`
      emitNodeBody(node, parentVar, nextPrefix, innerScopes, depth + 1)
      lines.push(`${pad}}`)
      return
    }
    if (node.ifExpr !== undefined) {
      lines.push(`${pad}if (${emitExpr(node.ifExpr, scopes)}) {`)
      emitNodeBody(node, parentVar, loopPrefix, scopes, depth + 1)
      lines.push(`${pad}}`)
      return
    }
    emitNodeBody(node, parentVar, loopPrefix, scopes, depth)
  }

  const emitNodeBody = (
    node: DynamicTemplateNode,
    parentVar: string,
    loopPrefix: string,
    scopes: readonly LoopBinding[],
    depth: number,
  ): void => {
    const pad = indent(depth)
    const nodeVar = fresh('node')
    const styleVar = fresh('style')
    const uidExpr = loopPrefix === '' ? JSON.stringify(String(node.id)) : `${JSON.stringify(String(node.id))} + ${loopPrefix}`
    lines.push(
      `${pad}var ${styleVar} = __resolveStyle(${JSON.stringify(node.style)}, ${JSON.stringify(node.media ?? [])});`,
    )
    lines.push(`${pad}var ${nodeVar} = { uid: ${uidExpr}, role: ${JSON.stringify(node.role)}, style: ${styleVar} };`)
    if (node.ready !== undefined) {
      lines.push(`${pad}if (typeof globalThis.__omniletCanvasFor === 'function') { ${nodeVar}.canvas = globalThis.__omniletCanvasFor(${uidExpr}, ${JSON.stringify(node.ready)}, ${styleVar}.width, ${styleVar}.height); }`)
    }
    if (node.pointer !== undefined) {
      lines.push(`${pad}${nodeVar}.pointer = ${JSON.stringify(node.pointer)};`)
    }
    if (node.tap !== undefined) {
      lines.push(`${pad}${nodeVar}.tap = ${JSON.stringify(node.tap)};`)
    }
    if (node.text !== undefined) {
      const textVar = fresh('text')
      lines.push(`${pad}var ${textVar} = (${emitTextExpr(node.text, scopes)}).trim();`)
      lines.push(`${pad}if (${textVar} !== "") { ${nodeVar}.text = ${textVar}; }`)
    }
    if (node.input !== undefined) {
      const inputVar = fresh('input')
      lines.push(`${pad}var ${inputVar} = {};`)
      lines.push(`${pad}${inputVar}.value = ${emitTextExpr(node.input.value, scopes)};`)
      if (node.input.placeholder !== undefined) {
        const phParts = node.input.placeholder
        if (phParts.every((part) => 'lit' in part)) {
          const joined = phParts.map((part) => ('lit' in part ? part.lit : '')).join('')
          if (joined !== '') lines.push(`${pad}${inputVar}.placeholder = ${JSON.stringify(joined)};`)
        } else {
          const phVar = fresh('ph')
          lines.push(`${pad}var ${phVar} = ${emitTextExpr(phParts, scopes)};`)
          lines.push(`${pad}if (${phVar} !== "") { ${inputVar}.placeholder = ${phVar}; }`)
        }
      }
      lines.push(`${pad}${inputVar}.input = ${JSON.stringify(node.input.input)};`)
      if (node.input.confirm !== undefined) lines.push(`${pad}${inputVar}.confirm = ${JSON.stringify(node.input.confirm)};`)
      if (node.input.focus !== undefined) lines.push(`${pad}${inputVar}.focus = ${JSON.stringify(node.input.focus)};`)
      if (node.input.blur !== undefined) lines.push(`${pad}${inputVar}.blur = ${JSON.stringify(node.input.blur)};`)
      lines.push(`${pad}${nodeVar}.input = ${inputVar};`)
    }
    lines.push(`${pad}${nodeVar}.children = [];`)
    for (const child of node.children) {
      emitNode(child, `${nodeVar}.children`, loopPrefix, scopes, depth)
    }
    lines.push(`${pad}${parentVar}.push(${nodeVar});`)
  }

  emitNode(root, '__roots', '', [], 1)
  lines.push('  return JSON.stringify(__roots.length === 1 ? __roots[0] : null);')
  lines.push('}')
  return `${lines.join('\n')}\n`
}
