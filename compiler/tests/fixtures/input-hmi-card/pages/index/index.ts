import { reactive } from 'omnilet'
const state = reactive({
  first: '',
  second: '',
  inputCount: 0,
  confirmCount: 0,
  focusCount: 0,
  blurCount: 0,
  lastEvent: '',
  lastValue: '',
})
export default {
  state,
  methods: {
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
  },
  onLoad() {},
}
