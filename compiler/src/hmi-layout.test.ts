import { describe, expect, it } from 'vitest'
import type { Diag } from './types'
import {
  HMI_VIEWPORT,
  layoutHmi,
  type HmiNode,
} from './codegen/hmi-layout'
import { HMI_DEFAULT_FONT_ID, NodeRole } from './codegen/displaylist'

function box(
  width: number,
  height: number,
  opts: Partial<HmiNode['style']> = {},
  children: HmiNode[] = [],
): HmiNode {
  return {
    role: 'box',
    style: {
      width,
      height,
      flexDirection: 'row',
      padding: 0,
      gap: 0,
      ...opts,
    },
    children,
  }
}

describe('HMI TS layout mirrors D1 on the integer-pixel subset', () => {
  it('matches the D1 320x240 row/column fixture geometry and pre-order ids', () => {
    const root = box(320, 240, { flexDirection: 'column', padding: 8, gap: 8, fill: '#f0f0f0' }, [
      box(304, 40, { fill: '#ff0000' }),
      box(304, 40, { gap: 4 }, [
        box(100, 40, { fill: '#00ff00' }),
        box(150, 40, { fill: '#0000ff' }),
      ]),
    ])
    const diagnostics: Diag[] = []
    const out = layoutHmi(root, { width: 320, height: 240 }, diagnostics)
    expect(diagnostics).toEqual([])
    expect(out.hits.map((h) => h.id)).toEqual([1, 2, 3, 4, 5])
    expect(out.hits.slice(1)).toEqual([
      { id: 2, x: 8, y: 8, width: 304, height: 40 },
      { id: 3, x: 8, y: 56, width: 304, height: 40 },
      { id: 4, x: 8, y: 56, width: 100, height: 40 },
      { id: 5, x: 112, y: 56, width: 150, height: 40 },
    ])
    expect(out.hits[0]).toEqual({ id: 1, x: 0, y: 0, width: 320, height: 240 })
    const pushes = out.ops
      .filter((op) => op.op === 'pushNode')
      .map((op) => (op.op === 'pushNode' ? [op.id, op.role] : null))
    expect(pushes).toEqual([
      [1, NodeRole.Box],
      [2, NodeRole.Box],
      [3, NodeRole.Box],
      [4, NodeRole.Box],
      [5, NodeRole.Box],
    ])
    expect(out.ops[0]).toEqual({ op: 'clear', color: { r: 255, g: 255, b: 255, a: 255 } })
    expect(out.ops.filter((op) => op.op === 'fillRect')).toHaveLength(4)
    expect(out.ops.filter((op) => op.op === 'popNode')).toHaveLength(5)
  })

  it('nested padding and gap numbers are exact', () => {
    const root = box(200, 120, { flexDirection: 'column', padding: 10, gap: 6 }, [
      box(180, 50, { padding: 5, gap: 3 }, [
        box(60, 40),
        box(80, 40),
      ]),
      box(180, 44),
    ])
    const out = layoutHmi(root)
    expect(out.hits).toEqual([
      { id: 1, x: 0, y: 0, width: 200, height: 120 },
      { id: 2, x: 10, y: 10, width: 180, height: 50 },
      { id: 3, x: 15, y: 15, width: 60, height: 40 },
      { id: 4, x: 78, y: 15, width: 80, height: 40 },
      { id: 5, x: 10, y: 66, width: 180, height: 44 },
    ])
  })

  it('synthesizes a text child node with DrawTextV3 and pre-order id', () => {
    const root = box(120, 60, { flexDirection: 'column', padding: 4, gap: 2 }, [
      {
        role: 'text',
        style: {
          width: 112,
          height: 24,
          flexDirection: 'column',
          padding: 0,
          gap: 0,
          textColor: '#112233',
          fontSize: 14,
        },
        text: 'Hi',
        children: [],
      },
    ])
    const out = layoutHmi(root)
    const pushes = out.ops.filter((op) => op.op === 'pushNode')
    expect(pushes).toEqual([
      { op: 'pushNode', id: 1, role: NodeRole.Box },
      { op: 'pushNode', id: 2, role: NodeRole.Text },
      { op: 'pushNode', id: 3, role: NodeRole.Text },
    ])
    expect(out.ops.find((op) => op.op === 'drawTextV3')).toEqual({
      op: 'drawTextV3',
      rect: { x: 4, y: 4, width: 112, height: 24 },
      color: { r: 0x11, g: 0x22, b: 0x33, a: 255 },
      fontSize: 14,
      font: HMI_DEFAULT_FONT_ID,
      text: 'Hi',
    })
    expect(out.hits.map((h) => h.id)).toEqual([1, 2, 3])
  })

  it('rejects op counts beyond DisplayList MAX_OPS with 219', () => {
    const gridRow = () =>
      box(
        8192,
        1,
        { flexDirection: 'row' },
        Array.from({ length: 8192 }, () => box(1, 1)),
      )
    const root = box(8192, 8192, { flexDirection: 'column' }, [gridRow(), gridRow(), gridRow(), gridRow()])
    const diagnostics: Diag[] = []
    const out = layoutHmi(root, { width: 8192, height: 8192 }, diagnostics)
    expect(out.ops.length).toBeLessThanOrEqual(65536)
    expect(diagnostics.map((d) => d.code)).toContain(219)
  })

  it('rejects fractional lengths, negative padding, overflow, and invalid strokes with 219', () => {
    const cases: HmiNode[] = [
      box(100.5, 40),
      box(100, 40, { padding: -1 }),
      box(100, 40, { padding: 1.5 }),
      box(100, 40, {}, [box(101, 40)]),
      box(100, 40, { flexDirection: 'column' }, [box(100, 30), box(100, 20)]),
      box(100, 40, { stroke: '#000000', strokeWidth: 0 }),
      box(100, 40, { stroke: '#000000', strokeWidth: 41 }),
      box(100, 40, { stroke: '#000000', strokeWidth: 1.5 }),
      box(100, 40, { fontSize: 129 }),
    ]
    for (const root of cases) {
      const diagnostics: Diag[] = []
      layoutHmi(root, HMI_VIEWPORT, diagnostics)
      expect(diagnostics.map((d) => d.code)).toContain(219)
    }
  })
})

