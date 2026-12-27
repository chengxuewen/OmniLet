import { reactive, ref, computed, watch } from 'omnilet'

const state = reactive({
  activeSection: 'layout',
  count: 0,
  tapCount: 0,
  clickEcho: 'none',
  showPanel: true,
  items: [{ id: 'item-1', name: 'Alpha' }, { id: 'item-2', name: 'Beta' }],
  nextItemId: 3,
  itemCount: 2,
  first: '',
  second: '',
  inputCount: 0,
  confirmCount: 0,
  focusCount: 0,
  blurCount: 0,
  lastEvent: '',
  lastValue: '',
  updatesCount: 0,
  updateNote: 'ready',
  watchLog: 'waiting',
})

const counter = ref(7)
const doubled = computed(() => state.count * 2)
state.counter = counter
state.doubled = doubled

watch(
  () => state.count,
  (nv, ov) => {
    state.watchLog = String(ov) + ' -> ' + String(nv)
  },
)

export default {
  state,
  methods: {
    selectLayout() { state.activeSection = 'layout' },
    selectText() { state.activeSection = 'text' },
    selectButtons() { state.activeSection = 'buttons' },
    selectLists() { state.activeSection = 'lists' },
    selectState() { state.activeSection = 'state' },
    selectInput() { state.activeSection = 'input' },
    selectUpdates() { state.activeSection = 'updates' },
    incButton() {
      state.tapCount++
      state.clickEcho = 'increment'
    },
    resetButton() {
      state.tapCount = 0
      state.clickEcho = 'reset'
    },
    echoButton() {
      state.clickEcho = 'tapped'
    },
    addItem() {
      state.items.push({ id: 'item-' + String(state.nextItemId), name: 'Item ' + String(state.nextItemId) })
      state.nextItemId++
      state.itemCount = state.items.length
    },
    removeItem() {
      state.items.pop()
      state.itemCount = state.items.length
    },
    togglePanel() {
      state.showPanel = !state.showPanel
    },
    incState() {
      state.count++
    },
    bumpRef() {
      counter.value++
    },
    resetState() {
      state.count = 0
      counter.value = 0
    },
    onFirstInput(ev) {
      state.inputCount++
      state.lastEvent = 'input'
      state.lastValue = ev.value
      state.first = ev.value
    },
    onFirstConfirm(ev) {
      state.confirmCount++
      state.lastEvent = 'confirm'
      state.lastValue = ev.value
    },
    onFirstFocus(ev) {
      state.focusCount++
      state.lastEvent = 'focus'
      state.lastValue = ev.value
    },
    onFirstBlur(ev) {
      state.blurCount++
      state.lastEvent = 'blur'
      state.lastValue = ev.value
    },
    onSecondInput(ev) {
      state.inputCount++
      state.lastEvent = 'input'
      state.lastValue = ev.value
      state.second = ev.value
    },
    onSecondConfirm(ev) {
      state.confirmCount++
      state.lastEvent = 'confirm'
      state.lastValue = ev.value
    },
    onSecondFocus(ev) {
      state.focusCount++
      state.lastEvent = 'focus'
      state.lastValue = ev.value
    },
    onSecondBlur(ev) {
      state.blurCount++
      state.lastEvent = 'blur'
      state.lastValue = ev.value
    },
    tickUpdate() {
      state.updatesCount++
      state.updateNote = 'tick ' + String(state.updatesCount)
    },
    resetUpdates() {
      state.updatesCount = 0
      state.updateNote = 'reset'
    },
  },
  onLoad() {},
}
