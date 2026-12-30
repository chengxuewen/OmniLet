// Track H D4/D68: TypeScript writer for DisplayList v1/v2/v3/v4/v5/v6 (mirror of the
// Rust contract in crates/omnilet-displaylist). Tags 1-5 are v1 ops, 6-8 v2
// ops, 9 is the v3 styled UTF-8 text op, 10-11 are v4 rounded rectangles, 12
// is the v5 text-metrics op, 13-21 are v6 canvas ops; every float is little-endian f32.

export const HMI_MAGIC = 'OMDL'
export const HMI_VERSION_V1 = 1
export const HMI_VERSION_V2 = 2
export const HMI_VERSION_V3 = 3
export const HMI_VERSION_V4 = 4
export const HMI_VERSION_V5 = 5
export const HMI_VERSION_V6 = 6
export const HMI_MAX_OPS = 65536
export const HMI_MAX_FONT_SIZE = 128
export const HMI_MAX_FONT_ID_BYTES = 64
export const HMI_MAX_TEXT_BYTES = 1024
export const HMI_DEFAULT_FONT_ID = 'default'

export const NodeRole = { Box: 0, Text: 1, Button: 2, Canvas: 3 } as const
export type NodeRoleValue = (typeof NodeRole)[keyof typeof NodeRole]

export type Rgba = { r: number; g: number; b: number; a: number }
export type HmiRect = { x: number; y: number; width: number; height: number }

export type GradientStop = { offset: number; color: Rgba }
export type CanvasPaint =
  | { kind: 'solid'; color: Rgba }
  | { kind: 'linear'; x0: number; y0: number; x1: number; y1: number; stops: GradientStop[] }
  | { kind: 'radial'; x0: number; y0: number; r0: number; x1: number; y1: number; r1: number; stops: GradientStop[] }
export type CanvasPathVerb =
  | { k: 'move'; x: number; y: number }
  | { k: 'line'; x: number; y: number }
  | { k: 'quad'; cx: number; cy: number; x: number; y: number }
  | { k: 'cubic'; c1x: number; c1y: number; c2x: number; c2y: number; x: number; y: number }
  | { k: 'close' }

export type HmiOp =
  | { op: 'clear'; color: Rgba }
  | { op: 'fillRect'; rect: HmiRect; color: Rgba }
  | { op: 'strokeRect'; rect: HmiRect; color: Rgba; width: number }
  | { op: 'fillRoundRect'; rect: HmiRect; radius: number; color: Rgba }
  | { op: 'strokeRoundRect'; rect: HmiRect; radius: number; color: Rgba; width: number }
  | { op: 'pushClip'; rect: HmiRect }
  | { op: 'popClip' }
  | { op: 'pushNode'; id: number; role: NodeRoleValue }
  | { op: 'popNode' }
  | { op: 'drawText'; rect: HmiRect; color: Rgba; fontSize: number; text: string }
  | {
      op: 'drawTextV3'
      rect: HmiRect
      color: Rgba
      fontSize: number
      font: string
      text: string
    }
  | {
      op: 'drawTextV4'
      rect: HmiRect
      color: Rgba
      fontSize: number
      font: string
      lineHeightMilli: number
      letterSpacingMilli: number
      text: string
    }
  | { op: 'canvasPushState' }
  | { op: 'canvasPopState' }
  | { op: 'canvasSetTransform'; a: number; b: number; c: number; d: number; e: number; f: number }
  | { op: 'canvasClearRect'; rect: HmiRect }
  | { op: 'canvasClipPath'; rule: 0 | 1; path: CanvasPathVerb[] }
  | { op: 'canvasFillPath'; rule: 0 | 1; paint: CanvasPaint; path: CanvasPathVerb[] }
  | {
      op: 'canvasStrokePath'
      paint: CanvasPaint
      width: number
      cap: 0 | 1 | 2
      join: 0 | 1 | 2
      miterLimit: number
      dash: number[]
      dashOffset: number
      path: CanvasPathVerb[]
    }
  | {
      op: 'canvasFillText'
      x: number
      y: number
      paint: CanvasPaint
      fontSize: number
      font: string
      align: 0 | 1 | 2 | 3 | 4
      baseline: 0 | 1 | 2 | 3 | 4 | 5
      letterSpacing: number
      text: string
    }
  | {
      op: 'canvasStrokeText'
      x: number
      y: number
      paint: CanvasPaint
      fontSize: number
      font: string
      align: 0 | 1 | 2 | 3 | 4
      baseline: 0 | 1 | 2 | 3 | 4 | 5
      letterSpacing: number
      strokeWidth: number
      text: string
    }

