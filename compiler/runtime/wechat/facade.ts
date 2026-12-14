// Task 11 (compile-slice1): wechat facade — dsl-spec §1 facade word list on the §10 three primitives.
// Standard tier = @vue/reactivity (spec §10: "the standard tier implements the three primitives with @vue/reactivity"):
//   observe (registering observations) = effect() dependency tracking — every property read made
//           inside the tracked scope registers that path as a subscriber;
//   write   (marking dirty)            = the reactive() proxy set trap — markDirty + trigger;
//   flush   (notifying the turn)       = the microtask batch in adapter.createPage — one setData
//           per tick (Task-1 ruling: once per tick), dirty snapshot handed to
//           the Component scheduler.
// The lite tier / container-side Rust trait slot-in (spec §10) replace THIS module only;
// author-visible names stay exactly the §1 four words.
export { reactive, ref, computed, watch } from '@vue/reactivity'
// internals consumed by adapter.ts (NOT author vocabulary — dsl-spec §1; the
// emitted require head only binds the names the author actually imports):
export { effect, toRaw } from '@vue/reactivity'
