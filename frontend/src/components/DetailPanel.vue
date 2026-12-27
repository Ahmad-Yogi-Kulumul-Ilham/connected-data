<script setup lang="ts">
import { computed } from 'vue'
import { api } from '../lib/api'
import { formatCompact, formatMonth, formatNumber, formatPercent } from '../lib/format'
import { neighbours, type Neighbour } from '../lib/graph'
import type { Dataset, Filters, Graph, Measure } from '../lib/types'
import { useQuery } from '../lib/useQuery'
import RankBars from './RankBars.vue'
import TrendChart from './TrendChart.vue'

const props = defineProps<{
  dataset: Dataset
  filters: Filters
  graph: Graph
  mode: 'similar' | 'related'
  measure: Measure
  measureLabel: string
}>()
const selected = defineModel<string | null>('selected', { required: true })
const emit = defineEmits<{
  filter: [column: string, values: string[]]
  group: [name: string, column: string, values: string[]]
}>()

const node = computed(() => props.graph.nodes.find((n) => n.id === selected.value) ?? null)
const near = computed(() =>
  (node.value ? neighbours(props.graph, node.value.id) : []).flatMap((n) => {
    const other = props.graph.nodes.find((o) => o.id === n.id)
    return other ? [{ ...n, node: other }] : []
  }),
)
const { data: summary, error, loading } = useQuery(
  () => ({
    filters: props.filters,
    measure: props.measure,
    item: node.value && { column: node.value.column, value: node.value.value },
  }),
  (body, signal) => api.summary(props.dataset.id, body, signal),
)

const isDate = (name: string) => props.dataset.date === name
const reasonText = ({ reasons }: Neighbour) =>
  reasons.map((r) => (isDate(r.column) ? formatMonth(r.value) : r.value)).join(', ')

function saveGroup() {
  if (!node.value) return
  const { value, column } = node.value
  emit('group', `${value} & yang mirip`, column, [value, ...near.value.map((n) => n.node.value)])
}
</script>

<template>
  <aside class="detail" aria-label="Detail">
    <div>
      <p class="muted small">{{ node ? node.column : 'Ringkasan data yang tampil' }}</p>
      <h2>{{ node ? node.value : 'Semua titik' }}</h2>
    </div>
    <p v-if="error" role="alert">{{ error }}</p>
    <div v-if="summary" :class="{ refreshing: loading }">
      <p class="muted small">{{ measureLabel }}</p>
      <p class="figure" :title="formatNumber(summary.amount)">{{ formatCompact(summary.amount) }}</p>
      <p class="muted small">
        <template v-if="node && summary.share !== null">
          {{ formatPercent(summary.share) }} dari yang tampil ·
        </template>
        {{ formatNumber(summary.rows) }} baris
      </p>
    </div>
    <p v-if="!node" class="muted">Klik sebuah titik untuk melihat detail dan hubungannya.</p>
    <div v-else class="detail-actions">
      <button class="button" @click="emit('filter', node.column, [node.value])">Filter ke ini</button>
      <button v-if="mode === 'similar' && near.length" class="button" @click="saveGroup">
        Jadikan segmen dengan yang mirip
      </button>
    </div>
    <section v-if="node">
      <h3>{{ mode === 'similar' ? 'Paling mirip' : 'Paling terhubung' }}</h3>
      <p v-if="!near.length" class="muted small">
        {{ mode === 'similar' ? 'Tidak ada yang polanya cukup mirip.' : 'Tidak ada hubungan di data yang tampil.' }}
      </p>
      <ul class="near">
        <li v-for="item in near.slice(0, 6)" :key="item.id">
          <button class="link" @click="selected = item.id">{{ item.node.value }}</button>
          <span class="count">{{ formatPercent(item.strength) }}</span>
          <p class="muted small">
            <template v-if="mode === 'related'">{{ item.node.column }}</template>
            <template v-else-if="item.reasons.length">Sama-sama tinggi di {{ reasonText(item) }}</template>
          </p>
        </li>
      </ul>
    </section>
    <template v-if="summary">
      <section v-if="dataset.date" :class="{ refreshing: loading }">
        <h3>Tren per bulan</h3>
        <TrendChart :points="summary.trend" :label="measureLabel" />
      </section>
      <section v-for="part in summary.breakdowns" :key="part.column" :class="{ refreshing: loading }">
        <h3>{{ part.column }} teratas</h3>
        <RankBars :items="part.items" />
      </section>
    </template>
  </aside>
</template>
