<script setup lang="ts">
import { computed, ref } from 'vue'
import { describeFilter, withFilter } from '../lib/filters'
import type { Column, Dataset, Filter, Filters } from '../lib/types'
import CategoryFilter from './CategoryFilter.vue'
import DateFilter from './DateFilter.vue'
import NumberFilter from './NumberFilter.vue'
import PopoverMenu from './PopoverMenu.vue'

const VISIBLE = 7

const props = defineProps<{ dataset: Dataset }>()
const filters = defineModel<Filters>({ required: true })

const expanded = ref(false)
const columns = computed(() => {
  const all = props.dataset.columns
  return [
    ...all.filter((c) => c.type === 'date'),
    ...props.dataset.dimensions.map((name) => all.find((c) => c.name === name)!),
    ...all.filter((c) => c.type === 'number'),
  ]
})
const shown = computed(() => columns.value.filter((c, i) => expanded.value || i < VISIBLE || filters.value[c.name]))
const hidden = computed(() => columns.value.length - shown.value.length)

const set = (column: Column, filter: Filter | null) => (filters.value = withFilter(filters.value, column.name, filter))
</script>

<template>
  <div class="bar" role="group" aria-label="Filter">
    <span class="bar-title">Filter</span>
    <PopoverMenu v-for="column in shown" :key="column.name" :active="!!filters[column.name]">
      <template #label>
        {{ column.name }}<strong v-if="filters[column.name]">: {{ describeFilter(filters[column.name]) }}</strong>
      </template>
      <template #default="{ close }">
        <DateFilter
          v-if="column.type === 'date'"
          :column="column"
          :filter="filters[column.name]"
          @filter="set(column, $event)"
          @close="close"
        />
        <NumberFilter
          v-else-if="column.type === 'number'"
          :column="column"
          :filter="filters[column.name]"
          @filter="set(column, $event)"
        />
        <CategoryFilter v-else :dataset="dataset" :filters="filters" :column="column" @filter="set(column, $event)" />
      </template>
    </PopoverMenu>
    <button v-if="hidden > 0" class="link" @click="expanded = true">+{{ hidden }} kolom lain</button>
    <button v-if="Object.keys(filters).length" class="link" @click="filters = {}">Hapus semua filter</button>
    <div class="bar-end"><slot /></div>
  </div>
</template>
