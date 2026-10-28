// Slice-2 Task 5: runtime expression evaluator — COPY of src/expr.ts grammar
// (tokenizer + ExprParser), trimmed to what evaluation needs (no TableRow /
// validateExpr / collectPaths — those are compile-side table concerns), plus
// evaluate() over the parsed node.
//
// SYNC OBLIGATION = one-way contract test (src/web-expr.test.ts Step-4
// describe): every expression the compile side accepts must evaluate to the
// same value here. Copy, not import: src/ is compile-time, runtime/ ships in
// the vendor bundle — an import across would drag node:fs into the product.
// Grammar = dsl-spec §1 whitelist exactly (data reads / arithmetic / compare /
// ternary; no calls, no `?.`/`??`); failure reasons carry "whitelist" so the
// contract test's regexes stay meaningful.

export type ExprNode =
  | { nt: 'path'; parts: string[] }
  | { nt: 'lit'; lit: 'string' | 'number' | 'boolean' | 'null'; text: string }
  | { nt: 'bin'; op: string; l: ExprNode; r: ExprNode }
  | { nt: 'log'; op: '&&' | '||'; l: ExprNode; r: ExprNode }
  | { nt: 'un'; op: string; e: ExprNode }
  | { nt: 'cond'; test: ExprNode; yes: ExprNode; no: ExprNode }

type Tok = { k: 'id' | 'num' | 'str' | 'punc'; v: string }

// Longest-match first; identical list to src/expr.ts — rejected constructs
// (??, ?., =, [, {, backtick) still tokenize so failures name them precisely.
const PUNCS = [
  '===', '!==', '==', '!=', '<=', '>=', '&&', '||', '??', '?.',
  '(', ')', '[', ']', '{', '}', ',', '.', ':', '?',
  '+', '-', '*', '/', '%', '!', '=', '<', '>',
]

function tokenize(src: string): Tok[] | string {
  const toks: Tok[] = []
  let i = 0
  while (i < src.length) {
    const c = src[i]!
    if (c === ' ' || c === '\t' || c === '\n' || c === '\r') {
      i++
      continue
    }
    if (c === '`') return 'template literal not in whitelist'
    if (c === "'" || c === '"') {
      const end = src.indexOf(c, i + 1)
      if (end < 0) return 'unterminated string literal'
      toks.push({ k: 'str', v: src.slice(i, end + 1) })
      i = end + 1
      continue
    }
    const id = /^[A-Za-z_$][A-Za-z0-9_$]*/.exec(src.slice(i))
    if (id) {
      toks.push({ k: 'id', v: id[0] })
      i += id[0].length
      continue
    }
    const num = /^(?:\d+(?:\.\d*)?|\.\d+)/.exec(src.slice(i))
    if (num) {
      toks.push({ k: 'num', v: num[0] })
      i += num[0].length
      continue
    }
    const punc = PUNCS.find((p) => src.startsWith(p, i))
    if (punc) {
      toks.push({ k: 'punc', v: punc })
      i += punc.length
      continue
    }
    return `unexpected character '${c}' in expression`
  }
  return toks
}

// 'this' joins the rejection set (same ruling as src/expr.ts): expressions must
// never reach instance state — data flows only through the page data paths.
const RESERVED_WORDS = new Set(['in', 'instanceof', 'new', 'typeof', 'void', 'delete', 'await', 'yield', 'this'])

class ExprParser {
  private pos = 0
  constructor(private readonly toks: Tok[]) {}

  parse(): ExprNode | null {
    const node = this.ternary()
    if (node && this.pos < this.toks.length) this.die(`unexpected '${this.toks[this.pos]!.v}'`)
    return node
  }

  private peek(): Tok | undefined {
    return this.toks[this.pos]
  }
  private isPunc(...vs: string[]): boolean {
    const t = this.peek()
    return !!t && t.k === 'punc' && vs.includes(t.v)
  }
  private eat(_v: string): void {
    this.pos++
  }
  private die(reason: string): never {
    throw reason
  }

