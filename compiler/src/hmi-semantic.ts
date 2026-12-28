// Track H D2 Task 4: static scene semantic snapshots shared by the web and HMI
// parity suite. Compares roles, nesting, text, and supported static style fields
// (fill/stroke/color/fontSize); geometry is verified separately by the layout
// oracle, and browser runtime behavior/events are explicitly out of scope.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { buildTemplateAst } from './ir'
import { parseHmiCss, resolveHmiStyle } from './codegen/hmi'
import { loadTables } from './tables'
import { webTables } from '../rules/web'

export type SemStyle = { fill?: string; stroke?: string; color?: string; fontSize?: number }

export type SemNode = {
  role: 'box' | 'text' | 'button'
  text?: string
  style?: SemStyle
  children: SemNode[]
}

const ROLE_NAMES = ['box', 'text', 'button'] as const

function isAllowedFontId(raw: Buffer): boolean {
  if (raw.length === 0 || raw.length > 64) return false
  return raw.every(
    (b) =>
      (b >= 0x30 && b <= 0x39) ||
      (b >= 0x41 && b <= 0x5a) ||
      (b >= 0x61 && b <= 0x7a) ||
      b === 0x2e ||
      b === 0x5f ||
      b === 0x2d,
  )
}

function rgbaToHex(r: number, g: number, b: number, a: number): string {
  if (a !== 255) throw new Error(`semantic snapshot requires opaque colors (alpha=${a})`)
  const hex = (n: number): string => n.toString(16).padStart(2, '0')
  return `#${hex(r)}${hex(g)}${hex(b)}`
}

function styleOrOmit(style: SemStyle): SemStyle | undefined {
  return Object.keys(style).length > 0 ? style : undefined
}

export function extractTemplateBlocks(html: string): Map<string, string> {
  const blocks = new Map<string, string>()
  const re = /<script\s+type="text\/omnilet-template"\s+data-page="([^"]*)">([\s\S]*?)<\/script>/g
  let match: RegExpExecArray | null
  while ((match = re.exec(html)) !== null) {
    blocks.set(match[1]!, match[2]!)
  }
  return blocks
}

type VueNode = {
  type: number
  tag?: string
  props?: { type: number; name?: string; value?: { content?: string } }[]
  children?: VueNode[]
  content?: unknown
}

function attrValue(node: VueNode, name: string): string | null {
  for (const prop of node.props ?? []) {
    if (prop.type === 6 && prop.name === name) return prop.value?.content ?? ''
  }
  return null
}

function webElement(
  node: VueNode,
  rules: ReturnType<typeof parseHmiCss>['rules'],
  file: string,
): SemNode {
  const tag = node.tag ?? ''
  const role = tag === 'div' ? 'box' : tag === 'span' ? 'text' : tag === 'button' ? 'button' : null
  if (role === null) throw new Error(`snapshotWebPackage: unsupported tag <${tag}> in ${file}`)
  const classAttr = attrValue(node, 'class') ?? ''
  const classes = classAttr.trim().split(/\s+/).filter((s) => s !== '')
  const resolved = resolveHmiStyle(rules, { tag, classes })
  if (resolved.diagnostics.length > 0) {
    throw new Error(`snapshotWebPackage: ${resolved.diagnostics[0]!.message}`)
  }
  const css = resolved.style
  const style: SemStyle = {}
  if (css.fill !== undefined) style.fill = css.fill
  if (css.stroke !== undefined) style.stroke = css.stroke
  const children: SemNode[] = []
  const textParts: string[] = []
  for (const child of node.children ?? []) {
    if (child.type === 2) {
      textParts.push(String(child.content ?? ''))
    } else if (child.type === 1) {
      children.push(webElement(child, rules, file))
    } else if (child.type === 5) {
      throw new Error(`snapshotWebPackage: unexpected interpolation in ${file}`)
    }
  }
  const text = textParts.join('').trim()
  if (text !== '') {
    children.unshift({
      role: 'text',
      text,
      style: { color: css.textColor ?? '#000000', fontSize: css.fontSize ?? 16 },
      children: [],
    })
  }
  const own = styleOrOmit(style)
  return { role, ...(own ? { style: own } : {}), children }
}

