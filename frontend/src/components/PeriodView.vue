<script setup lang="ts">
import { computed, ref } from 'vue'
import { api } from '../lib/api'
import { formatCompact, formatDate, formatNumber, formatPercent } from '../lib/format'
import { growth, periodPair, PRESETS, type Period, type PeriodPair, type PresetId } from '../lib/periods'
import type { Dataset, Filters, Measure } from '../lib/types'
import { useQuery } from '../lib/useQuery'
import '../styles/period.css'

const props = defineProps<{ dataset: Dataset; filters: Filters; measure: Measure; measureLabel: string }>()

const bounds = computed(() => {
  const column = props.dataset.columns.find((c) => c.name === props.dataset.date)
  return (column?.bounds ?? null) as [string, string] | null
})
const preset = ref<PresetId | 'custom'>('month')
const custom = ref<PeriodPair | null>(null)
const pair = computed(() => {
  if (preset.value === 'custom') return custom.value
  return bounds.value && periodPair(preset.value, bounds.value[1])
})

function choose(id: string) {
  custom.value = pair.value
  preset.value = id as PresetId | 'custom'
}

function setDate(period: keyof PeriodPair, edge: keyof Period, event: Event) {
  const { value } = event.target as HTMLInputElement
  if (!value || !custom.value) return
  custom.value = { ...custom.value, [period]: { ...custom.value[period], [edge]: value } }
}

const chosen = ref(props.dataset.dimensions[0] ?? '')
const dimension = computed(() =>
  props.dataset.dimensions.includes(chosen.value) ? chosen.value : (props.dataset.dimensions[0] ?? null),
)
const { data, error, loading } = useQuery(
  () => ({ filters: props.filters, measure: props.measure, dimension: dimension.value, pair: pair.value }),
  async ({ pair, ...body }, signal) => (pair ? api.periods(props.dataset.id, { ...body, ...pair }, signal) : null),
)

const max = computed(() => Math.max(0, ...(data.value?.changes ?? []).map((c) => Math.abs(c.current - c.previous))))
const width = (change: number) => `${max.value > 0 ? (Math.abs(change) / max.value) * 100 : 0}%`
const signed = (change: number) => `${change > 0 ? '+' : ''}${formatCompact(change)}`
const describe = ({ from, to }: Period) => `${formatDate(from)} – ${formatDate(to)}`

function percent(current: number, previous: number): string {
  const ratio = growth(current, previous)
  if (ratio === null) return current === 0 ? '0%' : 'baru'
  return `${ratio > 0 ? '+' : ''}${formatPercent(ratio)}`
}

const PERIODS = [
  ['previous', 'Periode sebelumnya'],
  ['current', 'Periode sekarang'],
] as const
</script>

<template>
  <div v-if="!bounds" class="notice">
    <h2>Belum ada kolom tanggal</h2>
    <p>Perbandingan periode butuh kolom tanggal yang terisi.</p>
  </div>
  <div v-else class="period">
    <div class="period-controls">
      <label class="field">
        Bandingkan
        <select class="select" :value="preset" @change="choose(($event.target as HTMLSelectElement).value)">
          <option v-for="p in PRESETS" :key="p.id" :value="p.id">{{ p.label }}</option>
          <option value="custom">Pilih tanggal sendiri</option>
        </select>
      </label>
      <label v-if="dimension" class="field">
        Perubahan per
        <select class="select" :value="dimension" @change="chosen = ($event.target as HTMLSelectElement).value">
          <option v-for="name in dataset.dimensions" :key="name">{{ name }}</option>
        </select>
      </label>
    </div>
    <div v-if="preset === 'custom' && custom" class="period-controls">
      <fieldset v-for="[key, label] in PERIODS" :key="key" class="period-dates">
        <legend class="muted small">{{ label }}</legend>
        <input
          class="input"
          type="date"
          aria-label="Dari"
          :max="custom[key].to"
          :value="custom[key].from"
          @change="setDate(key, 'from', $event)"
        />
        –
        <input
          class="input"
          type="date"
          aria-label="Sampai"
          :min="custom[key].from"
          :value="custom[key].to"
          @change="setDate(key, 'to', $event)"
        />
      </fieldset>
    </div>
    <p v-if="error" class="invalid" role="alert">{{ error }}</p>
    <div v-if="data && pair" class="period-result" :class="{ refreshing: loading }">
      <div class="period-tiles">
        <div v-for="[key, label] in PERIODS" :key="key" class="tile">
          <p class="muted small">{{ label }}</p>
          <p class="figure" :title="formatNumber(data[key].amount)">{{ formatCompact(data[key].amount) }}</p>
          <p class="muted small">{{ describe(pair[key]) }} · {{ formatNumber(data[key].rows) }} baris</p>
        </div>
        <div class="tile">
          <p class="muted small">Perubahan {{ measureLabel }}</p>
          <p class="figure">{{ percent(data.current.amount, data.previous.amount) }}</p>
          <p class="muted small">{{ signed(data.current.amount - data.previous.amount) }}</p>
        </div>
      </div>
      <p v-if="!data.previous.rows" class="muted">Tidak ada data di periode sebelumnya, jadi belum ada pembandingnya.</p>
      <div v-if="data.changes.length" class="table-scroll">
        <table>
          <thead>
            <tr>
              <th>{{ dimension }}</th>
              <th class="number">Sebelumnya</th>
              <th class="number">Sekarang</th>
              <th class="change-bar">Turun <span class="change-axis" /> Naik</th>
              <th class="number">Selisih</th>
              <th class="number">%</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="c in data.changes" :key="c.name">
              <th scope="row">{{ c.name || '(kosong)' }}</th>
              <td class="number" :title="formatNumber(c.previous)">{{ formatCompact(c.previous) }}</td>
              <td class="number" :title="formatNumber(c.current)">{{ formatCompact(c.current) }}</td>
              <td class="change-bar">
                <span class="change-track" :class="{ down: c.current < c.previous }">
                  <span class="change-fill" :style="{ width: width(c.current - c.previous) }" />
                </span>
              </td>
              <td class="number" :title="formatNumber(c.current - c.previous)">{{ signed(c.current - c.previous) }}</td>
              <td class="number">{{ percent(c.current, c.previous) }}</td>
            </tr>
          </tbody>
        </table>
      </div>
      <p class="muted small">
        Diurutkan dari perubahan terbesar<template v-if="data.totalChanges > data.changes.length"
          >, {{ data.changes.length }} teratas dari {{ formatNumber(data.totalChanges) }}</template
        >.
        <template v-if="dataset.date && filters[dataset.date]">Filter {{ dataset.date }} tidak dipakai di sini.</template>
        <template v-if="preset !== 'custom'">Dihitung dari tanggal terakhir di data, {{ formatDate(bounds[1]) }}.</template>
      </p>
    </div>
  </div>
</template>
