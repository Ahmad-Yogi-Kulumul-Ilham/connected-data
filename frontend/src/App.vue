<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, shallowRef } from 'vue'
import HomePage from './components/HomePage.vue'
import WorkspacePage from './components/WorkspacePage.vue'
import { api } from './lib/api'
import type { Dataset } from './lib/types'
import { messageOf } from './lib/useQuery'

const dataset = shallowRef<Dataset | null>(null)
const error = ref<string | null>(null)
const opening = ref(false)

// Alamat `#/data/12` membuat refresh dan tombol kembali tetap di file yang sama.
const idFromUrl = () => Number(/^#\/data\/(\d+)$/.exec(location.hash)?.[1]) || null

async function sync() {
  const id = idFromUrl()
  error.value = null
  if (!id) {
    dataset.value = null
    return
  }
  if (id === dataset.value?.id) return
  opening.value = true
  try {
    const found = await api.dataset(id)
    if (idFromUrl() === id) dataset.value = found
  } catch (cause) {
    if (idFromUrl() === id) {
      dataset.value = null
      error.value = messageOf(cause)
    }
  } finally {
    opening.value = false
  }
}

const open = (id: number) => (location.hash = `#/data/${id}`)
const close = () => (location.hash = '#/')

onMounted(() => {
  addEventListener('hashchange', sync)
  void sync()
})
onBeforeUnmount(() => removeEventListener('hashchange', sync))
</script>

<template>
  <WorkspacePage
    v-if="dataset"
    :key="dataset.id"
    :dataset="dataset"
    @update="dataset = $event"
    @open="open"
    @close="close"
  />
  <HomePage v-else :opening="opening" :error="error" @open="open" />
</template>
