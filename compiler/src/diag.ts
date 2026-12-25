// Negative entries AS DATA (T4); copy source reversed by D24: THIS file is the single source of
// the Chinese user-facing copy (message / hint) the compiler prints to DSL authors.
// docs/contracts/dsl-spec.md §2 keeps the row set + order contract and names each entry by its stable id;
// its columns are English descriptions, not the copy source.
// SYNC OBLIGATION (dsl-spec §2 footer): a new negative entry = dsl-spec revision (new id + row)
// + a row here (next code in its family) + goldens (T9).
import type { Diag } from './types'

export type NegativeFamily = 'form-negative' | 'whitelist-escape'

export type NegativeEntry = {
  /** stable id — the spec↔data anchor; docs/contracts/dsl-spec.md §2 Id column names it, order derived there */
  id: string
  /** Chinese surface name of the forbidden form — human reference only; the spec↔data anchor is
   *  the `id` column since D24 (nothing consumes this field). */
  form: string
  family: NegativeFamily
  /** 1xx form-negative / 2xx whitelist-escape (3xx table-gate T5, 4xx manifest later) */
  code: number
  message: string
  hint: string
}

const NEGATIVES: NegativeEntry[] = [
  {
    id: 'dynamic-component',
    form: '运行时拼接组件名',
    family: 'form-negative',
    code: 101,
    message: '静态编译（D10-2）无法穷举',
    hint: '替代：条件分支 `<view v-if>` 全枚举',
  },
  {
    id: 'func-macro',
    form: '函数式子组件宏',
    family: 'form-negative',
    code: 102,
    message: '破坏静态可翻译性',
    hint: '替代：组件 props + slot',
  },
  {
    id: 'dynamic-include',
    form: '跨文件动态 include',
    family: 'form-negative',
    code: 103,
    message: '同上',
    hint: '替代：显式 import 组件',
  },
  {
    id: 'iframe',
    form: '<iframe>',
    family: 'form-negative',
    code: 104,
    message: '双渲染路径语义不可对齐（标准模式=iframe / HMI 模式=OSR 实例，行为差异泄漏）',
    hint: '替代：`<web-view src>`（D13-1；自动翻译+告警为 Web 切片起的目标行为，编译器切片 1 = 报错保守版）',
  },
  {
    id: 'model-sugar',
    form: 'model:',
    family: 'whitelist-escape',
    code: 201,
    message: '单向数据流（2c 裁决；双线程无同步回写通道）',
    hint: '替代：逻辑层 state 单向赋值 + computed；输入回显走事件 handler',
  },
  {
    id: 'class-obj',
    form: ':class',
    family: 'whitelist-escape',
    code: 202,
    message: 'Vue 全保真 = 运行时归约需求（uni-app 双代背包 177KB runtime fork 的长尾清单实证）',
    hint: '替代：三元拼字符串或静态 class + script 层切换 class 名',
  },
  {
    id: 'vfor-proto',
    form: 'v-for 解构三元组',
    family: 'whitelist-escape',
    code: 203,
    message: '微信 wx:for 无对位；静态穷举域外',
    hint: '替代：`(item, index)` 两元；数据先在 script 层整形',
  },
  {
    id: 'ts-unerasurable',
    form: 'TS 不可擦除语法',
    family: 'whitelist-escape',
    code: 204,
    message: '类型剥除内核（erasableSyntaxOnly 纪律）不编译它们，降级会产运行时代码破坏"逻辑层纯 TS 即真相"',
    hint: '替代：const 对象字面量 / 顶层函数',
  },
  {
    id: 'handler-form',
    form: 'handler 非标识符',
    family: 'whitelist-escape',
    code: 205,
    message: '事件表静态提取的前提',
    hint: '替代：具名方法，复杂逻辑进方法体',
  },
]

/** Live table reference — mutation-visible by design (diag.test.ts self-proof). */
export function negativeEntries(): NegativeEntry[] {
  return NEGATIVES
}

export const NEGATIVE_ENTRIES: readonly NegativeEntry[] = NEGATIVES

/** Expected golden error text for a negative id; pure table render, no per-id branches. */
export function renderExpect(id: string): string {
  const e = NEGATIVES.find((x) => x.id === id)
  if (!e) throw new Error(`renderExpect: unknown negative id '${id}'`)
  return `${e.code} ${e.message} hint: ${e.hint}`
}

export function diag(code: number, message: string, hint: string, loc?: Diag['loc']): Diag {
  return { code, message, hint, ...(loc ? { loc } : {}) }
}

/** HMI static-target diagnostics (Track H D2): separate from the §2 negative table,
 *  which stays pinned to its 9 authored form entries. */
export type HmiDiagCode = 215 | 216 | 217 | 218 | 219

export const HMI_DIAGNOSTICS: Record<HmiDiagCode, { message: string; hint: string }> = {
  215: {
    message: 'HMI 静态目标不支持动态结构',
    hint: '替代：移除 v-if/v-for/插值/事件，只保留静态模板与静态属性',
  },
  216: {
    message: 'HMI 静态样式子集不支持该选择器/声明/取值',
    hint: '替代：只用 tag/.class/tag.class 选择器和整数 px 子集（颜色 #rgb/#rrggbb、solid 边框、正整数 font-size）',
  },
  217: {
    message: 'HMI 元素缺少显式 width/height',
    hint: '替代：为每个非根元素声明正整数 px 的 width 和 height',
  },
  218: {
    message: 'HMI 文本必须是 1..256 字节可打印 ASCII',
    hint: '替代：改用 0x20..0x7E 的 ASCII 文本并控制在 256 字节以内；真字体排版属 D3',
  },
  219: {
    message: 'HMI 布局要求整数 px 且主轴线不得溢出',
    hint: '替代：使用整数 px/rpx（换算后为整数），保证子元素主轴尺寸加 gap 不超过容器内容尺寸，边框宽度在 1..=min(width,height) 内',
  },
}

export function hmiDiag(code: HmiDiagCode, detail: string, loc?: Diag['loc']): Diag {
  const entry = HMI_DIAGNOSTICS[code]
  const message = detail ? `${entry.message}：${detail}` : entry.message
  return diag(code, message, entry.hint, loc)
}
