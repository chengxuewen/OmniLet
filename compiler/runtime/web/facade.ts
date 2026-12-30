// Slice-2 Task 5: web facade — the SAME dsl-spec §1 four author words as the
// wechat facade (inherited from the removed wechat facade), on the same §10 three-primitive standard
// tier (@vue/reactivity): observe = effect() tracking, write = proxy set trap,
// flush = the dom-adapter's microtask batch (Task 6). The emitted require head
// binds only the names the author actually imports; effect/toRaw are internals
// consumed by the adapter side, NOT author vocabulary.
export { reactive, ref, computed, watch } from '@vue/reactivity'
// internals consumed by the web adapter (NOT author vocabulary — dsl-spec §1):
export { effect, toRaw } from '@vue/reactivity'

export { getPerfMetrics, resetPerfMetrics } from './perf'
