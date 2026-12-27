<script setup lang="ts">
import { computed, ref } from 'vue'
import { api } from '../lib/api'
import { formatNumber } from '../lib/format'
import type { Column, Dataset, Filter, Filters } from '../lib/types'
import { useQuery } from '../lib/useQuery'

const MAX_OPTIONS = 200

const props = defineProps<{ dataset: Dataset; filters: Filters; column: Column }>()
const emit = defineEmits<{ filter: [filter: Filter | null] }>()

const search = ref('')
const filter = computed(() => props.filters[props.column.name])
const selected = computed(() => new Set(filter.value?.kind === 'in' ? filter.value.values : []))

// Jumlah mengikuti filter lain; filter kolom ini sendiri tidak dikirim supaya daftar tidak dimuat ulang tiap klik.
const others = computed(() => {
  const { [props.column.name]: _, ...rest } = props.filters
  return JSON.stringify(rest)
})
const { data: options, error } = useQuery(
  () => others.value,
  (filters, signal) =>
    api.values(props.dataset.id, { column: props.column.name, filters: JSON.parse(filters) as Filters }, signal),
)
const matches = computed(() => {
  const query = search.value.trim().toLowerCase()
  return (options.value ?? []).filter((o) => (o.value || '(kosong)').toLowerCase().includes(query))
})

const apply = (values: Set<string>) => emit('filter', values.size ? { kind: 'in', values: [...values] } : null)

function toggle(value: string) {
  const next = new Set(selected.value)
  if (!next.delete(value)) next.add(value)
  apply(next)
}
</script>

<template>
  <input
    v-model="search"
    class="input"
    type="search"
    data-autofocus
    :placeholder="`Cari ${column.name.toLowerCase()}`"
    :aria-label="`Cari ${column.name}`"
  />
  <p v-if="error" class="small" role="alert">{{ error }}</p>
  <div class="options">
    <label v-for="{ value, count } in matches.slice(0, MAX_OPTIONS)" :key="value" class="option">
      <input type="checkbox" :checked="selected.has(value)" @change="toggle(value)" />
      <span class="truncate" :title="value">{{ value || '(kosong)' }}</span>
      <span class="count">{{ formatNumber(count) }}</span>
    </label>
    <p v-if="options && !matches.length" class="muted small">Tidak ada yang cocok.</p>
    <p v-if="matches.length > MAX_OPTIONS" class="muted small">
      {{ formatNumber(matches.length - MAX_OPTIONS) }} lainnya belum tampil. Persempit dengan pencarian.
    </p>
  </div>
  <div class="popover-actions">
    <button class="link" @click="apply(new Set([...selected, ...matches.map((o) => o.value)]))">
      {{ search ? 'Pilih hasil pencarian' : 'Pilih semua' }}
    </button>
    <button class="link" :disabled="!filter" @click="emit('filter', null)">Kosongkan</button>
  </div>
</template>
