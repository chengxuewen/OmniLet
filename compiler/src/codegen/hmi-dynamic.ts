// Track H D5 Task 1: dynamic HMI template subset validation and page render JS emission.
// Accepts interpolation, v-if, v-for with mandatory :key, and @tap/bindtap bare methods;
// unsupported dynamic syntax fails closed with diagnostic 215.
import { diag, hmiDiag } from '../diag'
import { parseExpr, type ExprNode } from '../expr'
import { classPrefix } from '../rewrite'
import { HMI_MAX_TEXT_BYTES } from './displaylist'
import { HMI_VIEWPORT, type HmiDirection, type HmiRole } from './hmi-layout'
import type { ResolvedHmiStyle } from './hmi'
import type { TableSet } from '../tables'
import type { Diag } from '../types'

const HANDLER_RE = /^[A-Za-z_$][\w$]*$/
const FOR_HEADER_RE = /^\(?\s*([A-Za-z_$][\w$]*)\s*(?:,\s*([A-Za-z_$][\w$]*)\s*)?\)?\s+in\s+([\s\S]+)$/
const SUPPORTED_TAGS = new Set(['view', 'text', 'button'])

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

export type DynamicTemplateNode = {
  id: number
  role: HmiRole
  style: DynamicStyle
  tap?: string
  ifExpr?: ExprNode
  loop?: { list: ExprNode; item: string; index: string; key: ExprNode }
  text?: DynamicTextPart[]
  children: DynamicTemplateNode[]
}

export type DynamicStyle = {
  width: number
  height: number
  flexDirection: HmiDirection
  padding: number
  gap: number
  fill?: string
  stroke?: string
  strokeWidth?: number
  textColor?: string
  fontSize?: number
}

export type DynamicStyleResolver = (
  tag: string,
  classes: readonly string[],
) => { style: ResolvedHmiStyle; diagnostics: Diag[] }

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

/** Structural HMI template gate shared by static and dynamic pages. */
export function validateHmiTemplate(ast: unknown, file: string): { diagnostics: Diag[]; dynamic: boolean } {
  const diagnostics: Diag[] = []
  const dynamic = { value: false }
  const fail = (what: string): void => {
    diagnostics.push(hmiDiag(215, what, { file, line: 0, col: 0 }))
  }
  const walk = (node: VueNode): void => {
    if (node.type === 5) {
      dynamic.value = true
      return
    }
    if (node.type !== 1) return
    const tag = node.tag ?? ''
    if (tag === 'template' || !SUPPORTED_TAGS.has(tag)) {
      fail(`tag <${tag}> is outside the dynamic HMI subset`)
    }
    const props = node.props ?? []
    const ifProps = props.filter(isIfProp)
    const forProps = props.filter(isForProp)
    const keyProps = props.filter(isKeyProp)
    const tapProps = props.filter((p) => p.type === 7 && p.name === 'on' && p.arg?.content === 'tap')
    const otherOnProps = props.filter((p) => p.type === 7 && p.name === 'on' && p.arg?.content !== 'tap')
    let bindtapCount = 0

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

    for (const p of props) {
      if (p.type === 7) {
        if (isIfProp(p) || isForProp(p) || isKeyProp(p)) continue
        if (p.name === 'on' && p.arg?.content === 'tap') continue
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
    for (const child of node.children ?? []) walk(child)
  }
  const root = ast as VueRoot
  for (const child of root.children ?? []) walk(child)
  return { diagnostics, dynamic: dynamic.value }
}

function tagRole(tag: string): HmiRole | null {
  if (tag === 'view') return 'box'
  if (tag === 'text') return 'text'
  if (tag === 'button') return 'button'
  return null
}

function mappedTag(tag: string): string {
  if (tag === 'view') return 'div'
  if (tag === 'text') return 'span'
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
    let classes: string[] = []
    let tap: string | undefined
    let ifRaw: string | undefined
    let forRaw: string | undefined
    let keyRaw: string | undefined
    for (const p of props) {
      if (p.type === 6) {
        const name = p.name ?? ''
        const value = p.value?.content ?? ''
        if (name === 'ol:requires') continue
        if (name === 'class') {
          classes = classPrefix(value, tables).trim().split(/\s+/).filter((s) => s !== '')
          continue
        }
        if (name === 'bindtap') {
          tap = value.trim()
          continue
        }
        diagnostics.push(hmiDiag(216, `attribute '${name}' is outside the static HMI subset`, { file, line: 0, col: 0 }))
        return null
      }
      if (p.type === 7) {
        if (isIfProp(p)) ifRaw = p.exp?.content ?? ''
        else if (isForProp(p)) forRaw = p.exp?.content ?? ''
        else if (isKeyProp(p)) keyRaw = p.exp?.content ?? ''
        else if (isTapProp(p)) tap = (p.exp?.content ?? '').trim()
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
    if (css.stroke !== undefined && css.strokeWidth !== undefined) {
      if (css.strokeWidth <= 0 || css.strokeWidth > Math.min(width, height)) {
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
      padding: css.padding,
      gap: css.gap,
      ...(css.fill !== undefined ? { fill: css.fill } : {}),
      ...(css.stroke !== undefined ? { stroke: css.stroke } : {}),
      ...(css.strokeWidth !== undefined ? { strokeWidth: css.strokeWidth } : {}),
      ...(css.textColor !== undefined ? { textColor: css.textColor } : {}),
      ...(css.fontSize !== undefined ? { fontSize: css.fontSize } : {}),
    }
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
    return {
      id,
      role,
      style,
      ...(tap !== undefined ? { tap } : {}),
      ...(ifExpr !== undefined ? { ifExpr } : {}),
      ...(loop !== undefined ? { loop } : {}),
      ...(text !== undefined ? { text } : {}),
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
  lines.push('globalThis.__omniletRender = function (stateJson) {')
  lines.push('  var __state = JSON.parse(stateJson);')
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
    const uidExpr = loopPrefix === '' ? JSON.stringify(String(node.id)) : `${JSON.stringify(String(node.id))} + ${loopPrefix}`
    lines.push(`${pad}var ${nodeVar} = { uid: ${uidExpr}, role: ${JSON.stringify(node.role)}, style: ${JSON.stringify(node.style)} };`)
    if (node.tap !== undefined) {
      lines.push(`${pad}${nodeVar}.tap = ${JSON.stringify(node.tap)};`)
    }
    if (node.text !== undefined) {
      const textVar = fresh('text')
      lines.push(`${pad}var ${textVar} = (${emitTextExpr(node.text, scopes)}).trim();`)
      lines.push(`${pad}if (${textVar} !== "") { ${nodeVar}.text = ${textVar}; }`)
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
