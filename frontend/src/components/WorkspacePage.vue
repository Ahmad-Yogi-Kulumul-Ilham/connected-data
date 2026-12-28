<script setup lang="ts">
import { computed, onMounted, ref, shallowRef } from 'vue'
import { api } from '../lib/api'
import { fits } from '../lib/filters'
import { formatNumber } from '../lib/format'
import type { Column, ColumnType, Dataset, Filters, Measure, Segment } from '../lib/types'
import { messageOf } from '../lib/useQuery'
import '../styles/table.css'
import '../styles/workspace.css'
import AppIcon from './AppIcon.vue'
import ColumnSettings from './ColumnSettings.vue'
import CompareView from './CompareView.vue'
import FilterBar from './FilterBar.vue'
import GraphView from './GraphView.vue'
import MapView from './MapView.vue'
import PeriodView from './PeriodView.vue'
import SegmentBar from './SegmentBar.vue'
import TableView from './TableView.vue'

const VIEWS = [
  ['graph', 'Graf', 'Graf', 'graph'],
  ['map', 'Peta', 'Peta', 'map'],
  ['compare', 'Segmen', 'Bandingkan segmen', 'segments'],
  ['period', 'Periode', 'Bandingkan periode', 'period'],
  ['table', 'Tabel', 'Tabel', 'table'],
] as const
/** Ukuran awal: nilai uang dulu, baru jumlah barang. */
const MEASURE_NAMES = [/penjualan|sales|omzet|omset|revenue|pendapatan/i, /total|amount|nilai/i, /jumlah|qty|quantity/i]

const props = defineProps<{ dataset: Dataset }>()
const emit = defineEmits<{ update: [dataset: Dataset]; open: [id: number]; close: [] }>()

const numbers = computed(() => props.dataset.columns.filter((c) => c.type === 'number'))
const filters = shallowRef<Filters>({})
const segments = shallowRef<Segment[]>([])
const view = ref<(typeof VIEWS)[number][0]>('graph')
const settings = ref(false)
const busy = ref(false)
const failure = ref<string | null>(null)
const measureName = ref(
  MEASURE_NAMES.map((pattern) => numbers.value.find((c) => pattern.test(c.name))?.name).find(Boolean) ?? '',
)
const agg = ref<Measure['agg']>('sum')

const measure = computed((): Measure => ({
  column: numbers.value.some((c) => c.name === measureName.value) ? measureName.value : null,
  agg: agg.value,
}))
const measureLabel = computed(() => {
  if (!measure.value.column) return 'Jumlah baris'
  return `${agg.value === 'sum' ? 'Total' : 'Rata-rata'} ${measure.value.column}`
})
const invalid = computed(() => props.dataset.columns.reduce((sum, c) => sum + c.invalid, 0))

/** Jalankan perubahan ke server; kegagalan ditampilkan di atas halaman. */
async function attempt(work: () => Promise<void>) {
  busy.value = true
  failure.value = null
  try {
    await work()
  } catch (cause) {
    failure.value = messageOf(cause)
  } finally {
    busy.value = false
  }
}

onMounted(() => attempt(async () => void (segments.value = await api.segments(props.dataset.id))))

const changeType = (column: Column, type: ColumnType) =>
  attempt(async () => {
    const next = await api.setColumnType(props.dataset.id, column.index, type)
    const usable = Object.entries(filters.value).filter(([name, f]) => fits(f, next.columns.find((c) => c.name === name)))
    filters.value = Object.fromEntries(usable)
    emit('update', next)
  })

const save = (name: string, next: Filters) =>
  attempt(async () => {
    segments.value = await api.addSegment(props.dataset.id, { name, filters: next })
    filters.value = next
  })

const saveGroup = (name: string, column: string, values: string[]) =>
  save(name, { ...filters.value, [column]: { kind: 'in', values } })

const split = (column: string) =>
  attempt(async () => {
    segments.value = await api.splitSegments(props.dataset.id, { column, filters: filters.value, measure: measure.value })
    view.value = 'compare'
  })

const rename = (id: number, name: string) =>
  attempt(async () => {
    await api.renameSegment(id, name)
    segments.value = segments.value.map((s) => (s.id === id ? { ...s, name } : s))
  })

