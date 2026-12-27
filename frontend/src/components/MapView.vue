<script setup lang="ts">
import { computed, ref } from 'vue'
import { api } from '../lib/api'
import { formatCompact, formatNumber, formatPercent } from '../lib/format'
import type { Dataset, Filters, LocatedPlace, Measure } from '../lib/types'
import { useQuery } from '../lib/useQuery'
import '../styles/graph.css'
import MapCanvas from './MapCanvas.vue'

const props = defineProps<{ dataset: Dataset; filters: Filters; measure: Measure; measureLabel: string }>()
const emit = defineEmits<{ filter: [column: string, values: string[]] }>()

/** Kosong berarti dipilihkan server. */
const chosen = ref<string | null>(null)
const selected = ref<string | null>(null)
const hovered = ref<string | null>(null)

const { data, error, loading } = useQuery(
  () => ({
    filters: props.filters,
    measure: props.measure,
    column: chosen.value !== null && props.dataset.dimensions.includes(chosen.value) ? chosen.value : null,
  }),
  (body, signal) => api.places(props.dataset.id, body, signal),
)

const known = computed(() => (data.value?.places ?? []).filter((p): p is LocatedPlace => p.at !== null))
const unknown = computed(() => (data.value?.places ?? []).filter((p) => p.at === null))
const total = computed(() => (data.value?.places ?? []).reduce((sum, p) => sum + p.amount, 0))
const additive = computed(() => !props.measure.column || props.measure.agg === 'sum')
const current = computed(() => known.value.find((p) => p.name === selected.value) ?? null)

function choose(event: Event) {
  chosen.value = (event.target as HTMLSelectElement).value
  selected.value = null
}
</script>

<template>
  <div class="graph-view">
    <div class="graph-controls">
      <label class="field">
        Lokasi dari
        <select class="select" :value="data?.column" @change="choose">
          <option v-for="name in dataset.dimensions" :key="name">{{ name }}</option>
        </select>
      </label>
      <span v-if="data" class="muted small">
        {{ formatNumber(known.length) }} dari {{ formatNumber(data.places.length) }} lokasi dikenali
      </span>
    </div>
    <p v-if="error" class="graph-error" role="alert">{{ error }}</p>
    <div v-if="data" class="graph-body map-body">
      <div class="graph-stage" :class="{ refreshing: loading }">
        <MapCanvas
          v-if="known.length"
          v-model:selected="selected"
          v-model:hovered="hovered"
          :places="known"
          :measure-label="measureLabel"
        />
        <p v-else class="canvas-note">
          {{ data.places.length ? `Isi kolom ${data.column} belum dikenali sebagai lokasi.` : 'Tidak ada data yang cocok.' }}
        </p>
        <div v-if="known.length" class="legend small">
          <span>Luas lingkaran: {{ measureLabel }}</span>
          <span>Letak: GeoNames. Garis: Natural Earth.</span>
        </div>
      </div>
      <aside class="detail" aria-label="Daftar lokasi">
        <section v-if="current">
          <p class="muted small">{{ data.column }}</p>
          <h2>{{ current.name }}</h2>
          <p class="figure" :title="formatNumber(current.amount)">{{ formatCompact(current.amount) }}</p>
          <p class="muted small">
            {{ measureLabel }} · {{ formatNumber(current.rows) }} baris<template v-if="additive && total > 0">
              · {{ formatPercent(current.amount / total) }} dari yang tampil</template
            >
          </p>
          <button class="button map-filter" @click="emit('filter', data.column, [current.name])">Filter ke sini</button>
        </section>
        <section v-if="known.length">
          <h3>{{ measureLabel }} per {{ data.column }}</h3>
          <ul class="map-list">
            <li v-for="p in known" :key="p.name">
              <button
                class="option"
                :aria-pressed="p.name === selected"
                @click="selected = p.name === selected ? null : p.name"
                @pointerenter="hovered = p.name"
                @pointerleave="hovered = null"
              >
                <span class="truncate" :title="p.name">{{ p.name }}</span>
                <span class="count">{{ formatCompact(p.amount) }}</span>
              </button>
            </li>
          </ul>
        </section>
        <section v-if="unknown.length">
          <h3>Belum dikenali ({{ formatNumber(unknown.length) }})</h3>
          <p class="small">{{ unknown.slice(0, 20).map((p) => p.name).join(', ') }}{{ unknown.length > 20 ? ', …' : '' }}</p>
          <p class="muted small">
            Yang dikenali: kota, kabupaten, provinsi, dan negara. Untuk toko atau cabang, tambahkan kolom Latitude dan
            Longitude di file-nya.
          </p>
        </section>
        <p v-if="data.total > data.places.length" class="muted small">
          Hanya {{ formatNumber(data.places.length) }} terbesar dari {{ formatNumber(data.total) }} lokasi yang diambil.
        </p>
      </aside>
    </div>
  </div>
</template>
