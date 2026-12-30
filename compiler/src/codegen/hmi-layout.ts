// Track H D2 Task 3: deterministic integer-pixel TS layout mirroring D1
// omnilet-hmi-render::layout on the fixed-box non-overflow subset. Produces
// pre-order DisplayList v2 ops (ids 1..n) and hit rects; rejects fractional
// lengths, missing/invalid sizes, overflow, and bad strokes with 219.
import { hmiDiag } from '../diag'
import type { Diag } from '../types'
import {
  HMI_DEFAULT_FONT_ID,
  HMI_MAX_FONT_SIZE,
  HMI_MAX_OPS,
  NodeRole,
  hexToRgba,
  type HmiOp,
  type NodeRoleValue,
} from './displaylist'

export const HMI_VIEWPORT = { width: 375, height: 667 } as const

export type HmiRole = 'box' | 'text' | 'button'
export type HmiDirection = 'row' | 'column'

export type HmiStyle = {
  width?: number
  height?: number
  display?: 'flex'
  flexDirection: HmiDirection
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

export type HmiNode = {
  role: HmiRole
  style: HmiStyle
  text?: string
  children: HmiNode[]
}

export type HmiHit = { id: number; x: number; y: number; width: number; height: number }

export type HmiLayoutResult = { ops: HmiOp[]; hits: HmiHit[] }

const HEX = /^#[0-9a-f]{6}$/

function roleValue(role: HmiRole): NodeRoleValue {
  if (role === 'text') return NodeRole.Text
  if (role === 'button') return NodeRole.Button
  return NodeRole.Box
}

function isInt(value: number): boolean {
  return Number.isInteger(value)
}

export function layoutHmi(
  root: HmiNode,
  viewport: { width: number; height: number } = HMI_VIEWPORT,
  diagnostics: Diag[] = [],
  file = '<hmi>',
): HmiLayoutResult {
  const ops: HmiOp[] = []
  const hits: HmiHit[] = []
  let nextId = 1
  let opsOverflow = false
  const fail = (detail: string): void => {
    diagnostics.push(hmiDiag(219, detail, { file, line: 0, col: 0 }))
  }
  const push = (op: HmiOp): void => {
    if (ops.length >= HMI_MAX_OPS) {
      if (!opsOverflow) {
        opsOverflow = true
        fail(`op count exceeds MAX_OPS (${HMI_MAX_OPS})`)
      }
      return
    }
    ops.push(op)
  }
  push({ op: 'clear', color: { r: 255, g: 255, b: 255, a: 255 } })

  const visit = (node: HmiNode, x: number, y: number, width: number, height: number, isRoot: boolean): void => {
    const style = node.style
    const w = width
    const h = height
    if (!isRoot) {
      if (style.width === undefined || style.height === undefined) {
        fail('non-root node is missing explicit width/height')
      }
    }
    if (!isInt(w) || w <= 0 || !isInt(h) || h <= 0) {
      fail(`width/height must be positive integer px (got ${w}x${h})`)
    }
    if (!isInt(style.padding) || style.padding < 0) {
      fail(`padding must be a non-negative integer px (got ${style.padding})`)
    }
    if (!isInt(style.gap) || style.gap < 0) {
      fail(`gap must be a non-negative integer px (got ${style.gap})`)
    }
    if (style.flexDirection !== 'row' && style.flexDirection !== 'column') {
      fail(`flex-direction must be row|column (got ${String(style.flexDirection)})`)
    }
    if (style.fill !== undefined && !HEX.test(style.fill)) {
      fail(`fill must be canonical lowercase #rrggbb (got ${style.fill})`)
    }
    if (style.stroke !== undefined) {
      if (!HEX.test(style.stroke)) {
        fail(`stroke must be canonical lowercase #rrggbb (got ${style.stroke})`)
      }
      if (style.strokeWidth === undefined) {
        fail('stroke width is required when stroke color is set')
      } else if (!isInt(style.strokeWidth) || style.strokeWidth <= 0 || style.strokeWidth > Math.min(w, h)) {
        fail(`stroke width must be integer in 1..=${Math.min(w, h)} (got ${style.strokeWidth})`)
      }
    } else if (style.strokeWidth !== undefined) {
      fail('stroke color is required when stroke width is set')
    }
    if (style.textColor !== undefined && !HEX.test(style.textColor)) {
      fail(`text color must be canonical lowercase #rrggbb (got ${style.textColor})`)
    }
    if (
      style.fontSize !== undefined &&
      (!isInt(style.fontSize) || style.fontSize <= 0 || style.fontSize > HMI_MAX_FONT_SIZE)
    ) {
      fail(`font-size must be an integer in 1..=${HMI_MAX_FONT_SIZE} (got ${style.fontSize})`)
    }
    if (
      style.lineHeightMilli !== undefined &&
      (!isInt(style.lineHeightMilli) || style.lineHeightMilli < 1000 || style.lineHeightMilli > 512000)
    ) {
      fail(`line-height milli must be an integer in 1000..=512000 (got ${style.lineHeightMilli})`)
    }
    if (
      style.letterSpacingMilli !== undefined &&
      (!isInt(style.letterSpacingMilli) || style.letterSpacingMilli < -32000 || style.letterSpacingMilli > 32000)
    ) {
      fail(`letter-spacing milli must be an integer in -32000..=32000 (got ${style.letterSpacingMilli})`)
    }
    if (style.fontWeight !== undefined && style.fontWeight !== 400 && style.fontWeight !== 700) {
      fail(`font-weight must be 400 or 700 (got ${style.fontWeight})`)
    }

    const id = nextId++
    push({ op: 'pushNode', id, role: roleValue(node.role) })
    const rect = { x, y, width: w, height: h }
    const radius =
      style.radius !== undefined && isInt(style.radius) && style.radius > 0
        ? Math.min(style.radius, Math.floor(Math.min(w, h) / 2))
        : 0
    if (style.fill !== undefined && HEX.test(style.fill)) {
      if (radius > 0) push({ op: 'fillRoundRect', rect, radius, color: hexToRgba(style.fill) })
      else push({ op: 'fillRect', rect, color: hexToRgba(style.fill) })
    }
    if (style.stroke !== undefined && HEX.test(style.stroke) && style.strokeWidth !== undefined) {
      if (radius > 0) {
        push({
          op: 'strokeRoundRect',
          rect,
          radius,
          color: hexToRgba(style.stroke),
          width: style.strokeWidth,
        })
      } else {
        push({ op: 'strokeRect', rect, color: hexToRgba(style.stroke), width: style.strokeWidth })
      }
    }
    hits.push({ id, x, y, width: w, height: h })
    if (node.text !== undefined) {
      const textId = nextId++
      const colorHex = style.textColor ?? '#000000'
      const textPad = isInt(style.padding) && style.padding >= 0 ? style.padding : 0
      const textRect = {
        x: x + textPad,
        y: y + textPad,
        width: Math.max(0, w - 2 * textPad),
        height: Math.max(0, h - 2 * textPad),
      }
      push({ op: 'pushNode', id: textId, role: NodeRole.Text })
      const fontSize = style.fontSize ?? 16
      const hasMetrics =
        style.lineHeightMilli !== undefined ||
        style.letterSpacingMilli !== undefined ||
        style.fontWeight !== undefined
      const color = HEX.test(colorHex) ? hexToRgba(colorHex) : { r: 0, g: 0, b: 0, a: 255 }
      if (hasMetrics) {
        push({
          op: 'drawTextV4',
          rect: textRect,
          color,
          fontSize,
          font: HMI_DEFAULT_FONT_ID,
          lineHeightMilli: style.lineHeightMilli ?? Math.round(fontSize * 1200),
          letterSpacingMilli: style.letterSpacingMilli ?? 0,
          text: node.text,
        })
      } else {
        push({
          op: 'drawTextV3',
          rect: textRect,
          color,
          fontSize,
          font: HMI_DEFAULT_FONT_ID,
          text: node.text,
        })
      }
      hits.push({ id: textId, x, y, width: w, height: h })
      push({ op: 'popNode' })
    }

    const pad = isInt(style.padding) && style.padding >= 0 ? style.padding : 0
    const gap = isInt(style.gap) && style.gap >= 0 ? style.gap : 0
    const dir = style.flexDirection === 'column' ? 'column' : 'row'
    const contentMain = (dir === 'row' ? w : h) - 2 * pad
    if (contentMain < 0) {
      fail(`padding ${pad} exceeds container main extent`)
    }
    const childMain: number[] = []
    for (const child of node.children) {
      const cw = child.style.width ?? NaN
      const ch = child.style.height ?? NaN
      if (!isInt(cw) || cw <= 0 || !isInt(ch) || ch <= 0) {
        // visit() reports the detailed error; keep layout arithmetic total.
        childMain.push(0)
      } else {
        childMain.push(dir === 'row' ? cw : ch)
      }
    }
    const totalMain =
      childMain.reduce((sum, v) => sum + v, 0) +
      gap * Math.max(0, node.children.length - 1)
    if (contentMain >= 0 && totalMain > contentMain) {
      fail(`children main-axis extent ${totalMain} exceeds container content extent ${contentMain}`)
    }
    let offset = pad
    for (let i = 0; i < node.children.length; i++) {
      const child = node.children[i]!
      const cw = child.style.width ?? NaN
      const ch = child.style.height ?? NaN
      const childX = dir === 'row' ? x + offset : x + pad
      const childY = dir === 'column' ? y + offset : y + pad
      visit(child, childX, childY, cw, ch, false)
      offset += childMain[i]! + gap
    }
    push({ op: 'popNode' })
  }

  const rw = root.style.width ?? viewport.width
  const rh = root.style.height ?? viewport.height
  visit(root, 0, 0, rw, rh, true)
  return { ops, hits }
}