export type DisplayList = { width: number; height: number; ops: HmiOp[] }

function writeF32(out: Buffer, value: number, at: number): void {
  out.writeFloatLE(value, at)
}

function pushF32(parts: Buffer[], value: number): void {
  const b = Buffer.allocUnsafe(4)
  writeF32(b, value, 0)
  parts.push(b)
}

function pushU32(parts: Buffer[], value: number): void {
  const b = Buffer.allocUnsafe(4)
  b.writeUInt32LE(value >>> 0, 0)
  parts.push(b)
}

function validateV4Metrics(lineHeightMilli: number, letterSpacingMilli: number): void {
  if (!Number.isInteger(lineHeightMilli) || lineHeightMilli < 1000 || lineHeightMilli > 512000) {
    throw new Error('invalid lineHeightMilli for drawTextV4')
  }
  if (!Number.isInteger(letterSpacingMilli) || letterSpacingMilli < -32000 || letterSpacingMilli > 32000) {
    throw new Error('invalid letterSpacingMilli for drawTextV4')
  }
}


const CANVAS_OPS = new Set([
  'canvasPushState', 'canvasPopState', 'canvasSetTransform', 'canvasClearRect',
  'canvasClipPath', 'canvasFillPath', 'canvasStrokePath', 'canvasFillText', 'canvasStrokeText',
])
function validateFinite(value: number, label: string): void {
  if (!Number.isFinite(value)) throw new Error(`non-finite canvas number: ${label}`)
}
function validateCanvasPath(path: CanvasPathVerb[]): void {
  if (path.length === 0 || path.length > 4096) throw new Error('invalid canvas path length')
  for (const v of path) {
    if (v.k === 'move' || v.k === 'line') { validateFinite(v.x, 'x'); validateFinite(v.y, 'y') }
    else if (v.k === 'quad') { validateFinite(v.cx, 'cx'); validateFinite(v.cy, 'cy'); validateFinite(v.x, 'x'); validateFinite(v.y, 'y') }
    else if (v.k === 'cubic') { for (const [k, val] of Object.entries(v)) if (k !== 'k') validateFinite(val as number, k) }
    else if (v.k !== 'close') throw new Error('invalid canvas path verb')
  }
}
function validateCanvasPaint(paint: CanvasPaint): void {
  if (paint.kind === 'solid') return
  const coords = paint.kind === 'linear' ? [paint.x0, paint.y0, paint.x1, paint.y1] : [paint.x0, paint.y0, paint.r0, paint.x1, paint.y1, paint.r1]
  coords.forEach((v) => validateFinite(v, 'paint coord'))
  if (paint.kind === 'radial' && (paint.r0 < 0 || paint.r1 < 0)) throw new Error('invalid radial radius')
  if (paint.stops.length < 2 || paint.stops.length > 32) throw new Error('invalid gradient stops')
  let prev = -1
  for (const stop of paint.stops) {
    validateFinite(stop.offset, 'stop offset')
    if (stop.offset < 0 || stop.offset > 1 || stop.offset < prev) throw new Error('invalid gradient stop order')
    prev = stop.offset
  }
}

