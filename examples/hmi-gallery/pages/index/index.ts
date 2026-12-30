import { reactive, ref, computed, watch, getPerfMetrics, resetPerfMetrics } from 'omnilet'

const state = reactive({
  activeGroup: 'functional',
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
  transformAngle: 0,
  transformAnimating: false,
  stressShapes: 1,
  stressCount: 32,
  stressPhase: 0,
  stressAnimating: false,
  hudText: 'HUD idle',
  hudEnabled: true,
  pointerStatus: 'Pointer: idle',
  pointerHover: 0,
  pointerPressed: 0,
  pointerX: 0,
  pointerY: 0,
  pointerDownX: 0,
  pointerDownY: 0,
  pointerDx: 0,
  pointerDy: 0,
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

let transformCtx = null
let transformWidth = 0
let transformHeight = 0
let transformRafId = 0
let stressCtx = null
let stressWidth = 0
let stressHeight = 0
let stressRafId = 0
let stressLastHudTs = -1
let pointerCtx = null
let pointerWidth = 0
let pointerHeight = 0

function formatHudNumber(value) {
  if (value === null || typeof value !== 'number' || !isFinite(value)) return 'n/a'
  return String(Math.round(value * 100) / 100)
}

function formatHudPair(p50, p95) {
  const a = formatHudNumber(p50)
  const b = formatHudNumber(p95)
  if (a === 'n/a' && b === 'n/a') return 'n/a'
  return a + '/' + b + 'ms'
}

function formatHudMetrics(metrics) {
  const m = metrics || {}
  return 'HUD ' + String(m.mode || 'native') + '/' + String(m.backend || 'hmi-cpu-skia')
    + ' ' + String(Math.round(Number(m.width) || 0)) + 'x' + String(Math.round(Number(m.height) || 0))
    + '@' + formatHudNumber(m.dpr)
    + ' FPS ' + formatHudNumber(m.fps)
    + ' frame ' + formatHudPair(m.frameMsP50, m.frameMsP95)
    + ' work ' + formatHudPair(m.workMsP50, m.workMsP95)
    + ' render ' + formatHudPair(m.renderMsP50, m.renderMsP95)
    + ' raster ' + formatHudPair(m.rasterMsP50, m.rasterMsP95)
}

function resetSurface(ctx, width, height) {
  ctx.setTransform(1, 0, 0, 1, 0, 0)
  ctx.clearRect(0, 0, width, height)
}

function drawHelloCanvas(ctx, width, height) {
  resetSurface(ctx, width, height)
  ctx.fillStyle = '#0f172a'
  ctx.fillRect(0, 0, width, height)
  const cx = width / 2
  const cy = height * 0.42
  const radius = Math.min(width, height) * 0.26
  const grad = ctx.createRadialGradient(cx - radius * 0.25, cy - radius * 0.25, radius * 0.08, cx, cy, radius)
  grad.addColorStop(0, '#67e8f9')
  grad.addColorStop(0.55, '#6366f1')
  grad.addColorStop(1, '#a855f7')
  ctx.fillStyle = grad
  ctx.beginPath()
  ctx.arc(cx, cy, radius, 0, Math.PI * 2)
  ctx.fill()
  ctx.strokeStyle = '#e0e7ff'
  ctx.lineWidth = 4
  ctx.beginPath()
  ctx.arc(cx, cy, radius + 14, 0, Math.PI * 2)
  ctx.stroke()
  const titleSize = width < 420 ? 26 : 42
  ctx.font = 'bold ' + String(titleSize) + 'px OmniLet Sans'
  ctx.textAlign = 'center'
  ctx.textBaseline = 'middle'
  ctx.fillStyle = '#ffffff'
  ctx.fillText('HELLO CANVAS', cx, height * 0.78)
  ctx.font = '16px OmniLet Sans'
  ctx.fillStyle = '#cbd5e1'
  ctx.fillText('OmniLet Canvas 2D subset', cx, height * 0.86)
}

function drawColorsCanvas(ctx, width, height) {
  resetSurface(ctx, width, height)
  ctx.fillStyle = '#ffffff'
  ctx.fillRect(0, 0, width, height)
  const pad = width * 0.06
  const tileW = (width - pad * 3) / 2
  const tileH = height * 0.22
  ctx.fillStyle = '#2563eb'
  ctx.fillRect(pad, pad, tileW, tileH)
  ctx.fillStyle = 'rgba(220, 38, 38, 0.55)'
  ctx.fillRect(pad + tileW + pad, pad, tileW, tileH)
  const linear = ctx.createLinearGradient(pad, pad * 2 + tileH, pad + tileW, pad * 2 + tileH * 2)
  linear.addColorStop(0, '#f97316')
  linear.addColorStop(0.5, '#eab308')
  linear.addColorStop(1, '#22c55e')
  ctx.fillStyle = linear
  ctx.fillRect(pad, pad * 2 + tileH, tileW, tileH)
  const radial = ctx.createRadialGradient(
    width * 0.72, pad * 2 + tileH * 1.5, 6,
    width * 0.72, pad * 2 + tileH * 1.5, tileW * 0.58,
  )
  radial.addColorStop(0, '#ffffff')
  radial.addColorStop(0.35, '#38bdf8')
  radial.addColorStop(1, '#1e3a8a')
  ctx.fillStyle = radial
  ctx.fillRect(pad + tileW + pad, pad * 2 + tileH, tileW, tileH)
  const strokeGrad = ctx.createLinearGradient(pad, 0, width - pad, 0)
  strokeGrad.addColorStop(0, '#7c3aed')
  strokeGrad.addColorStop(1, '#06b6d4')
  ctx.strokeStyle = strokeGrad
  ctx.lineWidth = 8
  ctx.beginPath()
  ctx.roundRect(pad, height * 0.68, width - pad * 2, height * 0.22, 18)
  ctx.stroke()
  ctx.fillStyle = 'rgba(15, 23, 42, 0.85)'
  ctx.fillRect(pad + 16, height * 0.72, (width - pad * 2) * 0.45, height * 0.14)
}

function drawPathsCanvas(ctx, width, height) {
  resetSurface(ctx, width, height)
  ctx.fillStyle = '#ffffff'
  ctx.fillRect(0, 0, width, height)
  const s = Math.min(width, height)
  const x = width * 0.12
  const y = height * 0.15
  ctx.fillStyle = 'rgba(37, 99, 235, 0.18)'
  ctx.strokeStyle = '#1d4ed8'
  ctx.lineWidth = 5
  ctx.beginPath()
  ctx.arc(x + s * 0.14, y + s * 0.12, s * 0.12, 0, Math.PI * 2)
  ctx.fill()
  ctx.stroke()
  ctx.fillStyle = 'rgba(16, 185, 129, 0.22)'
  ctx.strokeStyle = '#047857'
  ctx.lineWidth = 4
  ctx.beginPath()
  ctx.ellipse(width * 0.56, y + s * 0.13, s * 0.16, s * 0.09, 0.2, 0, Math.PI * 2)
  ctx.fill()
  ctx.stroke()
  ctx.fillStyle = '#f59e0b'
  ctx.strokeStyle = '#b45309'
  ctx.lineWidth = 3
  ctx.beginPath()
  ctx.roundRect(x, height * 0.42, s * 0.32, s * 0.18, 14)
  ctx.fill()
  ctx.stroke()
  ctx.strokeStyle = '#7c3aed'
  ctx.lineWidth = 6
  ctx.lineCap = 'round'
  ctx.lineJoin = 'round'
  ctx.beginPath()
  ctx.moveTo(x, height * 0.78)
  ctx.bezierCurveTo(width * 0.36, height * 0.58, width * 0.48, height * 0.92, width * 0.62, height * 0.74)
  ctx.quadraticCurveTo(width * 0.76, height * 0.58, width * 0.88, height * 0.78)
  ctx.stroke()
  ctx.setLineDash([12, 8])
  ctx.strokeStyle = '#dc2626'
  ctx.lineWidth = 4
  ctx.beginPath()
  ctx.moveTo(x, height * 0.9)
  ctx.lineTo(width * 0.88, height * 0.9)
  ctx.stroke()
  ctx.setLineDash([])
  ctx.lineCap = 'square'
  ctx.lineJoin = 'bevel'
  ctx.strokeStyle = '#0f766e'
  ctx.lineWidth = 8
  ctx.beginPath()
  ctx.moveTo(width * 0.68, height * 0.36)
  ctx.lineTo(width * 0.78, height * 0.5)
  ctx.lineTo(width * 0.88, height * 0.36)
  ctx.stroke()
}

function paintTransformCanvas() {
  const ctx = transformCtx
  if (!ctx) return
  const width = transformWidth
  const height = transformHeight
  resetSurface(ctx, width, height)
  ctx.fillStyle = '#f8fafc'
  ctx.fillRect(0, 0, width, height)
  ctx.save()
  ctx.translate(width * 0.22, height * 0.32)
  ctx.rotate(Math.PI / 12)
  ctx.scale(1.2, 0.8)
  ctx.fillStyle = '#93c5fd'
  ctx.fillRect(-width * 0.08, -height * 0.08, width * 0.18, height * 0.18)
  ctx.restore()
  ctx.save()
  ctx.beginPath()
  ctx.arc(width * 0.55, height * 0.34, height * 0.2, 0, Math.PI * 2)
  ctx.clip()
  for (let i = 0; i < 8; i++) {
    ctx.fillStyle = i % 2 === 0 ? '#f97316' : '#fde68a'
    ctx.fillRect(width * 0.35, height * 0.12 + i * height * 0.055, width * 0.42, height * 0.055)
  }
  ctx.restore()
  ctx.save()
  ctx.translate(width * 0.66, height * 0.68)
  ctx.rotate((state.transformAngle * Math.PI) / 180)
  const grad = ctx.createLinearGradient(-40, -40, 40, 40)
  grad.addColorStop(0, '#2563eb')
  grad.addColorStop(1, '#10b981')
  ctx.fillStyle = grad
  ctx.fillRect(-38, -38, 76, 76)
  ctx.restore()
  ctx.strokeStyle = '#334155'
  ctx.lineWidth = 2
  ctx.beginPath()
  ctx.moveTo(width * 0.08, height * 0.84)
  ctx.lineTo(width * 0.92, height * 0.84)
  ctx.moveTo(width * 0.08, height * 0.1)
  ctx.lineTo(width * 0.08, height * 0.84)
  ctx.stroke()
  if (state.transformAnimating && transformRafId === 0) {
    transformRafId = requestAnimationFrame(function () {
      transformRafId = 0
      if (!state.transformAnimating || !transformCtx) return
      state.transformAngle = (state.transformAngle + 15) % 360
      paintTransformCanvas()
    })
  }
}

function drawTransformCanvas(ev) {
  transformCtx = ev.ctx
  transformWidth = ev.width
  transformHeight = ev.height
  paintTransformCanvas()
}

function drawFontCanvas(ctx, width, height) {
  resetSurface(ctx, width, height)
  ctx.fillStyle = '#ffffff'
  ctx.fillRect(0, 0, width, height)
  const pad = width * 0.08
  ctx.fillStyle = '#111827'
  ctx.textAlign = 'left'
  ctx.textBaseline = 'top'
  ctx.font = '24px OmniLet Sans'
  ctx.fillText('Regular 24px OmniLet Sans', pad, height * 0.12)
  ctx.font = 'bold 24px OmniLet Sans'
  ctx.fillText('Bold 24px OmniLet Sans', pad, height * 0.25)
  ctx.font = '32px OmniLet Sans'
  ctx.fillStyle = '#2563eb'
  ctx.fillText('Fill text 32px', pad, height * 0.4)
  ctx.font = 'bold 32px OmniLet Sans'
  ctx.strokeStyle = '#b91c1c'
  ctx.lineWidth = 2
  ctx.strokeText('Stroke text 32px', pad, height * 0.56)
  ctx.font = '20px OmniLet Sans'
  ctx.fillStyle = '#047857'
  ctx.letterSpacing = '4px'
  ctx.fillText('Letter spacing 4px', pad, height * 0.74)
  ctx.letterSpacing = '0px'
  ctx.fillStyle = '#4b5563'
  ctx.font = '16px OmniLet Sans'
  ctx.fillText('Regular and bold bundled OmniLet Sans faces', pad, height * 0.86)
}

function wrapCanvasLines(ctx, text, maxWidth) {
  const words = String(text).split(' ')
  const lines = []
  let line = ''
  for (let i = 0; i < words.length; i++) {
    const candidate = line === '' ? words[i] : line + ' ' + words[i]
    if (line !== '' && ctx.measureText(candidate).width > maxWidth) {
      lines.push(line)
      line = words[i]
    } else {
      line = candidate
    }
  }
  if (line !== '') lines.push(line)
  return lines
}

function drawAlignCanvas(ctx, width, height) {
  resetSurface(ctx, width, height)
  ctx.fillStyle = '#ffffff'
  ctx.fillRect(0, 0, width, height)
  ctx.strokeStyle = '#cbd5e1'
  ctx.lineWidth = 1
  const left = width * 0.18
  const center = width * 0.5
  const right = width * 0.82
  ctx.beginPath()
  ctx.moveTo(left, height * 0.08)
  ctx.lineTo(left, height * 0.5)
  ctx.moveTo(center, height * 0.08)
  ctx.lineTo(center, height * 0.5)
  ctx.moveTo(right, height * 0.08)
  ctx.lineTo(right, height * 0.5)
  ctx.stroke()
  ctx.font = '20px OmniLet Sans'
  ctx.fillStyle = '#111827'
  ctx.textBaseline = 'top'
  ctx.textAlign = 'left'
  ctx.fillText('Left', left, height * 0.1)
  ctx.textAlign = 'center'
  ctx.fillText('Center', center, height * 0.1)
  ctx.textAlign = 'right'
  ctx.fillText('Right', right, height * 0.1)
  ctx.strokeStyle = '#94a3b8'
  ctx.beginPath()
  ctx.moveTo(width * 0.08, height * 0.36)
  ctx.lineTo(width * 0.92, height * 0.36)
  ctx.moveTo(width * 0.08, height * 0.52)
  ctx.lineTo(width * 0.92, height * 0.52)
  ctx.stroke()
  ctx.font = '18px OmniLet Sans'
  ctx.textAlign = 'left'
  ctx.textBaseline = 'top'
  ctx.fillText('Baseline top', width * 0.08, height * 0.36)
  ctx.textBaseline = 'middle'
  ctx.fillText('Baseline middle', width * 0.38, height * 0.36)
  ctx.textBaseline = 'bottom'
  ctx.fillText('Baseline bottom', width * 0.7, height * 0.36)
  ctx.textBaseline = 'alphabetic'
  ctx.fillText('Baseline alphabetic', width * 0.08, height * 0.52)
  ctx.textBaseline = 'top'
  ctx.fillStyle = '#1d4ed8'
  const lines = wrapCanvasLines(
    ctx,
    'Manual wrap uses measureText to break this sentence into lines inside the column.',
    width * 0.52,
  )
  for (let i = 0; i < lines.length; i++) {
    ctx.fillText(lines[i], width * 0.08, height * 0.62 + i * 26)
  }
  const metrics = ctx.measureText('measureText width')
  ctx.fillStyle = '#047857'
  ctx.fillText('Measured width: ' + String(Math.round(metrics.width)), width * 0.62, height * 0.62)
}

function drawStressCanvas(ctx, width, height) {
  resetSurface(ctx, width, height)
  ctx.fillStyle = '#ffffff'
  ctx.fillRect(0, 0, width, height)
  const pad = 20
  ctx.strokeStyle = '#94a3b8'
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(pad, pad)
  ctx.lineTo(pad, height - pad)
  ctx.lineTo(width - pad, height - pad)
  ctx.stroke()
  for (let i = 0; i < 10; i++) {
    const x = pad + ((width - pad * 2) * i) / 9
    ctx.beginPath()
    ctx.moveTo(x, height - pad)
    ctx.lineTo(x, height - pad - 8)
    ctx.stroke()
  }
  for (let i = 0; i < 6; i++) {
    const y = pad + ((height - pad * 2) * i) / 5
    ctx.beginPath()
    ctx.moveTo(pad, y)
    ctx.lineTo(pad + 8, y)
    ctx.stroke()
  }
  const count = state.stressCount
  const phase = state.stressPhase
  const shapes = state.stressShapes
  for (let i = 0; i < count; i++) {
    const col = i % 8
    const row = Math.floor(i / 8)
    const x = pad + 28 + col * ((width - pad * 2 - 56) / 7)
    const y = pad + 26 + row * ((height - pad * 2 - 52) / 5)
    if (shapes === 0) {
      ctx.fillStyle = '#e2e8f0'
      ctx.fillRect(x - 6, y - 6, 12, 12)
    } else if (i % 5 === 0) {
      ctx.fillStyle = '#2563eb'
      ctx.beginPath()
      ctx.arc(x, y, 8, 0, Math.PI * 2)
      ctx.fill()
    } else if (i % 5 === 1) {
      ctx.strokeStyle = '#dc2626'
      ctx.lineWidth = 3
      ctx.beginPath()
      ctx.moveTo(x - 10, y)
      ctx.lineTo(x + 10, y + 2)
      ctx.stroke()
    } else if (i % 5 === 2) {
      ctx.fillStyle = '#10b981'
      ctx.fillRect(x - 6, y - 14 + ((phase + i) % 6), 12, 28)
    } else if (i % 5 === 3) {
      ctx.fillStyle = '#f59e0b'
      ctx.beginPath()
      ctx.moveTo(x, y - 9)
      ctx.lineTo(x + 9, y + 7)
      ctx.lineTo(x - 9, y + 7)
      ctx.closePath()
      ctx.fill()
    } else {
      ctx.strokeStyle = '#7c3aed'
      ctx.lineWidth = 2
      ctx.beginPath()
      for (let p = 0; p < 5; p++) {
        const angle = (p * Math.PI * 2) / 5 + phase * 0.05
        const px = x + Math.cos(angle) * 9
        const py = y + Math.sin(angle) * 9
        if (p === 0) ctx.moveTo(px, py)
        else ctx.lineTo(px, py)
      }
      ctx.closePath()
      ctx.stroke()
    }
  }
  if (state.stressAnimating && stressRafId === 0) {
    stressRafId = requestAnimationFrame(function (ts) {
      stressRafId = 0
      if (!state.stressAnimating || !stressCtx) return
      state.stressPhase = (state.stressPhase + 1) % 60
      paintStressCanvas()
      if (!state.hudEnabled) {
        if (state.hudText !== 'HUD off') state.hudText = 'HUD off'
      } else if (stressLastHudTs < 0 || (typeof ts === 'number' && ts - stressLastHudTs >= 250)) {
        stressLastHudTs = typeof ts === 'number' ? ts : 0
        state.hudText = formatHudMetrics(getPerfMetrics())
      }
    })
  }
}

function paintStressCanvas() {
  if (!stressCtx) return
  drawStressCanvas(stressCtx, stressWidth, stressHeight)
}

function drawStressReady(ev) {
  stressCtx = ev.ctx
  stressWidth = ev.width
  stressHeight = ev.height
  paintStressCanvas()
}

function paintPointerCanvas() {
  const ctx = pointerCtx
  if (!ctx) return
  const width = pointerWidth
  const height = pointerHeight
  resetSurface(ctx, width, height)
  ctx.fillStyle = '#ffffff'
  ctx.fillRect(0, 0, width, height)
  const boxW = width * 0.22
  const boxH = height * 0.3
  const y = height * 0.3
  ctx.fillStyle = state.pointerHover ? '#2563eb' : '#cbd5e1'
  ctx.beginPath()
  ctx.roundRect(width * 0.1, y, boxW, boxH, 16)
  ctx.fill()
  ctx.fillStyle = state.pointerPressed ? '#dc2626' : '#94a3b8'
  ctx.beginPath()
  ctx.roundRect(width * 0.39, y, boxW, boxH, 16)
  ctx.fill()
  const dx = state.pointerPressed ? state.pointerDx : 0
  const dy = state.pointerPressed ? state.pointerDy : 0
  ctx.save()
  ctx.translate(dx, dy)
  ctx.fillStyle = '#10b981'
  ctx.beginPath()
  ctx.roundRect(width * 0.68, y, boxW, boxH, 16)
  ctx.fill()
  ctx.restore()
  ctx.strokeStyle = '#334155'
  ctx.lineWidth = 2
  ctx.beginPath()
  ctx.roundRect(width * 0.1, y, boxW, boxH, 16)
  ctx.roundRect(width * 0.39, y, boxW, boxH, 16)
  ctx.roundRect(width * 0.68, y, boxW, boxH, 16)
  ctx.stroke()
  if (state.pointerHover || state.pointerPressed) {
    ctx.strokeStyle = '#0f172a'
    ctx.lineWidth = 2
    ctx.beginPath()
    ctx.moveTo(state.pointerX - 8, state.pointerY)
    ctx.lineTo(state.pointerX + 8, state.pointerY)
    ctx.moveTo(state.pointerX, state.pointerY - 8)
    ctx.lineTo(state.pointerX, state.pointerY + 8)
    ctx.stroke()
  }
}

function drawPointerReady(ev) {
  pointerCtx = ev.ctx
  pointerWidth = ev.width
  pointerHeight = ev.height
  paintPointerCanvas()
}

export default {
  state,
  methods: {
    selectGroupFunctional() {
      resetPerfMetrics()
      state.activeGroup = 'functional'
      state.activeSection = 'layout'
    },
    selectGroupCanvas() {
      resetPerfMetrics()
      state.activeGroup = 'canvas'
      state.activeSection = 'hello'
    },
    selectLayout() {
      resetPerfMetrics()
      state.activeSection = 'layout' },
    selectText() {
      resetPerfMetrics()
      state.activeSection = 'text' },
    selectButtons() {
      resetPerfMetrics()
      state.activeSection = 'buttons' },
    selectLists() {
      resetPerfMetrics()
      state.activeSection = 'lists' },
    selectState() {
      resetPerfMetrics()
      state.activeSection = 'state' },
    selectInput() {
      resetPerfMetrics()
      state.activeSection = 'input' },
    selectUpdates() {
      resetPerfMetrics()
      state.activeSection = 'updates' },
    selectHello() {
      resetPerfMetrics()
      state.activeSection = 'hello' },
    selectColors() {
      resetPerfMetrics()
      state.activeSection = 'colors' },
    selectPaths() {
      resetPerfMetrics()
      state.activeSection = 'paths' },
    selectTransform() {
      resetPerfMetrics()
      state.activeSection = 'transform' },
    selectFont() {
      resetPerfMetrics()
      state.activeSection = 'font' },
    selectAlign() {
      resetPerfMetrics()
      state.activeSection = 'align' },
    selectStress() {
      resetPerfMetrics()
      state.activeSection = 'stress' },
    selectPointer() {
      resetPerfMetrics()
      state.activeSection = 'pointer' },
    drawHello(ev) { drawHelloCanvas(ev.ctx, ev.width, ev.height) },
    drawColors(ev) { drawColorsCanvas(ev.ctx, ev.width, ev.height) },
    drawPaths(ev) { drawPathsCanvas(ev.ctx, ev.width, ev.height) },
    drawTransform(ev) { drawTransformCanvas(ev) },
    drawFont(ev) { drawFontCanvas(ev.ctx, ev.width, ev.height) },
    drawAlign(ev) { drawAlignCanvas(ev.ctx, ev.width, ev.height) },
    drawStress(ev) { drawStressReady(ev) },
    drawPointer(ev) { drawPointerReady(ev) },
    toggleTransformAnimate() {
      state.transformAnimating = !state.transformAnimating
      if (state.transformAnimating) {
        paintTransformCanvas()
      } else if (transformRafId !== 0) {
        cancelAnimationFrame(transformRafId)
        transformRafId = 0
      }
    },
    toggleStressShapes() {
      resetPerfMetrics()
      state.stressShapes = state.stressShapes === 1 ? 0 : 1
      paintStressCanvas()
    },
    cycleStressCount() {
      resetPerfMetrics()
      state.stressCount = state.stressCount === 32 ? 48 : state.stressCount === 48 ? 24 : 32
      paintStressCanvas()
    },
    toggleStressAnimate() {
      resetPerfMetrics()
      state.stressAnimating = !state.stressAnimating
      stressLastHudTs = -1
      if (state.stressAnimating) {
        state.hudText = state.hudEnabled ? 'HUD idle' : 'HUD off'
        paintStressCanvas()
      } else {
        if (stressRafId !== 0) {
          cancelAnimationFrame(stressRafId)
          stressRafId = 0
        }
        state.hudText = state.hudEnabled ? 'HUD idle' : 'HUD off'
        paintStressCanvas()
      }
    },
    toggleStressHud() {
      resetPerfMetrics()
      state.hudEnabled = !state.hudEnabled
      stressLastHudTs = -1
      state.hudText = state.hudEnabled ? 'HUD idle' : 'HUD off'
    },
    onPointerEnter() {
      state.pointerHover = 1
      state.pointerStatus = 'Pointer: hover'
      paintPointerCanvas()
    },
    onPointerLeave() {
      state.pointerHover = 0
      state.pointerPressed = 0
      state.pointerStatus = 'Pointer: leave'
      paintPointerCanvas()
    },
    onPointerDown(ev) {
      state.pointerPressed = 1
      state.pointerHover = 1
      state.pointerX = Math.round(ev.x)
      state.pointerY = Math.round(ev.y)
      state.pointerDownX = ev.x
      state.pointerDownY = ev.y
      state.pointerDx = 0
      state.pointerDy = 0
      state.pointerStatus = 'Pointer: down'
      paintPointerCanvas()
    },
    onPointerMove(ev) {
      state.pointerHover = 1
      state.pointerX = Math.round(ev.x)
      state.pointerY = Math.round(ev.y)
      if (state.pointerPressed) {
        state.pointerDx = Math.round(ev.x - state.pointerDownX)
        state.pointerDy = Math.round(ev.y - state.pointerDownY)
        state.pointerStatus = 'Pointer: drag'
      } else {
        state.pointerStatus = 'Pointer: move'
      }
      paintPointerCanvas()
    },
    onPointerUp() {
      state.pointerPressed = 0
      state.pointerStatus = 'Pointer: up'
      paintPointerCanvas()
    },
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