/** Map web-emitted inset border shadows back to the shared HMI border shorthand. */
export function restoreHmiBorderShorthand(cssText: string | null): string | null {
  if (cssText === null) return null
  return cssText.replace(
    /box-shadow:\s*inset 0 0 0 (\d+)px (#[0-9a-fA-F]{3}|#[0-9a-fA-F]{6})/g,
    'border: $1px solid $2',
  )
}

export function snapshotWebPackage(pkgDir: string): SemNode[] {
  const html = readFileSync(join(pkgDir, 'index.html'), 'utf8')
  const blocks = extractTemplateBlocks(html)
  if (blocks.size === 0) throw new Error('snapshotWebPackage: no text/omnilet-template blocks found')
  const tables = loadTables(webTables)
  const roots: SemNode[] = []
  for (const [page, content] of blocks) {
    const file = `${page}.html`
    const ast = buildTemplateAst(content, file)
    if (ast.diagnostics.length > 0) {
      throw new Error(`snapshotWebPackage: template parse failed for ${file}: ${ast.diagnostics[0]!.message}`)
    }
    let cssText: string | null = null
    try {
      cssText = readFileSync(join(pkgDir, `${page}.css`), 'utf8')
    } catch {
      cssText = null
    }
    const hmiCssText = restoreHmiBorderShorthand(cssText)
    const css = parseHmiCss(hmiCssText, `${page}.css`, tables)
    if (css.diagnostics.length > 0) {
      throw new Error(`snapshotWebPackage: ${css.diagnostics[0]!.message}`)
    }
    const root = ast.ast as unknown as VueNode
    for (const child of root.children ?? []) {
      if (child.type === 1) roots.push(webElement(child, css.rules, file))
    }
  }
  return roots
}

export function snapshotHmiBinary(bytes: Buffer): SemNode[] {
  if (bytes.length < 18) throw new Error('snapshotHmiBinary: truncated header')
  if (bytes.subarray(0, 4).toString('ascii') !== 'OMDL') throw new Error('snapshotHmiBinary: bad magic')
  const version = bytes.readUInt16LE(4)
  if (version !== 2 && version !== 3) {
    throw new Error(`snapshotHmiBinary: expected version 2 or 3, got ${version}`)
  }
  const width = bytes.readUInt32LE(6)
  const height = bytes.readUInt32LE(10)
  if (width === 0 || height === 0) throw new Error('snapshotHmiBinary: invalid dimensions')
  const count = bytes.readUInt32LE(14)
  let cursor = 18
  const take = (n: number): Buffer => {
    if (cursor + n > bytes.length) throw new Error('snapshotHmiBinary: truncated op payload')
    const out = bytes.subarray(cursor, cursor + n)
    cursor += n
    return out
  }
  const u8 = (): number => take(1)[0]!
  const u32 = (): number => take(4).readUInt32LE(0)
  const f32 = (): number => take(4).readFloatLE(0)
  const skipRect = (): void => {
    take(16)
  }
  const readColor = (): string => {
    const raw = take(4)
    return rgbaToHex(raw[0]!, raw[1]!, raw[2]!, raw[3]!)
  }

  const roots: SemNode[] = []
  const stack: { node: SemNode; style: SemStyle }[] = []
  const ensureStyle = (entry: { node: SemNode; style: SemStyle }): SemStyle => {
    entry.node.style = entry.style
    return entry.style
  }

  for (let i = 0; i < count; i++) {
    const tag = u8()
    switch (tag) {
      case 1: {
        const color = take(4)
        if (color[3] !== 255) throw new Error('snapshotHmiBinary: non-opaque clear color')
        break
      }
      case 2: {
        skipRect()
        const fill = readColor()
        const top = stack[stack.length - 1]
        if (!top) throw new Error('snapshotHmiBinary: orphan FillRect')
        ensureStyle(top).fill = fill
        break
      }
      case 3: {
        skipRect()
        f32()
        const stroke = readColor()
        const top = stack[stack.length - 1]
        if (!top) throw new Error('snapshotHmiBinary: orphan StrokeRect')
        ensureStyle(top).stroke = stroke
        break
      }
      case 4:
        skipRect()
        break
      case 5:
        break
      case 6: {
        const id = u32()
        if (id === 0) throw new Error('snapshotHmiBinary: zero node id')
        const roleByte = u8()
        const role = ROLE_NAMES[roleByte]
        if (!role) throw new Error(`snapshotHmiBinary: invalid role ${roleByte}`)
        const node: SemNode = { role, children: [] }
        const parent = stack[stack.length - 1]
        if (parent) parent.node.children.push(node)
        else roots.push(node)
        stack.push({ node, style: {} })
        break
      }
      case 7: {
        const top = stack.pop()
        if (!top) throw new Error('snapshotHmiBinary: unbalanced PopNode')
        const style = styleOrOmit(top.style)
        if (style) top.node.style = style
        else delete top.node.style
        break
      }
      case 8: {
        skipRect()
        const color = readColor()
        const fontSize = f32()
        const len = u32()
        if (len === 0 || len > 256) throw new Error('snapshotHmiBinary: invalid DrawText length')
        const raw = take(len)
        if (!raw.every((b) => b >= 0x20 && b <= 0x7e)) {
          throw new Error('snapshotHmiBinary: non-printable DrawText bytes')
        }
        const top = stack[stack.length - 1]
        if (!top) throw new Error('snapshotHmiBinary: orphan DrawText')
        top.node.text = raw.toString('ascii')
        const style = ensureStyle(top)
        style.color = color
        style.fontSize = fontSize
        break
      }
      case 9: {
        if (version !== 3) throw new Error('snapshotHmiBinary: DrawTextV3 requires version 3')
        skipRect()
        const color = readColor()
        const fontSize = f32()
        const fontLen = u32()
        if (fontLen === 0 || fontLen > 64) {
          throw new Error('snapshotHmiBinary: invalid font id length')
        }
        const fontRaw = take(fontLen)
        if (!isAllowedFontId(fontRaw)) throw new Error('snapshotHmiBinary: invalid font id')
        const len = u32()
        if (len === 0 || len > 1024) throw new Error('snapshotHmiBinary: invalid text length')
        const raw = take(len)
        if (raw.includes(0)) throw new Error('snapshotHmiBinary: invalid text contains NUL')
        let text: string
        try {
          text = new TextDecoder('utf-8', { fatal: true }).decode(raw)
        } catch {
          throw new Error('snapshotHmiBinary: invalid text UTF-8')
        }
        const top = stack[stack.length - 1]
        if (!top) throw new Error('snapshotHmiBinary: orphan DrawTextV3')
        top.node.text = text
        const style = ensureStyle(top)
        style.color = color
        style.fontSize = fontSize
        break
      }
      default:
        throw new Error(`snapshotHmiBinary: unknown op tag ${tag}`)
    }
  }
  if (cursor !== bytes.length) throw new Error('snapshotHmiBinary: trailing bytes')
  if (stack.length !== 0) throw new Error('snapshotHmiBinary: unbalanced node scopes')
  return roots
}
