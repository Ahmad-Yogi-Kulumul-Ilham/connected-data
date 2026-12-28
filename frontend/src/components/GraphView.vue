<script setup lang="ts">
import { computed, reactive, ref, useTemplateRef } from 'vue'
import { api } from '../lib/api'
import { saveFile, withoutExtension } from '../lib/download'
import { describeFilters } from '../lib/filters'
import { formatCompact, formatEpochDay } from '../lib/format'
import { graphImage, rampColor, type LegendItem } from '../lib/graphImage'
import type { Dataset, Filters, GraphNode, GraphRequest, Measure } from '../lib/types'
import { messageOf, useQuery } from '../lib/useQuery'
import '../styles/graph.css'
import AppIcon from './AppIcon.vue'
import DetailPanel from './DetailPanel.vue'
import GraphCanvas from './GraphCanvas.vue'
import NodeList from './NodeList.vue'
import PopoverMenu from './PopoverMenu.vue'

const SERIES = ['var(--series-1)', 'var(--series-2)', 'var(--series-3)']
/** Di bawah selisih ini semua titik praktis seumur, jadi warna lebih berguna untuk ukuran. */
const MIN_DAY_SPREAD = 45

const props = defineProps<{ dataset: Dataset; filters: Filters; measure: Measure; measureLabel: string }>()
const emit = defineEmits<{
  filter: [column: string, values: string[]]
  group: [name: string, column: string, values: string[]]
}>()

const dims = computed(() => props.dataset.dimensions)
const mode = ref<'similar' | 'related'>('similar')
const chosen = ref(dims.value[0])
const slots = ref([dims.value[0], dims.value[1] ?? '', ''])
const excluded = reactive(new Set<string>())
const limit = ref(40)
const selected = ref<string | null>(null)
const hovered = ref<string | null>(null)

// Kolom bisa berhenti jadi kategori kalau tipenya diubah.
const dimension = computed(() => (dims.value.includes(chosen.value) ? chosen.value : dims.value[0]))
const candidates = computed(() => props.dataset.basis.filter((name) => name !== dimension.value))
const basis = computed(() => candidates.value.filter((name) => !excluded.has(name)))
const slotColumns = computed(() => slots.value.map((name) => (dims.value.includes(name) ? name : '')))

const { data: graph, error, loading } = useQuery(
  (): GraphRequest => {
    const common = { filters: props.filters, measure: props.measure, limit: limit.value }
    return mode.value === 'similar'
      ? { ...common, mode: 'similar', dimension: dimension.value, basis: basis.value }
      : { ...common, mode: 'related', dimensions: slotColumns.value.filter(Boolean) }
  },
  // Mode ikut disimpan bersama hasilnya supaya warna tidak salah selama graf baru dimuat.
  async (body, signal) => ({ ...(await api.graph(props.dataset.id, body, signal)), mode: body.mode }),
)

const scale = computed(() => {
  const nodes = graph.value?.nodes ?? []
  const days = nodes.map((n) => n.day).filter((d) => d !== null)
  const byDay = days.length > 0 && Math.max(...days) - Math.min(...days) >= MIN_DAY_SPREAD
  const values = byDay ? days : nodes.map((n) => n.amount)
  const [min, max] = [Math.min(...values), Math.max(...values)]
  const show = byDay ? formatEpochDay : formatCompact
  const ratio = (n: GraphNode) => (max > min ? (((byDay ? n.day : n.amount) ?? min) - min) / (max - min) : 0.5)
  return { byDay, visible: max > min, from: show(min), to: show(max), ratio }
})

function colorOf(node: GraphNode): string {
  if (graph.value?.mode === 'related') return SERIES[slots.value.indexOf(node.column)] ?? SERIES[0]
  return rampColor(scale.value.ratio(node))
}

const legend = computed((): LegendItem[] => {
  const size = { text: `Ukuran: ${props.measureLabel}` }
  if (graph.value?.mode === 'related') {
    const columns = slots.value.flatMap((text, slot) => (dims.value.includes(text) ? [{ text, dot: SERIES[slot] }] : []))
    return [size, ...columns, { text: 'Garis: muncul di baris yang sama' }]
  }
  const { byDay, visible, from, to } = scale.value
  const color = { text: byDay ? 'Rata-rata tanggal:' : `Warna: ${props.measureLabel}`, ramp: { from, to } }
  return [size, ...(visible ? [color] : []), { text: 'Garis: pola yang mirip' }]
})

const canvas = useTemplateRef('canvas')
const failure = ref<string | null>(null)