function compareStroke(op: Extract<HmiOp, { op: 'canvasStrokePath' }>): void {
  validateFinite(op.width, 'width'); validateFinite(op.miterLimit, 'miterLimit'); validateFinite(op.dashOffset, 'dashOffset')
  if (op.width <= 0 || op.width > 4096) throw new Error('invalid canvas stroke width')
  if (op.miterLimit < 1 || op.miterLimit > 100) throw new Error('invalid canvas miterLimit')
  if (op.dash.length > 64 || op.dash.some((d) => !Number.isFinite(d) || d <= 0)) throw new Error('invalid canvas dash')
}
function validateCanvasText(fontSize: number, font: string, letterSpacing: number, text: string): Buffer {
  validateFinite(fontSize, 'fontSize')
  if (fontSize <= 0 || fontSize > HMI_MAX_FONT_SIZE) throw new Error('invalid canvas fontSize')
  validateFontId(font)
  validateFinite(letterSpacing, 'letterSpacing')
  if (letterSpacing < -128 || letterSpacing > 128) throw new Error('invalid canvas letterSpacing')
  return validateText(text)
}
function pushPath(parts: Buffer[], path: CanvasPathVerb[]): void {
  validateCanvasPath(path)
  pushU32(parts, path.length)
  for (const v of path) {
    if (v.k === 'move') { parts.push(Buffer.from([0])); pushF32(parts, v.x); pushF32(parts, v.y) }
    else if (v.k === 'line') { parts.push(Buffer.from([1])); pushF32(parts, v.x); pushF32(parts, v.y) }
    else if (v.k === 'quad') { parts.push(Buffer.from([2])); for (const n of [v.cx, v.cy, v.x, v.y]) pushF32(parts, n) }
    else if (v.k === 'cubic') { parts.push(Buffer.from([3])); for (const n of [v.c1x, v.c1y, v.c2x, v.c2y, v.x, v.y]) pushF32(parts, n) }
    else parts.push(Buffer.from([4]))
  }
}
function pushPaint(parts: Buffer[], paint: CanvasPaint): void {
  validateCanvasPaint(paint)
  if (paint.kind === 'solid') { parts.push(Buffer.from([0]), colorBytes(paint.color)); return }
  if (paint.kind === 'linear') {
    parts.push(Buffer.from([1]))
    for (const n of [paint.x0, paint.y0, paint.x1, paint.y1]) pushF32(parts, n)
  } else {
    parts.push(Buffer.from([2]))
    for (const n of [paint.x0, paint.y0, paint.r0, paint.x1, paint.y1, paint.r1]) pushF32(parts, n)
  }
  pushU32(parts, paint.stops.length)
  for (const stop of paint.stops) { pushF32(parts, stop.offset); parts.push(colorBytes(stop.color)) }
}

function rectBytes(rect: HmiRect): Buffer[] {
  return [rect.x, rect.y, rect.width, rect.height].map((v) => {
    const b = Buffer.allocUnsafe(4)
    b.writeFloatLE(v, 0)
    return b
  })
}

function colorBytes(color: Rgba): Buffer {
  return Buffer.from([color.r, color.g, color.b, color.a])
}

/** Parse strict `#rgb` / `#rrggbb` hex colors to opaque RGBA bytes. */
export function hexToRgba(hex: string): Rgba {
  const h = hex.startsWith('#') ? hex.slice(1) : hex
  if (h.length === 3) {
    return {
      r: parseInt(h[0]! + h[0]!, 16),
      g: parseInt(h[1]! + h[1]!, 16),
      b: parseInt(h[2]! + h[2]!, 16),
      a: 255,
    }
  }
  return {
    r: parseInt(h.slice(0, 2), 16),
    g: parseInt(h.slice(2, 4), 16),
    b: parseInt(h.slice(4, 6), 16),
    a: 255,
  }
}

