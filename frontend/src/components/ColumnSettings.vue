<script setup lang="ts">
import { onMounted, useTemplateRef } from 'vue'
import { formatNumber } from '../lib/format'
import type { Column, ColumnType, Dataset } from '../lib/types'
import '../styles/columns.css'

const TYPES: [ColumnType, string][] = [
  ['category', 'Kategori (bisa jadi titik)'],
  ['date', 'Tanggal'],
  ['number', 'Angka'],
  ['text', 'Teks bebas (tidak dianalisis)'],
]

defineProps<{ dataset: Dataset; busy: boolean }>()
const emit = defineEmits<{ type: [column: Column, type: ColumnType]; close: [] }>()

const dialog = useTemplateRef('dialog')
onMounted(() => dialog.value?.showModal())
</script>

<template>
  <dialog ref="dialog" class="columns" aria-labelledby="columns-title" @close="emit('close')">
    <h2 id="columns-title">Tipe kolom</h2>
    <p class="muted">Tipe ditebak dari isi file. Ubah kalau ada yang keliru.</p>
    <ul>
      <li v-for="column in dataset.columns" :key="column.name">
        <div>
          <p class="truncate" :title="column.name">{{ column.name }}</p>
          <p class="muted small">
            {{ formatNumber(column.distinct) }} nilai berbeda
            <strong v-if="column.invalid" class="invalid">
              · {{ formatNumber(column.invalid) }} sel tidak terbaca, dianggap kosong
            </strong>
          </p>
        </div>
        <select
          class="select"
          :aria-label="`Tipe ${column.name}`"
          :value="column.type"
          :disabled="busy"
          @change="emit('type', column, ($event.target as HTMLSelectElement).value as ColumnType)"
        >
          <option v-for="[type, label] in TYPES" :key="type" :value="type">{{ label }}</option>
        </select>
      </li>
    </ul>
    <button class="button primary" @click="dialog?.close()">Selesai</button>
  </dialog>
</template>
