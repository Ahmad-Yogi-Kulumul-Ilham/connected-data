<script setup lang="ts">
import { computed, ref, shallowRef } from 'vue'
import { describeFilters, filtersFit, sameFilters } from '../lib/filters'
import { formatNumber } from '../lib/format'
import type { Dataset, Filters, Segment } from '../lib/types'
import AppIcon from './AppIcon.vue'
import PopoverMenu from './PopoverMenu.vue'

const props = defineProps<{ dataset: Dataset; segments: Segment[] }>()
const filters = defineModel<Filters>({ required: true })
const emit = defineEmits<{
  save: [name: string]
  split: [column: string]
  rename: [id: number, name: string]
  remove: [id: number]
  clear: []
}>()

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

const editing = shallowRef<Segment | null>(null)
const draft = ref('')

function edit(segment: Segment) {
  editing.value = segment
  draft.value = segment.name
}

function finish() {
  const [segment, next] = [editing.value, draft.value.trim()]
  editing.value = null
  if (segment && next && next !== segment.name) emit('rename', segment.id, next)
}

const vPilih = {
  mounted(element: HTMLInputElement) {
    element.focus()
    element.select()
  },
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
      <form v-if="editing?.id === segment.id" @submit.prevent="finish">
        <input
          v-model="draft"
          v-pilih
          class="chip chip-input"
          maxlength="60"
          :aria-label="`Nama baru untuk ${segment.name}`"
          @keydown.esc="editing = null"
          @blur="finish"
        />
      </form>
      <button
        v-else
        class="chip truncate"
        :aria-pressed="segment.active"
        :disabled="!segment.usable"
        :title="
          segment.usable
            ? describeFilters(segment.filters)
            : 'Kolomnya tidak ada atau tipenya berubah, jadi segmen ini tidak bisa dipakai.'
        "
        @click="filters = segment.filters"
      >
        {{ segment.name }}
      </button>
      <template v-if="editing?.id !== segment.id && (segment.active || !segment.usable)">
        <button class="chip-tool" :aria-label="`Ganti nama segmen ${segment.name}`" title="Ganti nama" @click="edit(segment)">
          <AppIcon name="edit" />
        </button>
        <button
          class="chip-tool"
          :aria-label="`Hapus segmen ${segment.name}`"
          title="Hapus"
          @click="emit('remove', segment.id)"
        >
          <AppIcon name="close" />
        </button>
      </template>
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