  private ternary(): ExprNode {
    const test = this.or()
    if (this.isPunc('?')) {
      this.eat('?')
      const yes = this.ternary()
      if (!this.isPunc(':')) this.die("ternary ':' missing")
      this.eat(':')
      return { nt: 'cond', test, yes, no: this.ternary() }
    }
    return test
  }
  private or(): ExprNode {
    let l = this.and()
    while (this.isPunc('||')) {
      this.eat('||')
      l = { nt: 'log', op: '||', l, r: this.and() }
    }
    return l
  }
  private and(): ExprNode {
    let l = this.equality()
    while (this.isPunc('&&')) {
      this.eat('&&')
      l = { nt: 'log', op: '&&', l, r: this.equality() }
    }
    return l
  }
  private equality(): ExprNode {
    let l = this.relational()
    while (this.isPunc('==', '===', '!=', '!==')) {
      const op = this.peek()!.v
      this.eat(op)
      l = { nt: 'bin', op, l, r: this.relational() }
    }
    if (this.isPunc('=', '??')) this.die(this.isPunc('??') ? 'nullish ?? not in whitelist' : 'assignment not in whitelist')
    return l
  }
  private relational(): ExprNode {
    let l = this.additive()
    while (this.isPunc('<', '<=', '>', '>=')) {
      const op = this.peek()!.v
      this.eat(op)
      l = { nt: 'bin', op, l, r: this.additive() }
    }
    return l
  }
  private additive(): ExprNode {
    let l = this.multiplicative()
    while (this.isPunc('+', '-')) {
      const op = this.peek()!.v
      this.eat(op)
      l = { nt: 'bin', op, l, r: this.multiplicative() }
    }
    return l
  }
  private multiplicative(): ExprNode {
    let l = this.unary()
    while (this.isPunc('*', '/', '%')) {
      const op = this.peek()!.v
      this.eat(op)
      l = { nt: 'bin', op, l, r: this.unary() }
    }
    return l
  }
  private unary(): ExprNode {
    if (this.isPunc('!', '-', '+')) {
      const op = this.peek()!.v
      this.eat(op)
      return { nt: 'un', op, e: this.unary() }
    }
    const t = this.peek()
    if (t?.k === 'id' && RESERVED_WORDS.has(t.v)) this.die(`'${t.v}' not in whitelist`)
    return this.postfix()
  }
  private postfix(): ExprNode {
    let base = this.primary()
    for (;;) {
      if (this.isPunc('.')) {
        this.eat('.')
        const p = this.peek()
        if (!p || p.k !== 'id') this.die('property name expected after .')
        this.eat(p.v)
        base = base.nt === 'path' ? { nt: 'path', parts: [...base.parts, p.v] } : this.die('member access on non-path')
        continue
      }
      if (this.isPunc('?.')) this.die('optional chaining not in whitelist')
      if (this.isPunc('(')) this.die('function call not in whitelist')
      if (this.isPunc('[')) this.die('computed access not in whitelist')
      return base
    }
  }
  private primary(): ExprNode {
    const t = this.peek()
    if (!t) this.die('expression ended unexpectedly')
    if (t.k === 'num') {
      this.eat(t.v)
      return { nt: 'lit', lit: 'number', text: t.v }
    }
    if (t.k === 'str') {
      this.eat(t.v)
      return { nt: 'lit', lit: 'string', text: t.v.slice(1, -1) }
    }
    if (t.k === 'id') {
      this.eat(t.v)
      if (t.v === 'true' || t.v === 'false') return { nt: 'lit', lit: 'boolean', text: t.v }
      if (t.v === 'null') return { nt: 'lit', lit: 'null', text: t.v }
      return { nt: 'path', parts: [t.v] }
    }
    if (t.v === '(') {
      this.eat('(')
      if (this.isPunc(')')) this.die('empty parens')
      const inner = this.ternary()
      if (!this.isPunc(')')) this.die("closing ')' missing")
      return inner
    }
    if (t.v === '{') this.die('object literal not in whitelist')
    if (t.v === '[') this.die('array literal not in whitelist')
    if (t.v === ',') this.die('comma sequence not in whitelist')
    this.die(`unexpected '${t.v}'`)
  }
}

function parse(raw: string): ExprNode {
  const toks = tokenize(raw)
  if (typeof toks === 'string') throw toks
  const node = new ExprParser(toks).parse()
  if (!node) throw 'empty expression'
  return node
}

/** Evaluate one dsl-spec §1 expression against a scope. Throws (never returns
 *  undefined-by-rejection) on anything outside the whitelist grammar; missing
 *  data paths evaluate to undefined (the template renders empty, same as the
 *  wechat runtime). for-alias scope = extra scope keys bound by the dom-adapter
 *  (`data-for-item`/`data-for-index` names). */
export function evalExpr(raw: string, scope: Record<string, unknown>): unknown {
  return evaluate(parse(raw), scope)
}

function evaluate(node: ExprNode, scope: Record<string, unknown>): unknown {
  switch (node.nt) {
    case 'path': {
      let v: unknown = scope
      for (const part of node.parts) {
        if (v === null || v === undefined) return undefined
        v = (v as Record<string, unknown>)[part]
      }
      return v
    }
    case 'lit':
      switch (node.lit) {
        case 'string':
          return node.text
        case 'number':
          return Number(node.text)
        case 'boolean':
          return node.text === 'true'
        case 'null':
          return null
      }
      break
    case 'bin': {
      const l = evaluate(node.l, scope)
      const r = evaluate(node.r, scope)
      switch (node.op) {
        case '+':
          return (l as number) + (r as number)
        case '-':
          return (l as number) - (r as number)
        case '*':
          return (l as number) * (r as number)
        case '/':
          return (l as number) / (r as number)
        case '%':
          return (l as number) % (r as number)
        case '==':
          return l == r // eslint-disable-line eqeqeq — loose equality is a listed row (dsl-spec §1)
        case '===':
          return l === r
        case '!=':
          return l != r // eslint-disable-line eqeqeq
        case '!==':
          return l !== r
        case '<':
          return (l as number) < (r as number)
        case '<=':
          return (l as number) <= (r as number)
        case '>':
          return (l as number) > (r as number)
        case '>=':
          return (l as number) >= (r as number)
      }
      throw `operator '${node.op}' not in whitelist`
    }
    case 'log': {
      const l = evaluate(node.l, scope)
      return node.op === '&&' ? (l ? evaluate(node.r, scope) : l) : (l ? l : evaluate(node.r, scope))
    }
    case 'un': {
      const v = evaluate(node.e, scope)
      switch (node.op) {
        case '!':
          return !v
        case '-':
          return -(v as number)
        case '+':
          return +(v as number)
      }
      throw `operator '${node.op}' not in whitelist`
    }
    case 'cond':
      return evaluate(node.test, scope) ? evaluate(node.yes, scope) : evaluate(node.no, scope)
  }
}
