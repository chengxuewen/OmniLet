import { describe, expect, test } from 'vitest'
import {
  HMI_DEFAULT_FONT_ID,
  HMI_VERSION_V1,
  HMI_VERSION_V2,
  HMI_VERSION_V3,
  HMI_VERSION_V5,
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
