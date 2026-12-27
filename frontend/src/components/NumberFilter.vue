<script setup lang="ts">
import { ref } from 'vue'
import { formatNumber } from '../lib/format'
import type { Column, Filter } from '../lib/types'

const props = defineProps<{ column: Column; filter?: Filter }>()
const emit = defineEmits<{ filter: [filter: Filter | null] }>()

const start = props.filter?.kind === 'range' ? props.filter : null
// v-model pada input angka menghasilkan number, atau '' saat kosong.
const min = ref<number | ''>((start?.min as number | null) ?? '')
const max = ref<number | ''>((start?.max as number | null) ?? '')

function send() {
  const a = min.value === '' ? null : min.value
  const b = max.value === '' ? null : max.value
  emit('filter', a === null && b === null ? null : { kind: 'range', min: a, max: b })
}

function clear() {
  min.value = max.value = ''
  send()
}
</script>

<template>
  <p class="muted small">
    <template v-if="column.bounds">
      Isi data: {{ formatNumber(column.bounds[0] as number) }} sampai {{ formatNumber(column.bounds[1] as number) }}
    </template>
    <template v-else>Kolom ini kosong.</template>
  </p>
  <div class="range">
    <label>
      Minimal
      <input v-model="min" class="input" type="number" step="any" data-autofocus @input="send" />
    </label>
    <label>
      Maksimal
      <input v-model="max" class="input" type="number" step="any" @input="send" />
    </label>
  </div>
  <div class="popover-actions">
    <button class="link" :disabled="!filter" @click="clear">Kosongkan</button>
  </div>
</template>
