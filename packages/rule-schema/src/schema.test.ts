import { describe, it, expect } from 'vitest'
import Ajv2020 from 'ajv/dist/2020'
import schema from '../schema/manifest.schema.json'
import sigSchema from '../schema/manifest-sig.schema.json'
import tableSchema from '../schema/table.schema.json'
import capabilitiesJson from '../capabilities.json'
import { loadCapabilities, assertNormalized } from './index'

// D8-1 contract test: a well-formed manifest v1 validates; tampered shapes fail.
const ajv = new Ajv2020({ allErrors: true })
const validate = ajv.compile(schema)
const validateSig = ajv.compile(sigSchema)

const good = {
  schemaVersion: 1,
  appId: 'dev.omnilet.test',
  minEngineVersion: '0.1.0',
  packageVersion: '1.2.3',
  files: [{ path: 'pages/index.js', hash: 'sha256:' + 'a'.repeat(64), size: 100 }],
}

describe('manifest v1 schema (D8-1 machine contract)', () => {
  it('accepts a well-formed manifest', () => {
    expect(validate(good)).toBe(true)
  })
  it('rejects missing or invalid appId (D37 card 1)', () => {
    const { appId: _drop, ...withoutId } = good
    expect(validate(withoutId)).toBe(false)
    expect(validate({ ...good, appId: '' })).toBe(false)
    expect(validate({ ...good, appId: '../evil' })).toBe(false)
  })
  it('rejects wrong schemaVersion (fail-closed)', () => {
    expect(validate({ ...good, schemaVersion: 2 })).toBe(false)
  })
  it('rejects path traversal (security: no ../, no leading slash)', () => {
    expect(validate({ ...good, files: [{ path: '../evil.js', hash: 'sha256:' + 'a'.repeat(64), size: 1 }] })).toBe(false)
    expect(validate({ ...good, files: [{ path: '/abs.js', hash: 'sha256:' + 'a'.repeat(64), size: 1 }] })).toBe(false)
  })
  it('rejects malformed hash', () => {
    expect(validate({ ...good, files: [{ path: 'a.js', hash: 'md5:abc', size: 1 }] })).toBe(false)
  })
})

// D30 F1: the signature is detached and covers the exact manifest bytes.
const goodSig = { algorithm: 'ed25519', keyId: 'dev-1', value: 'A'.repeat(86) + '==' }

describe('manifest.sig schema (D30 detached signature)', () => {
  it('accepts a 64-byte ed25519 signature with a keyId', () => {
    expect(validateSig(goodSig)).toBe(true)
  })
  it('rejects the old 4-byte placeholder (the demo\'s "ZGVtbw==" shape)', () => {
    expect(validateSig({ ...goodSig, value: 'ZGVtbw==' })).toBe(false)
  })
  it('rejects an unknown algorithm', () => {
    expect(validateSig({ ...goodSig, algorithm: 'rsa' })).toBe(false)
  })
  it('rejects a missing keyId (dual-key selection must be explicit)', () => {
    const { keyId: _drop, ...rest } = goodSig
    expect(validateSig(rest)).toBe(false)
  })
})

const validateRow = ajv.compile(tableSchema)

// T2 contract test: rule-table row shape (seven-part table + 8-value primitive enum).
// Source of truth: compiler/src/types.ts mirrors these enums; ajv gate (T5) validates rows against this schema.
const goodRow = { kind: 'tagMap', s: 'view', t: 'div', primitive: 'rename', golden: '<div></div>' }

describe('rule-table row schema (T2 table contract)', () => {
  it('accepts a well-formed row', () => {
    expect(validateRow(goodRow)).toBe(true)
  })
  it('pins the full 8-value primitive enum (dropping a legal value goes red)', () => {
    expect([...tableSchema.properties.primitive.enum].sort()).toEqual([
      'classPrefix',
      'keyTransform',
      'lifecyclePassthrough',
      'passthrough',
      'rename',
      'splitDirective',
      'valueMap',
      'wrapExpr',
    ].sort())
  })
  it('accepts a row without optional t / primitive', () => {
    expect(validateRow({ kind: 'exprWhitelist', s: 'a ? b : c', golden: 'a?b:c' })).toBe(true)
  })
  it('requires golden (minLength 1, fail-closed on empty)', () => {
    expect(validateRow({ kind: 'tagMap', s: 'view', golden: '' })).toBe(false)
    expect(validateRow({ kind: 'tagMap', s: 'view' })).toBe(false)
  })
  it('rejects a primitive outside the 8-value enum', () => {
    expect(validateRow({ ...goodRow, primitive: 'wrapBlock' })).toBe(false)
  })
  it('rejects a kind outside the seven-part table', () => {
    expect(validateRow({ ...goodRow, kind: 'attrMap' })).toBe(false)
  })
  it('requires s (source token)', () => {
    expect(validateRow({ kind: 'tagMap', golden: 'x' })).toBe(false)
  })
})

describe('capability vocabulary (D17)', () => {
  it('capabilities.json contains storage as the first word', () => {
    expect(capabilitiesJson.capabilities).toContain('storage')
  })
  it('loadCapabilities() returns the vocabulary', () => {
    expect(loadCapabilities()).toContain('storage')
    expect(loadCapabilities().every((c) => typeof c === 'string')).toBe(true)
  })
})


describe('assertNormalized (golden byte-contract pre-check, NORMALIZATION.md)', () => {
  it('accepts normalized text', () => {
    expect(() => assertNormalized('<view a="1">\n  <text/>\n</view>\n')).not.toThrow()
  })
  it('rejects CRLF — planted-red self-proof, the predicate can bite', () => {
    expect(() => assertNormalized('a\r\nb\n')).toThrow(/[Cc][Rr]/)
  })
  it('rejects odd-space and tab indentation', () => {
    expect(() => assertNormalized('a\n   b\n')).toThrow(/indent/)
    expect(() => assertNormalized('\tb\n')).toThrow(/indent/)
  })
  it('rejects absolute paths (/home/, /tmp/)', () => {
    expect(() => assertNormalized('src: /home/u/a.wxml\n')).toThrow(/absolute path/)
    expect(() => assertNormalized('tmp /tmp/a\n')).toThrow(/absolute path/)
  })
})
