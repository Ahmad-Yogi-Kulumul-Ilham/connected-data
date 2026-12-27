<script setup lang="ts">
import { computed, ref } from 'vue'
import { formatCompact, formatMonth, formatNumber } from '../lib/format'
import type { MonthPoint } from '../lib/types'
import { useSize } from '../lib/useSize'
import '../styles/charts.css'

const PAD = { top: 10, right: 8, bottom: 20, left: 8 }

const props = withDefaults(
  defineProps<{
    points: MonthPoint[]
    label: string
    /** Samakan skala antar grafik yang dibandingkan. */
    domain?: [number, number]
    height?: number
  }>(),
  { height: 96 },
)

const size = useSize('box')
const hover = ref<number | null>(null)
const last = computed(() => props.points.length - 1)
const at = computed(() => (hover.value !== null && hover.value <= last.value ? hover.value : null))
const inner = computed(() => Math.max(1, size.width - PAD.left - PAD.right))
const x = (i: number) => PAD.left + (i / last.value) * inner.value

const plot = computed(() => {
  const amounts = props.points.map((p) => p.amount)
  const low = Math.min(0, props.domain?.[0] ?? Math.min(...amounts))
  const high = Math.max(props.domain?.[1] ?? Math.max(...amounts), low + 1e-9)
  const y = (v: number) => PAD.top + (1 - (v - low) / (high - low)) * (props.height - PAD.top - PAD.bottom)
  const line = amounts.map((v, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)},${y(v).toFixed(1)}`).join('')
  return { y, line, zero: y(0), area: `${line}L${x(last.value)},${y(0)}L${x(0)},${y(0)}Z` }
})
const tooltip = computed(() => {
  if (at.value === null) return {}
  const left = x(at.value)
  return left > size.width / 2 ? { right: `${size.width - left + 10}px` } : { left: `${left + 10}px` }
})

const clamp = (i: number) => Math.min(last.value, Math.max(0, i))
const step = (by: number) => (hover.value = clamp((at.value ?? last.value) + by))
function track(event: PointerEvent) {
  const left = (event.currentTarget as Element).getBoundingClientRect().left
  hover.value = clamp(Math.round(((event.clientX - left - PAD.left) / inner.value) * last.value))
}
</script>

<template>
  <div ref="box" class="trend" :style="{ height: points.length < 2 ? undefined : `${height}px` }">
    <p v-if="points.length < 2" class="muted small">Tren butuh data minimal dua bulan.</p>
    <svg
      v-else-if="size.width"
      :width="size.width"
      :height="height"
      role="img"
      tabindex="0"
      :aria-label="`${label} per bulan, ${formatMonth(points[0].month)} sampai ${formatMonth(points[last].month)}. Terakhir ${formatNumber(points[last].amount)}.`"
      @pointermove="track"
      @pointerleave="hover = null"
      @blur="hover = null"
      @keydown.left.prevent="step(-1)"
      @keydown.right.prevent="step(1)"
    >
      <line class="axis" :x1="PAD.left" :x2="size.width - PAD.right" :y1="plot.zero" :y2="plot.zero" />
      <path class="trend-area" :d="plot.area" />
      <path class="trend-line" :d="plot.line" />
      <line v-if="at !== null" class="axis" :x1="x(at)" :x2="x(at)" :y1="PAD.top" :y2="height - PAD.bottom" />
      <circle class="trend-dot" :cx="x(at ?? last)" :cy="plot.y(points[at ?? last].amount)" r="4" />
      <text class="tick" :x="PAD.left" :y="height - 5">{{ formatMonth(points[0].month) }}</text>
      <text class="tick" :x="size.width - PAD.right" :y="height - 5" text-anchor="end">
        {{ formatMonth(points[last].month) }}
      </text>
    </svg>
    <div v-if="at !== null" class="tooltip" :style="tooltip">
      <strong>{{ formatCompact(points[at].amount) }}</strong> <span>{{ formatMonth(points[at].month) }}</span>
    </div>
  </div>
</template>
