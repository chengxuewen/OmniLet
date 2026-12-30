// Track H D4: TypeScript writer for DisplayList v1/v2/v3/v4/v5 (mirror of the
// Rust contract in crates/omnilet-displaylist). Tags 1-5 are v1 ops, 6-8 v2
// ops, 9 is the v3 styled UTF-8 text op, 10-11 are v4 rounded rectangles, 12
// is the v5 text-metrics op; every float is little-endian f32.

export const HMI_MAGIC = 'OMDL'
export const HMI_VERSION_V1 = 1
export const HMI_VERSION_V2 = 2
export const HMI_VERSION_V3 = 3
export const HMI_VERSION_V4 = 4
export const HMI_VERSION_V5 = 5
export const HMI_MAX_OPS = 65536
export const HMI_MAX_FONT_SIZE = 128
export const HMI_MAX_FONT_ID_BYTES = 64
export const HMI_MAX_TEXT_BYTES = 1024
export const HMI_DEFAULT_FONT_ID = 'default'

export const NodeRole = { Box: 0, Text: 1, Button: 2 } as const
export type NodeRoleValue = (typeof NodeRole)[keyof typeof NodeRole]

export type Rgba = { r: number; g: number; b: number; a: number }
export type HmiRect = { x: number; y: number; width: number; height: number }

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
  const version = hasV5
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
    }
  }
  return Buffer.concat(parts)
}
