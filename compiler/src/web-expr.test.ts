// Slice-2 Task 5: runtime/web expr-evaluator — the compile-side whitelist
// grammar (src/expr.ts) must evaluate IDENTICALLY at runtime (spec §3.1: same
// author grammar; the runtime evaluator is the compile-time whitelist's equal,
// one-way contract = the Step-4 describe below).
import { describe, expect, it } from 'vitest'
import { parseExpr } from './expr'
import { evalExpr } from '../runtime/web/expr-evaluator'

describe('runtime expr-evaluator (dsl-spec §1 grammar)', () => {
  it('path / arithmetic / comparison / ternary / literals', async () => {
    const { evalExpr } = await import('../runtime/web/expr-evaluator')
    const scope = { count: 3, list: ['a', 'b'], item: 'a', ready: true }
    expect(evalExpr('count', scope)).toBe(3)
    expect(evalExpr('count + 1', scope)).toBe(4)
    expect(evalExpr('count * 2 >= 6', scope)).toBe(true)
    expect(evalExpr("ready ? 'y' : 'n'", scope)).toBe('y')
    expect(evalExpr('item', scope)).toBe('a')
    expect(evalExpr('!ready', scope)).toBe(false)
  })
  it('one-way contract: every compile-accepted sample evaluates; call/optional-chain rejected', async () => {
    const { evalExpr } = await import('../runtime/web/expr-evaluator')
    expect(() => evalExpr('foo(1)', {})).toThrow(/call|whitelist/i)
    expect(() => evalExpr('a?.b', {})).toThrow(/whitelist|chaining/i)
    expect(() => evalExpr('a ?? b', {})).toThrow(/whitelist/i)
  })
})

// One-way contract (compile >= runtime): ten positive samples, one per
// wechat.ts exprWhitelist row (Identifier..ConditionalExpression, dsl-spec §1),
// each asserted BOTH parse-accepted on the compile side AND evaluated to a
// hand-computed value at runtime; three negatives (call / ?. / ??) rejected on
// BOTH sides. The runtime copy drifting from the grammar reddens here.
describe('one-way contract: compile whitelist == runtime evaluator grammar', () => {
  const scope = { count: 3, item: { name: 'a' }, ready: true, list: ['a', 'b'] }
  // [expr, expected] — the ten whitelist rows in table order
  const SAMPLES: [string, unknown][] = [
    ['count', 3], // Identifier
    ['item.name', 'a'], // MemberExpression
    ["'y'", 'y'], // StringLiteral
    ['1.5', 1.5], // NumericLiteral
    ['true', true], // BooleanLiteral
    ['null', null], // NullLiteral
    ['count * 2 >= 6', true], // BinaryExpression
    ['ready && count > 0', true], // LogicalExpression
    ['!ready', false], // UnaryExpression
    ["ready ? 'y' : 'n'", 'y'], // ConditionalExpression
  ]
  it('every compile-accepted sample evaluates to the hand-computed value', () => {
    for (const [expr, expected] of SAMPLES) {
      expect(parseExpr(expr).ok, expr).toBe(true)
      expect(evalExpr(expr, scope), expr).toEqual(expected)
    }
  })
  it('negatives rejected on BOTH sides (call / optional chain / nullish)', () => {
    for (const bad of ['foo(1)', 'a?.b', 'a ?? b']) {
      expect(parseExpr(bad).ok, bad).toBe(false)
      expect(() => evalExpr(bad, scope), bad).toThrow(/whitelist/)
    }
  })
})
