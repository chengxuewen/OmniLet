import { describe, it, expect } from 'vitest'
import '../src/channel'

interface DownFrame {
  seq: number
  patch: { schemaVersion: number; ops: Array<Record<string, unknown>> }
}
interface RuntimeApi {
  setData(path: string, value: unknown, seq?: number): DownFrame
  applyFrame<T>(state: T, frame: DownFrame): T
}
const runtime = (globalThis as unknown as { OmniletRuntime: RuntimeApi }).OmniletRuntime

describe('OmniletRuntime channel helper', () => {
  it('setData matches the Rust StructuredChannel wire shape', () => {
    const frame = runtime.setData('/counter', 2, 7)
    expect(JSON.stringify(frame)).toBe(
      '{"seq":7,"patch":{"schemaVersion":1,"ops":[{"set":{"path":"/counter","value":2}}]}}',
    )
  })

  it('applyFrame is immutable and handles nested set, delete, escapes, arrays', () => {
    const initial = {
      count: 0,
      user: { name: 'old', drop: true },
      list: [1, 2],
      'a/b~c': 1,
    }
    const snapshot = JSON.parse(JSON.stringify(initial))
    const frame = {
      seq: 3,
      patch: {
        schemaVersion: 1,
        ops: [
          { set: { path: '/count', value: 1 } },
          { set: { path: '/user/name', value: 'new' } },
          { delete: { path: '/user/drop' } },
          { set: { path: '/list/1', value: 9 } },
          { set: { path: '/a~1b~0c', value: 2 } },
          { set: { path: '/added', value: { nested: true } } },
        ],
      },
    }
    const next = runtime.applyFrame(initial, frame)
    expect(next).toEqual({
      count: 1,
      user: { name: 'new' },
      list: [1, 9],
      'a/b~c': 2,
      added: { nested: true },
    })
    expect(initial).toEqual(snapshot)
    expect(next).not.toBe(initial)
  })

  it('fails closed on schema version and bad RFC6901 paths', () => {
    const state = { list: [1, 2] }
    expect(() =>
      runtime.applyFrame(state, {
        seq: 1,
        patch: { schemaVersion: 2, ops: [] },
      }),
    ).toThrow(/schemaVersion/)
    expect(() => runtime.applyFrame(state, {
      seq: 1,
      patch: { schemaVersion: 1, ops: [{ set: { path: 'bad', value: 1 } }] },
    })).toThrow(/JSON pointer/)
    expect(() => runtime.applyFrame(state, {
      seq: 1,
      patch: { schemaVersion: 1, ops: [{ set: { path: '/list/5', value: 1 } }] },
    })).toThrow(/out of bounds/)
    expect(() => runtime.applyFrame(state, {
      seq: 1,
      patch: { schemaVersion: 1, ops: [{ set: { path: '/list/01', value: 1 } }] },
    })).toThrow(/array index/)
    expect(() => runtime.applyFrame(state, {
      seq: 1,
      patch: { schemaVersion: 1, ops: [{ delete: { path: '/missing' } }] },
    })).toThrow(/key not found/)
    expect(() => runtime.applyFrame(state, {
      seq: 1,
      patch: { schemaVersion: 1, ops: [{ delete: { path: '' } }] },
    })).toThrow(/root/)
    expect(() => runtime.setData('bad', 1)).toThrow(/JSON pointer/)
  })

  it('test-double view consumer applies frames from either envelope', () => {
    const initialState = { probe: 0, label: 'idle' }
    const jsonFrame = JSON.parse(
      '{"seq":1,"patch":{"schemaVersion":1,"ops":[{"set":{"path":"/probe","value":1}},{"set":{"path":"/label","value":"tapped"}}]}}',
    ) as DownFrame
    const ringFrame = JSON.parse(JSON.stringify(jsonFrame)) as DownFrame
    const fromJson = runtime.applyFrame(initialState, jsonFrame)
    const fromRing = runtime.applyFrame(initialState, ringFrame)
    expect(fromJson).toEqual({ probe: 1, label: 'tapped' })
    expect(fromRing).toEqual(fromJson)
  })
})
