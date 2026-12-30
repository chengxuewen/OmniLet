import { describe, expect, test } from 'vitest'
import {
  HMI_DEFAULT_FONT_ID,
  HMI_VERSION_V1,
  HMI_VERSION_V2,
  HMI_VERSION_V3,
  HMI_VERSION_V5,
  HMI_VERSION_V6,
  NodeRole,
  encodeDisplayList,
  type DisplayList,
} from './displaylist'

const black = { r: 0, g: 0, b: 0, a: 255 }

function headerVersion(bytes: Buffer): number {
  return bytes.readUInt16LE(4)
}

describe('DisplayList v1/v2 compatibility', () => {
  test('v1 bytes stay exact', () => {
    const list: DisplayList = {
      width: 8,
      height: 8,
      ops: [{ op: 'clear', color: black }],
    }
    const bytes = encodeDisplayList(list)
    expect(bytes.toString('hex')).toBe(
      '4f4d444c010008000000080000000100000001000000ff',
    )
    expect(headerVersion(bytes)).toBe(HMI_VERSION_V1)
  })

  test('v2 bytes stay exact', () => {
    const list: DisplayList = {
      width: 16,
      height: 16,
      ops: [
        {
          op: 'drawText',
          rect: { x: 0, y: 0, width: 8, height: 8 },
          color: black,
          fontSize: 8,
          text: 'A',
        },
      ],
    }
    const bytes = encodeDisplayList(list)
    expect(bytes.toString('hex')).toBe(
      '4f4d444c02001000000010000000010000000800000000000000000000004100000041000000ff000000410100000041',
    )
    expect(headerVersion(bytes)).toBe(HMI_VERSION_V2)
  })
})

describe('DisplayList v3 styled text', () => {
  test('v3 bytes write tag 9 UTF-8 payload and select version 3', () => {
    const list: DisplayList = {
      width: 320,
      height: 96,
      ops: [
        {
          op: 'drawTextV3',
          rect: { x: 1, y: 2, width: 3, height: 4 },
          color: black,
          fontSize: 24,
          font: HMI_DEFAULT_FONT_ID,
          text: 'HMI 你好',
        },
      ],
    }
    const bytes = encodeDisplayList(list)
    expect(bytes.toString('hex')).toBe(
      '4f4d444c0300400100006000000001000000090000803f000000400000404000008040000000ff0000c0410700000064656661756c740a000000484d4920e4bda0e5a5bd',
    )
    expect(headerVersion(bytes)).toBe(HMI_VERSION_V3)
  })

  test('version selection matrix prefers v3 over v2 over v1', () => {
    const v1: DisplayList = { width: 8, height: 8, ops: [{ op: 'popClip' }] }
    expect(headerVersion(encodeDisplayList(v1))).toBe(HMI_VERSION_V1)

    const v2: DisplayList = {
      width: 8,
      height: 8,
      ops: [
        { op: 'pushNode', id: 1, role: NodeRole.Text },
        { op: 'popNode' },
      ],
    }
    expect(headerVersion(encodeDisplayList(v2))).toBe(HMI_VERSION_V2)

    const v3: DisplayList = {
      width: 8,
      height: 8,
      ops: [
        { op: 'pushNode', id: 1, role: NodeRole.Text },
        {
          op: 'drawTextV3',
          rect: { x: 0, y: 0, width: 8, height: 8 },
          color: black,
          fontSize: 12,
          font: HMI_DEFAULT_FONT_ID,
          text: 'Hi',
        },
        { op: 'popNode' },
      ],
    }
    expect(headerVersion(encodeDisplayList(v3))).toBe(HMI_VERSION_V3)
  })

  test('v5 bytes write tag 12 text metrics and select version 5', () => {
    const list: DisplayList = {
      width: 64,
      height: 32,
      ops: [
        {
          op: 'drawTextV4',
          rect: { x: 1, y: 2, width: 40, height: 20 },
          color: black,
          fontSize: 16,
          font: HMI_DEFAULT_FONT_ID,
          lineHeightMilli: 24000,
          letterSpacingMilli: -500,
          text: 'Hi',
        },
      ],
    }
    const bytes = encodeDisplayList(list)
    expect(headerVersion(bytes)).toBe(HMI_VERSION_V5)
    expect(bytes[18]).toBe(12)
    expect(bytes.readUInt32LE(19 + 16 + 4 + 4)).toBe(24000)
    expect(bytes.readInt32LE(19 + 16 + 4 + 8)).toBe(-500)
    expect(() => encodeDisplayList({
      ...list,
      ops: [{ ...list.ops[0]!, lineHeightMilli: 999 }],
    } as DisplayList)).toThrow(/lineHeightMilli/)
    expect(() => encodeDisplayList({
      ...list,
      ops: [{ ...list.ops[0]!, letterSpacingMilli: 32001 }],
    } as DisplayList)).toThrow(/letterSpacingMilli/)
  })

  test('rejects invalid font ids and text', () => {
    const op = (font: string, text: string): DisplayList => ({
      width: 8,
      height: 8,
      ops: [
        {
          op: 'drawTextV3',
          rect: { x: 0, y: 0, width: 8, height: 8 },
          color: black,
          fontSize: 12,
          font,
          text,
        },
      ],
    })
    for (const font of ['', 'a b', 'a/b', 'é', 'a'.repeat(65)]) {
      expect(() => encodeDisplayList(op(font, 'Hi'))).toThrow(/font/i)
    }
    expect(() => encodeDisplayList(op('a'.repeat(64), 'Hi'))).not.toThrow()

    for (const text of ['', 'a\0b', 'a'.repeat(1025), '你'.repeat(342)]) {
      expect(() => encodeDisplayList(op('default', text))).toThrow(/text/i)
    }
    expect(() => encodeDisplayList(op('default', 'a'.repeat(1024)))).not.toThrow()
    expect(() => encodeDisplayList(op('default', 'a'.repeat(1024) + 'b'))).toThrow(/text/i)
  })
})


