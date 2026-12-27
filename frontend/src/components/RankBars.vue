<script setup lang="ts">
import { computed } from 'vue'
import { formatCompact, formatNumber } from '../lib/format'
import type { Ranked } from '../lib/types'
import '../styles/charts.css'

/** Batang mendatar dengan satu warna; panjangnya relatif ke nilai terbesar. */
const props = defineProps<{ items: Ranked[] }>()
const max = computed(() => Math.max(0, ...props.items.map((item) => item.amount)))
const width = (amount: number) => `${max.value > 0 ? (Math.max(0, amount) / max.value) * 100 : 0}%`
</script>

<template>
  <ul class="bars">
    <li v-for="item in items" :key="item.name" :title="`${item.name}: ${formatNumber(item.amount)}`">
      <span class="truncate">{{ item.name }}</span>
      <span class="bar-value">{{ formatCompact(item.amount) }}</span>
      <span class="bar-track"><span :style="{ width: width(item.amount) }" /></span>
    </li>
  </ul>
</template>
