<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { api } from '../lib/api'
import { saveFile, withoutExtension } from '../lib/download'
import { formatDate, formatNumber } from '../lib/format'
import type { Cell, Column, Dataset, Filters, RowsRequest } from '../lib/types'
import { messageOf, useQuery } from '../lib/useQuery'
import AppIcon from './AppIcon.vue'

/** Sama dengan PAGE_SIZE di backend/src/analysis.rs. */
const PAGE = 100

const props = defineProps<{ dataset: Dataset; filters: Filters }>()

const search = ref('')
const sort = ref<RowsRequest['sort']>(null)
const page = ref(0)
const failure = ref<string | null>(null)
const preparing = ref(false)
watch([search, sort, () => props.filters], () => (page.value = 0), { flush: 'sync' })

const request = computed(
  (): RowsRequest => ({ filters: props.filters, search: search.value, sort: sort.value, page: page.value }),
)
const { data, error, loading } = useQuery(
  () => ({ body: request.value, dataset: props.dataset }),
  ({ body, dataset }, signal) => api.rows(dataset.id, body, signal),
)
const pages = computed(() => Math.max(1, Math.ceil((data.value?.total ?? 0) / PAGE)))

function show(cell: Cell, column: Column): string {
  if (cell === null) return ''
  if (typeof cell === 'number') return formatNumber(cell)
  return column.type === 'date' ? formatDate(cell) : cell
}

function sortBy(column: Column) {
  const down = sort.value?.column === column.name ? !sort.value.down : column.type === 'number'
  sort.value = { column: column.name, down }
}

const direction = (column: Column) => {
  if (sort.value?.column !== column.name) return 'none'
  return sort.value.down ? 'descending' : 'ascending'
}
const ARROWS = { none: '', ascending: ' ↑', descending: ' ↓' }

async function download(format: 'xlsx' | 'csv') {
  failure.value = null
  preparing.value = true
  try {
    const content = await api.download(props.dataset.id, format, request.value)
    saveFile(content, `${withoutExtension(props.dataset.fileName)} - terfilter.${format}`)
  } catch (cause) {
    failure.value = messageOf(cause)
  } finally {
    preparing.value = false
  }
}
</script>

<template>
  <div class="data-table">
    <div class="table-head">
      <input v-model="search" class="input" type="search" placeholder="Cari di semua kolom" aria-label="Cari di semua kolom" />
      <span v-if="data" class="muted">{{ formatNumber(data.total) }} baris</span>
      <span class="spacer" />
      <button class="button" :disabled="preparing || !data?.total" @click="download('xlsx')">
        <AppIcon name="download" />Unduh Excel
      </button>
      <button class="button" :disabled="preparing || !data?.total" @click="download('csv')">
        <AppIcon name="download" />Unduh CSV
      </button>
    </div>
    <p v-if="error ?? failure" class="invalid" role="alert">{{ error ?? failure }}</p>
    <div v-if="data" class="table-scroll" :class="{ refreshing: loading }">
      <table>
        <thead>
          <tr>
            <th
              v-for="column in dataset.columns"
              :key="column.name"
              :class="{ number: column.type === 'number' }"
              :aria-sort="direction(column)"
            >
              <button class="sort" @click="sortBy(column)">
                {{ column.name }}<span aria-hidden="true">{{ ARROWS[direction(column)] }}</span>
              </button>
            </th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="(row, i) in data.rows" :key="i">
            <td v-for="column in dataset.columns" :key="column.name" :class="{ number: column.type === 'number' }">
              {{ show(row[column.index], column) }}
            </td>
          </tr>
        </tbody>
      </table>
    </div>
    <div v-if="pages > 1" class="table-head">
      <button class="button" :disabled="page === 0" @click="page--">Sebelumnya</button>
      <span class="muted">Halaman {{ formatNumber(page + 1) }} dari {{ formatNumber(pages) }}</span>
      <button class="button" :disabled="page >= pages - 1" @click="page++">Berikutnya</button>
    </div>
  </div>
</template>