const remove = (id: number) =>
  attempt(async () => {
    await api.removeSegment(id)
    segments.value = segments.value.filter((s) => s.id !== id)
  })

const clear = () =>
  attempt(async () => {
    await api.clearSegments(props.dataset.id)
    segments.value = []
  })

function filterTo(column: string, values: string[]) {
  filters.value = { ...filters.value, [column]: { kind: 'in', values } }
}

function openSegment(segment: Segment) {
  filters.value = segment.filters
  view.value = 'graph'
}
</script>

<template>
  <div class="workspace">
    <header class="topbar">
      <h1 class="brand"><img src="/favicon.svg" alt="" />Connected Data</h1>
      <div class="file">
        <button class="button quiet icon-only" title="Ganti file" aria-label="Ganti file" @click="emit('close')">
          <AppIcon name="back" />
        </button>
        <span class="truncate file-name" :title="dataset.fileName">{{ dataset.fileName }}</span>
      </div>
      <label v-if="dataset.sheets.length > 1" class="field">
        Sheet
        <select
          class="select"
          :value="dataset.id"
          @change="emit('open', Number(($event.target as HTMLSelectElement).value))"
        >
          <option v-for="sheet in dataset.sheets" :key="sheet.id" :value="sheet.id">{{ sheet.name }}</option>
        </select>
      </label>
      <button class="button quiet" @click="settings = true">
        <AppIcon name="columns" />
        Tipe kolom<span v-if="invalid" class="invalid">({{ formatNumber(invalid) }} sel tidak terbaca)</span>
      </button>
      <span class="spacer" />
      <div class="tabs" role="group" aria-label="Tampilan">
        <button
          v-for="[id, label, title, icon] in VIEWS"
          :key="id"
          :title="title"
          :aria-label="title"
          :aria-pressed="view === id"
          @click="view = id"
        >
          <AppIcon :name="icon" />{{ label }}
        </button>
      </div>
      <slot name="account" />
    </header>
    <FilterBar v-model="filters" :dataset="dataset">
      <label class="field">
        Ukuran
        <select
          class="select"
          :value="measure.column ?? ''"
          @change="measureName = ($event.target as HTMLSelectElement).value"
        >
          <option value="">Jumlah baris</option>
          <option v-for="column in numbers" :key="column.name">{{ column.name }}</option>
        </select>
      </label>
      <select v-if="measure.column" v-model="agg" class="select" aria-label="Cara menghitung">
        <option value="sum">Total</option>
        <option value="avg">Rata-rata</option>
      </select>
    </FilterBar>
    <SegmentBar
      v-model="filters"
      :dataset="dataset"
      :segments="segments"
      @save="save($event, filters)"
      @split="split"
      @rename="rename"
      @remove="remove"
      @clear="clear"
    />
    <p v-if="failure" class="failure" role="alert">{{ failure }}</p>
    <CompareView
      v-if="view === 'compare'"
      :dataset="dataset"
      :segments="segments"
      :measure="measure"
      :measure-label="measureLabel"
      @open="openSegment"
      @split="split"
    />
    <PeriodView
      v-else-if="view === 'period'"
      :dataset="dataset"
      :filters="filters"
      :measure="measure"
      :measure-label="measureLabel"
    />
    <TableView v-else-if="view === 'table'" :dataset="dataset" :filters="filters" />
    <div v-else-if="!dataset.dimensions.length" class="notice">
      <h2>Belum ada kolom kategori</h2>
      <p>Graf dan peta butuh minimal satu kolom seperti produk atau lokasi. Atur tipe kolomnya jadi “Kategori”.</p>
      <button class="button primary" @click="settings = true">Atur tipe kolom</button>
    </div>
    <MapView
      v-else-if="view === 'map'"
      :dataset="dataset"
      :filters="filters"
      :measure="measure"
      :measure-label="measureLabel"
      @filter="filterTo"
    />
    <GraphView
      v-else
      :dataset="dataset"
      :filters="filters"
      :measure="measure"
      :measure-label="measureLabel"
      @filter="filterTo"
      @group="saveGroup"
    />
    <ColumnSettings v-if="settings" :dataset="dataset" :busy="busy" @type="changeType" @close="settings = false" />
  </div>
</template>
