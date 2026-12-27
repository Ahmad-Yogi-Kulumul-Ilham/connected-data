<script setup lang="ts">
import { computed } from 'vue'
import { formatDate } from '../lib/format'
import type { Column, Filter } from '../lib/types'

const props = defineProps<{ column: Column; filter?: Filter }>()
const emit = defineEmits<{ filter: [filter: Filter | null]; close: [] }>()

const bounds = computed(() => props.column.bounds as [string, string] | null)
const min = computed(() => (props.filter?.kind === 'range' ? (props.filter.min as string | null) : null))
const max = computed(() => (props.filter?.kind === 'range' ? (props.filter.max as string | null) : null))

const shiftDays = (iso: string, days: number) =>
  new Date(Date.parse(iso) + days * 86_400_000).toISOString().slice(0, 10)

const presets = computed(() => {
  if (!bounds.value) return []
  const [first, last] = bounds.value
  const lastYear = Number(last.slice(0, 4))
  const years = [0, 1, 2, 3].map((i) => lastYear - i).filter((y) => y >= Number(first.slice(0, 4)))
  const list: [label: string, min: string | null, max: string | null][] = [
    ['Semua tanggal', null, null],
    ['30 hari terakhir', shiftDays(last, -29), last],
    ['90 hari terakhir', shiftDays(last, -89), last],
    ['Bulan terakhir', `${last.slice(0, 7)}-01`, last],
    ...years.map((y): [string, string, string] => [`Tahun ${y}`, `${y}-01-01`, `${y}-12-31`]),
  ]
  return list.map(([label, a, b]) => ({ label, min: a, max: b, active: min.value === a && max.value === b }))
})

const set = (a: string | null, b: string | null) => emit('filter', a || b ? { kind: 'range', min: a, max: b } : null)
const valueOf = (event: Event) => (event.target as HTMLInputElement).value || null
</script>

<template>
  <p v-if="!bounds" class="muted">Kolom ini tidak berisi tanggal.</p>
  <template v-else>
    <p class="muted small">Dihitung dari tanggal terakhir di data, {{ formatDate(bounds[1]) }}.</p>
    <div class="options">
      <button
        v-for="preset in presets"
        :key="preset.label"
        class="option"
        :aria-pressed="preset.active"
        @click="(set(preset.min, preset.max), emit('close'))"
      >
        <span class="truncate">{{ preset.label }}</span>
        <span class="check" aria-hidden="true">{{ preset.active ? '✓' : '' }}</span>
      </button>
    </div>
    <div class="popover-actions range">
      <label>
        Dari
        <input
          class="input"
          type="date"
          :min="bounds[0]"
          :max="max ?? bounds[1]"
          :value="min ?? ''"
          @change="set(valueOf($event), max)"
        />
      </label>
      <label>
        Sampai
        <input
          class="input"
          type="date"
          :min="min ?? bounds[0]"
          :max="bounds[1]"
          :value="max ?? ''"
          @change="set(min, valueOf($event))"
        />
      </label>
    </div>
  </template>
</template>
