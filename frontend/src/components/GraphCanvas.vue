<script setup lang="ts">
import { select } from 'd3-selection'
import { zoom, zoomIdentity } from 'd3-zoom'
import { computed, onBeforeUnmount, onMounted, shallowRef, useTemplateRef, watch } from 'vue'
import { formatNumber } from '../lib/format'
import { neighbours } from '../lib/graph'
import { shorten } from '../lib/labels'
import { layout, type Placed, type Point } from '../lib/layout'
import type { Graph, GraphNode } from '../lib/types'
import { useSize } from '../lib/useSize'
import AppIcon from './AppIcon.vue'

const LABELLED = 30
const LABELLED_NARROW = 12

const props = defineProps<{ graph: Graph; colorOf: (node: GraphNode) => string; measureLabel: string }>()
const selected = defineModel<string | null>('selected', { required: true })
const hovered = defineModel<string | null>('hovered', { required: true })

const size = useSize('box')
const svg = useTemplateRef<SVGSVGElement>('svg')
const transform = shallowRef(zoomIdentity)
const placed = shallowRef<Map<string, Placed>>(new Map())

const behavior = zoom<SVGSVGElement, unknown>()
  .scaleExtent([0.2, 5])
  .filter((event: Event & { button?: number }) => {
    const onNode = (event.target as Element).closest('.node') !== null
    return !event.button && (event.type === 'wheel' || !onNode)
  })
  .on('zoom', (event) => (transform.value = event.transform))

function fit() {
  if (!svg.value || !size.width || !placed.value.size) return
  let [left, right, top, bottom] = [Infinity, -Infinity, Infinity, -Infinity]
  for (const { x, y, r } of placed.value.values()) {
    left = Math.min(left, x - r - 40)
    right = Math.max(right, x + r + 40)
    top = Math.min(top, y - r - 16)
    bottom = Math.max(bottom, y + r + 28)
  }
  const k = Math.min(1.6, size.width / (right - left), size.height / (bottom - top))
  const next = zoomIdentity
    .translate(size.width / 2, size.height / 2)
    .scale(k)
    .translate(-(left + right) / 2, -(top + bottom) / 2)
  behavior.transform(select(svg.value), next)
}

defineExpose({ svg })

function scaleBy(factor: number) {
  if (svg.value) behavior.scaleBy(select(svg.value), factor)
}

onMounted(() => {
  if (svg.value) select(svg.value).call(behavior).on('dblclick.zoom', null)
})
onBeforeUnmount(() => svg.value && select(svg.value).on('.zoom', null))

// Paskan ulang hanya saat graf atau ukuran layar berubah, bukan tiap titik digeser.
watch(
  () => props.graph,
  (graph) => {
    placed.value = layout(graph, placed.value)
    fit()
  },
  { immediate: true },
)
watch(() => [size.width, size.height], fit)

const focus = computed(() => hovered.value ?? selected.value)
const related = computed(() =>
  focus.value ? new Set([focus.value, ...neighbours(props.graph, focus.value).map((n) => n.id)]) : null,
)
const labelled = computed(() => {
  const count = size.width < 600 ? LABELLED_NARROW : LABELLED
  return new Set([...props.graph.nodes].sort((a, b) => b.amount - a.amount).slice(0, count).map((n) => n.id))
})
const edges = computed(() =>
  props.graph.edges.flatMap((edge) => {
    const [a, b] = [placed.value.get(edge.source), placed.value.get(edge.target)]
    if (!a || !b) return []
    const on = focus.value === edge.source || focus.value === edge.target
    const opacity = related.value && !on ? 0.12 : 0.35 + edge.strength * 0.6
    return [{ key: `${edge.source}\u0001${edge.target}`, a, b, on, opacity, width: 0.75 + edge.strength * 3 }]
  }),
)
const nodes = computed(() =>
  props.graph.nodes.flatMap((node) => {
    const at = placed.value.get(node.id)
    if (!at) return []
    const near = related.value?.has(node.id)
    return [{ node, at, faded: near === false, label: near ?? labelled.value.has(node.id) }]
  }),
)

let drag: { id: string; x: number; y: number; from: Point; moved: boolean } | null = null

function startDrag(event: PointerEvent, id: string) {
  const from = placed.value.get(id)
  if (event.button || !from) return
  ;(event.currentTarget as Element).setPointerCapture(event.pointerId)
  drag = { id, x: event.clientX, y: event.clientY, from, moved: false }
}

function moveDrag(event: PointerEvent) {
  if (!drag) return
  const [dx, dy] = [event.clientX - drag.x, event.clientY - drag.y]
  if (!drag.moved && Math.hypot(dx, dy) < 4) return
  drag.moved = true
  const current = placed.value.get(drag.id)
  if (!current) return
  const { k } = transform.value
  placed.value = new Map(placed.value).set(drag.id, { ...current, x: drag.from.x + dx / k, y: drag.from.y + dy / k })
}

function click(id: string) {
  if (!drag?.moved) selected.value = id
  drag = null
}
</script>

<template>
  <div ref="box" class="canvas">
    <svg ref="svg" :aria-label="`Graf berisi ${graph.nodes.length} titik dan ${graph.edges.length} hubungan`">
      <rect class="canvas-hit" width="100%" height="100%" @click="selected = null" />
      <g :transform="transform.toString()">
        <line
          v-for="edge in edges"
          :key="edge.key"
          class="edge"
          :class="{ on: edge.on }"
          :x1="edge.a.x"
          :y1="edge.a.y"
          :x2="edge.b.x"
          :y2="edge.b.y"
          :stroke-width="edge.width"
          :opacity="edge.opacity"
        />
        <g
          v-for="{ node, at, faded } in nodes"
          :key="node.id"
          class="node"
          :class="{ selected: node.id === selected }"
          :transform="`translate(${at.x},${at.y})`"
          :opacity="faded ? 0.2 : 1"
          role="button"
          tabindex="0"
          :aria-pressed="node.id === selected"
          :aria-label="`${node.column}: ${node.value}, ${measureLabel} ${formatNumber(node.amount)}`"
          @pointerdown="startDrag($event, node.id)"
          @pointermove="moveDrag"
          @pointercancel="drag = null"
          @pointerenter="hovered = node.id"
          @pointerleave="hovered = null"
          @focus="hovered = node.id"
          @blur="hovered = null"
          @click="click(node.id)"
          @keydown.enter.prevent="selected = node.id"
          @keydown.space.prevent="selected = node.id"
        >
          <circle class="node-hit" :r="Math.max(at.r + 4, 14)" />
          <circle class="node-mark" :r="at.r" :style="{ fill: colorOf(node) }" />
        </g>
        <template v-for="{ node, at, label } in nodes" :key="node.id">
          <text
            v-if="label"
            class="node-label"
            :x="at.x"
            :y="at.y + at.r + 13 / transform.k"
            :style="{ fontSize: `${12 / transform.k}px`, strokeWidth: `${3 / transform.k}px` }"
          >
            {{ shorten(node.value) }}
          </text>
        </template>
      </g>
    </svg>
    <div class="canvas-tools">
      <button class="button icon-only" aria-label="Perbesar" title="Perbesar" @click="scaleBy(1.3)">
        <AppIcon name="plus" />
      </button>
      <button class="button icon-only" aria-label="Perkecil" title="Perkecil" @click="scaleBy(1 / 1.3)">
        <AppIcon name="minus" />
      </button>
      <button class="button" @click="fit"><AppIcon name="fit" />Paskan</button>
      <slot name="tools" />
    </div>
  </div>
</template>
