<script setup lang="ts">
import { computed, ref } from 'vue'
import { formatCompact, formatNumber } from '../lib/format'
import type { Graph, GraphNode } from '../lib/types'

const props = defineProps<{ graph: Graph; colorOf: (node: GraphNode) => string }>()
const selected = defineModel<string | null>('selected', { required: true })
const emit = defineEmits<{ hover: [id: string | null] }>()

const search = ref('')
const nodes = computed(() => {
  const query = search.value.trim().toLowerCase()
  return props.graph.nodes.filter((n) => n.value.toLowerCase().includes(query)).sort((a, b) => b.amount - a.amount)
})
</script>

<template>
  <aside class="node-list" aria-label="Daftar titik">
    <input v-model="search" class="input" type="search" placeholder="Cari di graf" aria-label="Cari di graf" />
    <ul>
      <li v-for="node in nodes" :key="node.id">
        <button
          class="option"
          :aria-pressed="node.id === selected"
          @click="selected = node.id === selected ? null : node.id"
          @pointerenter="emit('hover', node.id)"
          @pointerleave="emit('hover', null)"
        >
          <span class="dot" :style="{ background: colorOf(node) }" />
          <span class="truncate" :title="node.value">{{ node.value }}</span>
          <span class="count">{{ formatCompact(node.amount) }}</span>
        </button>
      </li>
    </ul>
    <p v-if="!nodes.length" class="muted small">Tidak ada yang cocok.</p>
    <p v-if="graph.hidden" class="muted small">
      {{ formatNumber(graph.hidden) }} nilai yang lebih kecil tidak digambar. Naikkan “Titik maks.” atau pakai filter.
    </p>
  </aside>
</template>