describe('HMI padded node text inset contract', () => {
  it('insets drawTextV3 rect by node padding like the web content box', () => {
    const root: HmiNode = {
      role: 'box',
      style: { width: 200, height: 80, flexDirection: 'column', padding: 0, gap: 0 },
      children: [
        {
          role: 'button',
          style: {
            width: 148,
            height: 44,
            flexDirection: 'row',
            padding: 10,
            gap: 0,
            fill: '#374151',
            textColor: '#ffffff',
            fontSize: 14,
          },
          text: 'Layout',
          children: [],
        },
      ],
    }
    const out = layoutHmi(root)
    const text = out.ops.find((op) => op.op === 'drawTextV3')
    expect(text).toMatchObject({ op: 'drawTextV3', rect: { x: 10, y: 10, width: 128, height: 24 } })
  })
})

describe('HMI v5 text metrics', () => {
  it('emits drawTextV4 only when line-height/letter-spacing/weight are set', () => {
    const root = box(200, 80, { flexDirection: 'column' }, [
      {
        role: 'text',
        style: {
          width: 200,
          height: 24,
          flexDirection: 'column',
          padding: 0,
          gap: 0,
          textColor: '#112233',
          fontSize: 16,
          lineHeightMilli: 24000,
          letterSpacingMilli: -500,
          fontWeight: 700,
        },
        text: 'Hi 你好',
        children: [],
      },
    ])
    const out = layoutHmi(root)
    expect(out.ops.find((op) => op.op === 'drawTextV4')).toEqual({
      op: 'drawTextV4',
      rect: { x: 0, y: 0, width: 200, height: 24 },
      color: { r: 0x11, g: 0x22, b: 0x33, a: 255 },
      fontSize: 16,
      font: HMI_DEFAULT_FONT_ID,
      lineHeightMilli: 24000,
      letterSpacingMilli: -500,
      text: 'Hi 你好',
    })
    expect(out.ops.find((op) => op.op === 'drawTextV3')).toBeUndefined()

    const plain = box(200, 80, { flexDirection: 'column' }, [
      {
        role: 'text',
        style: {
          width: 200,
          height: 24,
          flexDirection: 'column',
          padding: 0,
          gap: 0,
          textColor: '#112233',
          fontSize: 16,
        },
        text: 'Hi',
        children: [],
      },
    ])
    expect(layoutHmi(plain).ops.find((op) => op.op === 'drawTextV3')).toBeDefined()
    expect(layoutHmi(plain).ops.find((op) => op.op === 'drawTextV4')).toBeUndefined()

    const bad = box(200, 80, { flexDirection: 'column' }, [
      {
        role: 'text',
        style: {
          width: 200,
          height: 24,
          flexDirection: 'column',
          padding: 0,
          gap: 0,
          lineHeightMilli: 999,
        },
        text: 'Hi',
        children: [],
      },
    ])
    const diagnostics: Diag[] = []
    layoutHmi(bad, HMI_VIEWPORT, diagnostics)
    expect(diagnostics.map((d) => d.code)).toContain(219)
  })
})
