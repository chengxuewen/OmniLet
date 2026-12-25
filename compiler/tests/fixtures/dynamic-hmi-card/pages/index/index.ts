import { reactive } from 'omnilet'

const state = reactive({
  count: 0,
  show: true,
  title: 'Hello',
  list: [{ id: 'a', name: 'A' }],
})

export default {
  state,
  methods: {
    inc() { state.count++ },
    add() { state.list.push({ id: 'b', name: 'B' }) },
    remove() { state.list.pop() },
  },
  onLoad() {},
}
