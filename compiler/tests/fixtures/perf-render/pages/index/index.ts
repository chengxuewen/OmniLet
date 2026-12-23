import { reactive } from 'omnilet'

const bars: { id: number; label: string; h: number }[] = []
for (let i = 0; i < 1500; i++) {
  bars.push({ id: i, label: String(i % 100), h: (i % 90) + 10 })
}

const state = reactive({ ready: true, bars })

export default { state, methods: {}, onLoad() {} }
