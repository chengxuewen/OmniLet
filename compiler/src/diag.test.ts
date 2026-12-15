import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import { dirname, join } from 'node:path'
import { describe, it, expect } from 'vitest'
import { NEGATIVE_ENTRIES, negativeEntries, renderExpect, diag } from './diag'

// T4 contract: negative entries AS DATA — anchor revised by D24.
// What this file cross-checks is the doc's ROW SET AND ORDER, pinned by the language-neutral
// `Id` column of docs/contracts/dsl-spec.md §2. It never anchors on prose wording: an earlier revision
// matched each row's Chinese "form" wording against `form`, and the day that table was rendered in
// English (batch 5.3) the check went red for a reason that was not a defect.
// The Chinese copy the compiler prints (message / hint) is authored in diag.ts — product output
// for Chinese DSL authors, not documentation prose (D24).
// SYNC OBLIGATION (dsl-spec §2 footer): a new negative entry = dsl-spec revision (new id + row)
// + a row in NEGATIVES below (next code in its family) + goldens (T9).
// CANONICAL ID SOURCE (T9 ruling, unchanged): ids live ONLY in this table; the §2 id ORDER is read
// straight from the Id column — no duplicated hand-written id list; the derivation IS the pin.

const SPEC_PATH = join(dirname(fileURLToPath(import.meta.url)), '../../docs/contracts/dsl-spec.md')

/** Parse §2 markdown table: rows of [Id, form, why, replacement], in file order. */
function parseSpecTable(): string[][] {
  const md = readFileSync(SPEC_PATH, 'utf-8')
  const at = md.indexOf('\n## 2.')
  if (at < 0) throw new Error('dsl-spec §2 heading not found')
  const rest = md.slice(at)
  const next = rest.indexOf('\n## ', 1)
  const body = next < 0 ? rest : rest.slice(0, next)
  const rows: string[][] = []
  let seenSeparator = false
  for (const line of body.split('\n')) {
    const t = line.trim()
    if (!t.startsWith('|')) continue
    const cells = t.slice(1, -1).split('|').map((c) => c.trim())
    if (cells.length !== 4) continue
    // Structure anchor, never wording: data rows are whatever follows the separator
    // row. (The old header check compared cells[0] to the Chinese header literal, so
    // the doc's English rendering silently turned the header into a 10th data row.)
    if (cells.every((c) => /^:?-+:?$/.test(c))) {
      seenSeparator = true
      continue
    }
    if (!seenSeparator) continue // header row
    rows.push(cells)
  }
  return rows
}

/** Canonical id derivation: each §2 row names exactly one entry through the Id column. */
function specRowIds(rows: string[][]): string[] {
  return rows.map((cells) => {
    const id = cells[0]!.replace(/`/g, '')
    if (!NEGATIVE_ENTRIES.some((e) => e.id === id)) {
      throw new Error(`dsl-spec §2 row '${cells[0]}' names no entry in NEGATIVE_ENTRIES`)
    }
    return id
  })
}

describe('negative entries as data (T4)', () => {
  it('id order is DERIVED from the §2 形态 column — single source is diag.ts (no second list)', () => {
    expect(specRowIds(parseSpecTable())).toEqual(NEGATIVE_ENTRIES.map((e) => e.id))
  })

  it('codes follow the family ranges by row order (1xx form-negative, 2xx whitelist-escape)', () => {
    expect(NEGATIVE_ENTRIES.map((e) => e.code)).toEqual([101, 102, 103, 104, 201, 202, 203, 204, 205])
    expect(NEGATIVE_ENTRIES.map((e) => e.family)).toEqual([
      'form-negative',
      'form-negative',
      'form-negative',
      'form-negative',
      'whitelist-escape',
      'whitelist-escape',
      'whitelist-escape',
      'whitelist-escape',
      'whitelist-escape',
    ])
  })

  it('renderExpect composes code + message + hint from the entry', () => {
    const e = NEGATIVE_ENTRIES.find((x) => x.id === 'model-sugar')!
    expect(renderExpect('model-sugar')).toBe(`${e.code} ${e.message} hint: ${e.hint}`)
    expect(renderExpect('model-sugar')).toContain('替代')
    expect(renderExpect('model-sugar')).toContain('state')
  })

  it('mutation self-proof: renderExpect follows a runtime hint edit (table-only, no hardcoded branches)', () => {
    const live = negativeEntries()
    const target = live.find((e) => e.id === 'class-obj')!
    const original = target.hint
    try {
      target.hint = 'MUTATED-HINT-PROBE'
      expect(renderExpect('class-obj')).toContain('MUTATED-HINT-PROBE')
    } finally {
      target.hint = original
    }
    expect(renderExpect('class-obj')).not.toContain('MUTATED-HINT-PROBE')
    expect(renderExpect('class-obj')).toContain(original)
  })

  it('dsl-spec §2 ↔ NEGATIVE_ENTRIES consistency (row set + id order pinned; copy authored in code)', () => {
    const rows = parseSpecTable()
    expect(rows.length).toBe(9)
    const entries = NEGATIVE_ENTRIES
    expect(specRowIds(rows)).toEqual(entries.map((e) => e.id)) // canonical ids read from the Id column
    for (const [i, e] of entries.entries()) {
      // the anchor is the id, never the wording (D24)
      expect(rows[i][0].replace(/`/g, '')).toBe(e.id)
      // descriptive columns must carry content; their wording is free to evolve
      expect(rows[i][1].length).toBeGreaterThan(0)
      expect(rows[i][2].length).toBeGreaterThan(0)
      expect(rows[i][3].length).toBeGreaterThan(0)
      // user-facing Chinese copy lives in code and is never read back from the doc
      expect(e.message.length).toBeGreaterThan(0)
      expect(e.hint.length).toBeGreaterThan(0)
    }
  })

  it('diag() constructs a Diag from code + entry fields', () => {
    const e = NEGATIVE_ENTRIES[0]
    const d = diag(e.code, e.message, e.hint)
    expect(d).toEqual({ code: 101, message: e.message, hint: e.hint })
  })

  it('renderExpect throws on an unknown id (fail-closed)', () => {
    expect(() => renderExpect('no-such-entry')).toThrow(/no-such-entry/)
  })
})
