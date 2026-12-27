<script setup lang="ts">
import { computed, ref } from 'vue'
import { api } from '../lib/api'
import { describeFilters } from '../lib/filters'
import { formatCompact, formatNumber, formatPercent } from '../lib/format'
import type { Dataset, Measure, Segment } from '../lib/types'
import { useQuery } from '../lib/useQuery'
import '../styles/compare.css'
import TrendChart from './TrendChart.vue'

const props = defineProps<{ dataset: Dataset; segments: Segment[]; measure: Measure; measureLabel: string }>()
const emit = defineEmits<{ open: [segment: Segment]; split: [column: string] }>()

const chosen = ref(props.dataset.dimensions[0] ?? '')
const top = computed(() =>
  props.dataset.dimensions.includes(chosen.value) ? chosen.value : (props.dataset.dimensions[0] ?? null),
)
// `segments` ikut dibaca supaya perbandingan dimuat ulang saat segmen berubah.
const { data, error, loading } = useQuery(
  () => ({ measure: props.measure, top: top.value, segments: props.segments, dataset: props.dataset }),
  ({ measure, top }, signal) => api.compare(props.dataset.id, { measure, top }, signal),
)
const results = computed(() =>
  (data.value ?? []).flatMap((result) => {
    const segment = props.segments.find((s) => s.id === result.id)
    return segment ? [{ ...result, segment }] : []
  }),
)
const max = computed(() => Math.max(0, ...results.value.map((r) => r.amount)))
const additive = computed(() => !props.measure.column || props.measure.agg === 'sum')
const domain = computed((): [number, number] => {
  const amounts = results.value.flatMap((r) => r.trend.map((p) => p.amount))
  return [Math.min(0, ...amounts), Math.max(0, ...amounts)]
})
const width = (amount: number) => `${max.value > 0 ? (Math.max(0, amount) / max.value) * 65 : 0}%`
</script>

<template>
  <p v-if="error" class="notice" role="alert">{{ error }}</p>
  <div v-else-if="data && !results.length && !loading" class="notice">
    <h2>Belum ada segmen untuk dibandingkan</h2>
    <p>Pasang filter lalu pilih “Simpan filter ini”, atau buat satu segmen untuk tiap nilai di kolom ini:</p>
    <div class="notice-actions">
      <button v-for="column in dataset.dimensions.slice(0, 6)" :key="column" class="button" @click="emit('split', column)">
        {{ column }}
      </button>
    </div>
  </div>
  <div v-else-if="results.length" class="compare" :class="{ refreshing: loading }">
    <div class="compare-head">
      <h2>{{ measureLabel }} per segmen</h2>
      <label v-if="top" class="field">
        Tampilkan teratas dari
        <select class="select" :value="top" @change="chosen = ($event.target as HTMLSelectElement).value">
          <option v-for="name in dataset.dimensions" :key="name">{{ name }}</option>
        </select>
      </label>
    </div>
    <div class="table-scroll">
      <table>
        <thead>
          <tr>
            <th>Segmen</th>
            <th class="compare-bar">{{ measureLabel }}</th>
            <th v-if="additive" class="number">% semua data</th>
            <th class="number">Baris</th>
            <th v-if="dataset.date" class="compare-trend">Tren per bulan, skala sama</th>
            <th v-if="top">{{ top }} teratas</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="r in results" :key="r.id">
            <th scope="row">
              <button class="link" @click="emit('open', r.segment)">{{ r.segment.name }}</button>
              <p class="muted small">{{ describeFilters(r.segment.filters) }}</p>
            </th>
            <td class="compare-bar" :title="formatNumber(r.amount)">
              <span class="compare-fill" :style="{ width: width(r.amount) }" />{{ formatCompact(r.amount) }}
            </td>
            <td v-if="additive" class="number">{{ r.share === null ? '–' : formatPercent(r.share) }}</td>
            <td class="number">{{ formatNumber(r.rows) }}</td>
            <td v-if="dataset.date" class="compare-trend">
              <TrendChart :points="r.trend" :label="`${measureLabel} ${r.segment.name}`" :domain="domain" :height="68" />
            </td>
            <td v-if="top">
              <p v-for="item in r.top" :key="item.name">
                {{ item.name }} <span class="muted small">{{ formatCompact(item.amount) }}</span>
              </p>
            </td>
          </tr>
        </tbody>
      </table>
    </div>
    <p class="muted small">
      Perbandingan memakai semua data, tidak ikut filter yang sedang aktif. Isi segmen boleh beririsan, jadi totalnya
      bisa lebih dari 100%.
    </p>
  </div>
</template>