describe('DisplayList v6 canvas ops', () => {
  test('canvas push/transform/clear fixture matches rust wire fixture and selects v6', () => {
    const list: DisplayList = {
      width: 8,
      height: 8,
      ops: [
        { op: 'pushNode', id: 1, role: NodeRole.Canvas },
        { op: 'canvasSetTransform', a: 1, b: 0, c: 0, d: 1, e: 2, f: 3 },
        { op: 'canvasClearRect', rect: { x: 0, y: 0, width: 4, height: 4 } },
        { op: 'popNode' },
      ],
    }
    const bytes = encodeDisplayList(list)
    expect(headerVersion(bytes)).toBe(HMI_VERSION_V6)
    expect(bytes.toString('hex')).toBe(
      '4f4d444c06000800000008000000040000000601000000030f0000803f00000000000000000000803f0000004000004040100000000000000000000080400000804007',
    )
  })

  test('blank canvas node selects v6 and full canvas ops validate', () => {
    const blank: DisplayList = {
      width: 16,
      height: 16,
      ops: [
        { op: 'pushNode', id: 1, role: NodeRole.Canvas },
        { op: 'popNode' },
      ],
    }
    expect(headerVersion(encodeDisplayList(blank))).toBe(HMI_VERSION_V6)
    const full: DisplayList = {
      width: 100,
      height: 80,
      ops: [
        { op: 'canvasPushState' },
        { op: 'canvasSetTransform', a: 1, b: 0, c: 0, d: 1, e: 4, f: 5 },
        { op: 'canvasClearRect', rect: { x: 1, y: 2, width: 30, height: 20 } },
        {
          op: 'canvasClipPath',
          rule: 1,
          path: [
            { k: 'move', x: 1, y: 2 },
            { k: 'line', x: 3, y: 4 },
            { k: 'quad', cx: 5, cy: 6, x: 7, y: 8 },
            { k: 'cubic', c1x: 1, c1y: 2, c2x: 3, c2y: 4, x: 5, y: 6 },
            { k: 'close' },
          ],
        },
        {
          op: 'canvasFillPath',
          rule: 0,
          paint: {
            kind: 'linear',
            x0: 0,
            y0: 0,
            x1: 10,
            y1: 20,
            stops: [
              { offset: 0, color: { r: 255, g: 0, b: 0, a: 255 } },
              { offset: 1, color: { r: 0, g: 0, b: 255, a: 255 } },
            ],
          },
          path: [{ k: 'move', x: 0, y: 0 }, { k: 'line', x: 1, y: 1 }, { k: 'close' }],
        },
        {
          op: 'canvasStrokePath',
          paint: { kind: 'solid', color: black },
          width: 2,
          cap: 1,
          join: 2,
          miterLimit: 4,
          dash: [3, 1.5],
          dashOffset: 0.5,
          path: [{ k: 'move', x: 0, y: 0 }, { k: 'line', x: 2, y: 2 }],
        },
        {
          op: 'canvasFillText',
          x: 10,
          y: 20,
          paint: { kind: 'solid', color: black },
          fontSize: 16,
          font: 'default',
          align: 2,
          baseline: 2,
          letterSpacing: 1.5,
          text: 'HMI 万应',
        },
        {
          op: 'canvasStrokeText',
          x: 10,
          y: 20,
          paint: { kind: 'solid', color: black },
          fontSize: 16,
          font: 'default-bold',
          align: 1,
          baseline: 1,
          letterSpacing: 0,
          strokeWidth: 1,
          text: 'Hello',
        },
        { op: 'canvasPopState' },
      ],
    }
    expect(headerVersion(encodeDisplayList(full))).toBe(HMI_VERSION_V6)
  })

  test('rejects invalid canvas payloads', () => {
    const base = (ops: DisplayList['ops']): DisplayList => ({ width: 16, height: 16, ops })
    expect(() => encodeDisplayList(base([{ op: 'canvasFillPath', rule: 0, paint: { kind: 'solid', color: black }, path: [] }]))).toThrow(/path/)
    expect(() => encodeDisplayList(base([{ op: 'canvasStrokePath', paint: { kind: 'solid', color: black }, width: 1, cap: 0, join: 0, miterLimit: 4, dash: [1, 0], dashOffset: 0, path: [{ k: 'close' }] }]))).toThrow(/dash/)
    expect(() => encodeDisplayList(base([{ op: 'canvasSetTransform', a: Number.NaN, b: 0, c: 0, d: 1, e: 0, f: 0 }]))).toThrow(/non-finite/)
  })
})
