<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, shallowRef } from 'vue'
import AccountMenu from './components/AccountMenu.vue'
import HomePage from './components/HomePage.vue'
import LoginPage from './components/LoginPage.vue'
import WorkspacePage from './components/WorkspacePage.vue'
import { api, onSignedOut } from './lib/api'
import type { Dataset, Session, User } from './lib/types'
import { messageOf } from './lib/useQuery'
import './styles/account.css'
import './styles/workspace.css'

const dataset = shallowRef<Dataset | null>(null)
const error = ref<string | null>(null)
const opening = ref(false)
const session = shallowRef<Session | null>(null)

// Alamat `#/data/12` membuat refresh dan tombol kembali tetap di file yang sama.
const idFromUrl = () => Number(/^#\/data\/(\d+)$/.exec(location.hash)?.[1]) || null

async function sync() {
  if (!session.value?.user) return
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

async function start() {
  error.value = null
  try {
    session.value = await api.session()
    await sync()
  } catch (cause) {
    error.value = messageOf(cause)
  }
}

function enter(user: User) {
  session.value = { user, setup: false }
  void sync()
}

/** Data tidak boleh tertinggal di layar setelah keluar. */
function leave() {
  dataset.value = null
  session.value = { user: null, setup: false }
}

async function logout() {
  try {
    await api.logout()
  } catch (cause) {
    alert(messageOf(cause))
    return
  }
  close()
  leave()
}

onSignedOut(() => session.value?.user && leave())
onMounted(() => {
  addEventListener('hashchange', sync)
  void start()
})
onBeforeUnmount(() => removeEventListener('hashchange', sync))
</script>

<template>
  <main v-if="!session" class="notice">
    <template v-if="error">
      <p role="alert">{{ error }}</p>
      <button class="button" @click="start">Coba lagi</button>
    </template>
  </main>
  <LoginPage v-else-if="!session.user" :setup="session.setup" @enter="enter" />
  <WorkspacePage
    v-else-if="dataset"
    :key="dataset.id"
    :dataset="dataset"
    @update="dataset = $event"
    @open="open"
    @close="close"
  >
    <template #account><AccountMenu :user="session.user" @logout="logout" /></template>
  </WorkspacePage>
  <HomePage v-else :opening="opening" :error="error" @open="open">
    <template #account><AccountMenu :user="session.user" @logout="logout" /></template>
  </HomePage>
</template>