async function download() {
  const svg = canvas.value?.svg
  if (!svg) return
  failure.value = null
  const title =
    graph.value?.mode === 'related'
      ? `Hubungan ${slotColumns.value.filter(Boolean).join(', ')}`
      : `Kemiripan ${dimension.value}`
  const { fileName } = props.dataset
  const subtitle = `${fileName} · ${describeFilters(props.filters) || 'Semua data'}`
  try {
    const image = await graphImage({ svg, title, subtitle, legend: legend.value })
    saveFile(image, `${withoutExtension(fileName)} - ${title}.png`)
  } catch (cause) {
    failure.value = messageOf(cause)
  }
}

const exists = (id: string | null) => (graph.value?.nodes.some((n) => n.id === id) ? id : null)
const current = computed({ get: () => exists(selected.value), set: (id) => (selected.value = id) })
const pointed = computed({ get: () => exists(hovered.value), set: (id) => (hovered.value = id) })

const toggle = (name: string) => void (excluded.delete(name) || excluded.add(name))
</script>

<template>
  <div class="graph-view">
    <p v-if="error ?? failure" class="graph-error" role="alert">{{ error ?? failure }}</p>
    <div class="graph-body">
      <div class="graph-side">
        <div class="graph-settings">
          <div class="tabs" role="group" aria-label="Jenis graf">
            <button :aria-pressed="mode === 'similar'" @click="mode = 'similar'">Kemiripan</button>
            <button :aria-pressed="mode === 'related'" @click="mode = 'related'">Hubungan</button>
          </div>
          <template v-if="mode === 'similar'">
            <label class="field">
              Titik = tiap
              <select class="select" :value="dimension" @change="chosen = ($event.target as HTMLSelectElement).value">
                <option v-for="name in dims" :key="name">{{ name }}</option>
              </select>
            </label>
            <PopoverMenu>
              <template #label>Mirip dari: {{ basis.join(', ') || 'belum dipilih' }}</template>
              <div class="options">
                <label v-for="name in candidates" :key="name" class="option">
                  <input type="checkbox" :checked="!excluded.has(name)" @change="toggle(name)" />
                  <span class="truncate">{{ name === dataset.date ? `${name} (per bulan)` : name }}</span>
                </label>
              </div>
            </PopoverMenu>
          </template>
          <template v-else>
            <label v-for="(name, slot) in slotColumns" :key="slot" class="field">
              <span class="dot" :style="{ background: SERIES[slot] }" />
              <span class="visually-hidden">Kolom {{ slot + 1 }}</span>
              <select
                class="select"
                :value="name"
                @change="slots = slotColumns.with(slot, ($event.target as HTMLSelectElement).value)"
              >
                <option value="">Tidak dipakai</option>
                <option v-for="d in dims.filter((d) => d === name || !slotColumns.includes(d))" :key="d">{{ d }}</option>
              </select>
            </label>
          </template>
          <label class="field">
            Titik maks.
            <select v-model.number="limit" class="select">
              <option v-for="n in [20, 40, 80, 120]" :key="n">{{ n }}</option>
            </select>
          </label>
        </div>
        <NodeList
          v-if="graph"
          v-model:selected="current"
          :graph="graph"
          :color-of="colorOf"
          @hover="hovered = $event"
        />
      </div>
      <div v-if="graph" class="graph-stage" :class="{ refreshing: loading }">
        <GraphCanvas
          ref="canvas"
          v-model:selected="current"
          v-model:hovered="pointed"
          :graph="graph"
          :color-of="colorOf"
          :measure-label="measureLabel"
        >
          <template #tools>
            <button class="button" :disabled="loading || !graph.nodes.length" @click="download">
              <AppIcon name="download" />Unduh PNG
            </button>
          </template>
        </GraphCanvas>
        <div class="legend small">
          <span v-for="item in legend" :key="item.text" class="legend-item">
            <span v-if="item.dot" class="dot" :style="{ background: item.dot }" />
            {{ item.text }}
            <template v-if="item.ramp">
              <span>{{ item.ramp.from }}</span>
              <span class="legend-ramp" />
              <span>{{ item.ramp.to }}</span>
            </template>
          </span>
        </div>
        <p v-if="graph.nodes.length !== 1 && !graph.edges.length" class="canvas-note">
          {{
            graph.mode === 'similar'
              ? 'Belum ada yang polanya mirip. Coba tambah kolom di “Mirip dari” atau longgarkan filter.'
              : 'Belum ada hubungan. Pilih minimal dua kolom.'
          }}
        </p>
      </div>
      <DetailPanel
        v-if="graph"
        v-model:selected="current"
        :dataset="dataset"
        :filters="filters"
        :graph="graph"
        :mode="graph.mode"
        :measure="measure"
        :measure-label="measureLabel"
        @filter="(column, values) => emit('filter', column, values)"
        @group="(name, column, values) => emit('group', name, column, values)"
      />
    </div>
  </div>
</template>