function validateFontId(font: string): Buffer {
  if (!/^[A-Za-z0-9._-]{1,64}$/.test(font)) {
    throw new Error('invalid font id for drawTextV3')
  }
  return Buffer.from(font, 'ascii')
}

function validateText(text: string): Buffer {
  const bytes = Buffer.from(text, 'utf8')
  if (bytes.length === 0 || bytes.length > HMI_MAX_TEXT_BYTES || bytes.includes(0)) {
    throw new Error('invalid text for drawTextV3')
  }
  return bytes
}

export function encodeDisplayList(list: DisplayList): Buffer {
  const hasV6 = list.ops.some((op) => CANVAS_OPS.has(op.op) || (op.op === 'pushNode' && op.role === NodeRole.Canvas))
  const hasV5 = list.ops.some((op) => op.op === 'drawTextV4')
  const hasV4 = list.ops.some((op) => op.op === 'fillRoundRect' || op.op === 'strokeRoundRect')
  const hasV3 = list.ops.some((op) => op.op === 'drawTextV3' || op.op === 'drawTextV4')
  const hasV2 = list.ops.some(
    (op) =>
      op.op === 'pushNode' ||
      op.op === 'popNode' ||
      op.op === 'drawText' ||
      op.op === 'drawTextV3' ||
      op.op === 'drawTextV4',
  )
  const version = hasV6
    ? HMI_VERSION_V6
    : hasV5
    ? HMI_VERSION_V5
    : hasV4
      ? HMI_VERSION_V4
      : hasV3
        ? HMI_VERSION_V3
        : hasV2
          ? HMI_VERSION_V2
          : HMI_VERSION_V1
  const versionBytes = Buffer.allocUnsafe(2)
  versionBytes.writeUInt16LE(version, 0)
  const parts: Buffer[] = [Buffer.from(HMI_MAGIC, 'ascii'), versionBytes]
  pushU32(parts, list.width)
  pushU32(parts, list.height)
  pushU32(parts, list.ops.length)
  for (const op of list.ops) {
    switch (op.op) {
      case 'clear':
        parts.push(Buffer.from([1]), colorBytes(op.color))
        break
      case 'fillRect':
        parts.push(Buffer.from([2]), ...rectBytes(op.rect), colorBytes(op.color))
        break
      case 'strokeRect':
        parts.push(Buffer.from([3]), ...rectBytes(op.rect))
        pushF32(parts, op.width)
        parts.push(colorBytes(op.color))
        break
      case 'fillRoundRect':
        parts.push(Buffer.from([10]), ...rectBytes(op.rect), colorBytes(op.color))
        pushF32(parts, op.radius)
        break
      case 'strokeRoundRect':
        parts.push(Buffer.from([11]), ...rectBytes(op.rect))
        pushF32(parts, op.width)
        parts.push(colorBytes(op.color))
        pushF32(parts, op.radius)
        break
      case 'pushClip':
        parts.push(Buffer.from([4]), ...rectBytes(op.rect))
        break
      case 'popClip':
        parts.push(Buffer.from([5]))
        break
      case 'pushNode': {
        const tag = Buffer.from([6])
        const id = Buffer.allocUnsafe(4)
        id.writeUInt32LE(op.id, 0)
        parts.push(tag, id, Buffer.from([op.role]))
        break
      }
      case 'popNode':
        parts.push(Buffer.from([7]))
        break
      case 'drawText': {
        const textBytes = Buffer.from(op.text, 'utf8')
        parts.push(Buffer.from([8]), ...rectBytes(op.rect), colorBytes(op.color))
        pushF32(parts, op.fontSize)
        pushU32(parts, textBytes.length)
        parts.push(textBytes)
        break
      }
      case 'drawTextV3': {
        const fontBytes = validateFontId(op.font)
        const textBytes = validateText(op.text)
        parts.push(Buffer.from([9]), ...rectBytes(op.rect), colorBytes(op.color))
        pushF32(parts, op.fontSize)
        pushU32(parts, fontBytes.length)
        parts.push(fontBytes)
        pushU32(parts, textBytes.length)
        parts.push(textBytes)
        break
      }
      case 'drawTextV4': {
        validateV4Metrics(op.lineHeightMilli, op.letterSpacingMilli)
        const fontBytes = validateFontId(op.font)
        const textBytes = validateText(op.text)
        parts.push(Buffer.from([12]), ...rectBytes(op.rect), colorBytes(op.color))
        pushF32(parts, op.fontSize)
        pushU32(parts, op.lineHeightMilli)
        pushU32(parts, op.letterSpacingMilli)
        pushU32(parts, fontBytes.length)
        parts.push(fontBytes)
        pushU32(parts, textBytes.length)
        parts.push(textBytes)
        break
      }
      case 'canvasPushState':
        parts.push(Buffer.from([13]))
        break
      case 'canvasPopState':
        parts.push(Buffer.from([14]))
        break
      case 'canvasSetTransform':
        parts.push(Buffer.from([15]))
        for (const n of [op.a, op.b, op.c, op.d, op.e, op.f]) { validateFinite(n, 'transform'); pushF32(parts, n) }
        break
      case 'canvasClearRect':
        parts.push(Buffer.from([16]), ...rectBytes(op.rect))
        break
      case 'canvasClipPath':
        parts.push(Buffer.from([17, op.rule]))
        pushPath(parts, op.path)
        break
      case 'canvasFillPath':
        parts.push(Buffer.from([18, op.rule]))
        pushPaint(parts, op.paint)
        pushPath(parts, op.path)
        break
      case 'canvasStrokePath':
        compareStroke(op)
        parts.push(Buffer.from([19]))
        pushPaint(parts, op.paint)
        pushF32(parts, op.width)
        parts.push(Buffer.from([op.cap, op.join]))
        pushF32(parts, op.miterLimit)
        pushU32(parts, op.dash.length)
        for (const d of op.dash) pushF32(parts, d)
        pushF32(parts, op.dashOffset)
        pushPath(parts, op.path)
        break
      case 'canvasFillText': {
        const fontBytes = validateFontId(op.font)
        const textBytes = validateCanvasText(op.fontSize, op.font, op.letterSpacing, op.text)
        validateFinite(op.x, 'x'); validateFinite(op.y, 'y')
        parts.push(Buffer.from([20]))
        pushF32(parts, op.x); pushF32(parts, op.y)
        pushPaint(parts, op.paint)
        pushF32(parts, op.fontSize)
        pushU32(parts, fontBytes.length); parts.push(fontBytes)
        parts.push(Buffer.from([op.align, op.baseline]))
        pushF32(parts, op.letterSpacing)
        pushU32(parts, textBytes.length); parts.push(textBytes)
        break
      }
      case 'canvasStrokeText': {
        const fontBytes = validateFontId(op.font)
        const textBytes = validateCanvasText(op.fontSize, op.font, op.letterSpacing, op.text)
        validateFinite(op.x, 'x'); validateFinite(op.y, 'y'); validateFinite(op.strokeWidth, 'strokeWidth')
        if (op.strokeWidth <= 0 || op.strokeWidth > HMI_MAX_FONT_SIZE) throw new Error('invalid canvas strokeWidth')
        parts.push(Buffer.from([21]))
        pushF32(parts, op.x); pushF32(parts, op.y)
        pushPaint(parts, op.paint)
        pushF32(parts, op.fontSize)
        pushU32(parts, fontBytes.length); parts.push(fontBytes)
        parts.push(Buffer.from([op.align, op.baseline]))
        pushF32(parts, op.letterSpacing)
        pushF32(parts, op.strokeWidth)
        pushU32(parts, textBytes.length); parts.push(textBytes)
        break
      }
    }
  }
  return Buffer.concat(parts)
}
