<script setup lang="ts">
import { computed, ref } from 'vue'
import { describeFilters, filtersFit, sameFilters } from '../lib/filters'
import { formatNumber } from '../lib/format'
import type { Dataset, Filters, Segment } from '../lib/types'
import PopoverMenu from './PopoverMenu.vue'

const props = defineProps<{ dataset: Dataset; segments: Segment[] }>()
const filters = defineModel<Filters>({ required: true })
const emit = defineEmits<{ save: [name: string]; split: [column: string]; remove: [id: number]; clear: [] }>()

const name = ref('')
const filtered = computed(() => Object.keys(filters.value).length > 0)
const items = computed(() =>
  props.segments.map((segment) => ({
    ...segment,
    usable: filtersFit(props.dataset, segment.filters),
    active: sameFilters(segment.filters, filters.value),
  })),
)
const distinctOf = (column: string) => props.dataset.columns.find((c) => c.name === column)?.distinct ?? 0

function save(close: () => void) {
  if (!name.value.trim()) return
  emit('save', name.value.trim())
  name.value = ''
  close()
}

function clear(close: () => void) {
  if (confirm(`Hapus ${props.segments.length} segmen? Data tidak ikut terhapus.`)) emit('clear')
  close()
}
</script>

<template>
  <div class="bar" role="group" aria-label="Segmen">
    <span class="bar-title">Segmen</span>
    <button class="chip" :aria-pressed="!filtered" @click="filters = {}">Semua data</button>
    <span v-for="segment in items" :key="segment.id" class="chip-group">
      <button
        class="chip truncate"
        :aria-pressed="segment.active"
        :disabled="!segment.usable"
        :title="
          segment.usable
            ? describeFilters(segment.filters)
            : 'Tipe kolomnya berubah, jadi segmen ini tidak bisa dipakai.'
        "
        @click="filters = segment.filters"
      >
        {{ segment.name }}
      </button>
      <button
        v-if="segment.active || !segment.usable"
        class="chip-remove"
        :aria-label="`Hapus segmen ${segment.name}`"
        @click="emit('remove', segment.id)"
      >
        ×
      </button>
    </span>
    <PopoverMenu v-if="filtered && !items.some((s) => s.active)">
      <template #label>Simpan filter ini</template>
      <template #default="{ close }">
        <form class="save-form" @submit.prevent="save(close)">
          <p class="muted small">{{ describeFilters(filters) }}</p>
          <input
            v-model="name"
            class="input"
            data-autofocus
            maxlength="60"
            placeholder="Misalnya: Kopi di Jawa"
            aria-label="Nama segmen"
          />
          <button class="button primary" :disabled="!name.trim()">Simpan segmen</button>
        </form>
      </template>
    </PopoverMenu>
    <PopoverMenu>
      <template #label>Buat otomatis</template>
      <template #default="{ close }">
        <p class="muted small">Satu segmen untuk tiap nilai terbesar (maksimal 8) di kolom:</p>
        <div class="options">
          <button
            v-for="column in dataset.dimensions"
            :key="column"
            class="option"
            @click="(emit('split', column), close())"
          >
            <span class="truncate">{{ column }}</span>
            <span class="count">{{ formatNumber(distinctOf(column)) }} nilai</span>
          </button>
        </div>
        <div v-if="segments.length" class="popover-actions">
          <button class="link" @click="clear(close)">Hapus semua segmen</button>
        </div>
      </template>
    </PopoverMenu>
  </div>
</template>
