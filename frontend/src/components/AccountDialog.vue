<script setup lang="ts">
import { onMounted, ref, shallowRef, useTemplateRef } from 'vue'
import { api } from '../lib/api'
import type { User } from '../lib/types'
import { messageOf } from '../lib/useQuery'
import '../styles/account.css'
import '../styles/columns.css'

const props = defineProps<{ user: User }>()
const emit = defineEmits<{ close: [] }>()

const dialog = useTemplateRef('dialog')
const busy = ref(false)
const failure = ref<string | null>(null)
const done = ref<string | null>(null)

async function attempt(work: () => Promise<void>) {
  busy.value = true
  failure.value = done.value = null
  try {
    await work()
  } catch (cause) {
    failure.value = messageOf(cause)
  } finally {
    busy.value = false
  }
}

const current = ref('')
const next = ref('')
const change = () =>
  attempt(async () => {
    await api.changePassword({ current: current.value, next: next.value })
    current.value = next.value = ''
    done.value = 'Password diganti. Perangkat lain harus masuk lagi.'
  })

const users = shallowRef<User[]>([])
const newName = ref('')
/** Password acak yang hanya ditampilkan sekali. */
const issued = shallowRef<{ name: string; password: string } | null>(null)

const load = async () => void (users.value = (await api.users()).filter((u) => u.id !== props.user.id))
const add = () =>
  attempt(async () => {
    const name = newName.value.trim().toLowerCase()
    issued.value = { name, ...(await api.addUser(name)) }
    newName.value = ''
    await load()
  })
const reset = (user: User) =>
  attempt(async () => {
    if (!confirm(`Buat password baru untuk ${user.name}? Password lamanya tidak berlaku lagi.`)) return
    issued.value = { name: user.name, ...(await api.resetPassword(user.id)) }
  })
const remove = (user: User) =>
  attempt(async () => {
    if (!confirm(`Hapus akun ${user.name}? Semua file dan segmen miliknya ikut terhapus dan tidak bisa dikembalikan.`)) return
    await api.removeUser(user.id)
    if (issued.value?.name === user.name) issued.value = null
    await load()
  })

onMounted(() => {
  dialog.value?.showModal()
  if (props.user.admin) void attempt(load)
})
</script>

<template>
  <dialog ref="dialog" class="columns" aria-labelledby="account-title" @close="emit('close')">
    <h2 id="account-title">Akun {{ user.name }}</h2>
    <form class="account-form" @submit.prevent="change">
      <input type="text" :value="user.name" autocomplete="username" hidden />
      <label class="login-field">
        Password sekarang
        <input v-model="current" class="input" type="password" autocomplete="current-password" maxlength="200" required />
      </label>
      <label class="login-field">
        Password baru
        <input
          v-model="next"
          class="input"
          type="password"
          autocomplete="new-password"
          minlength="8"
          maxlength="200"
          required
        />
      </label>
      <button class="button" :disabled="busy">Ganti password</button>
    </form>
    <p v-if="failure" class="invalid" role="alert">{{ failure }}</p>
    <p v-if="done" role="status">{{ done }}</p>

    <template v-if="user.admin">
      <h3>Akun lain</h3>
      <p class="muted small">Tiap akun hanya bisa melihat file dan segmennya sendiri.</p>
      <p v-if="issued" class="issued" role="status">
        Password untuk <strong>{{ issued.name }}</strong
        >: <code>{{ issued.password }}</code>
        <span class="muted small">Catat sekarang, karena tidak ditampilkan lagi. Bisa diganti setelah masuk.</span>
      </p>
      <ul>
        <li v-for="u in users" :key="u.id">
          <span class="truncate">{{ u.name }}</span>
          <span class="account-actions">
            <button class="button" :disabled="busy" :aria-label="`Password baru untuk ${u.name}`" @click="reset(u)">
              Password baru
            </button>
            <button class="button" :disabled="busy" :aria-label="`Hapus akun ${u.name}`" @click="remove(u)">Hapus</button>
          </span>
        </li>
      </ul>
      <form class="account-form" @submit.prevent="add">
        <label class="login-field">
          Akun baru
          <input v-model="newName" class="input" minlength="3" maxlength="40" autocapitalize="none" autocomplete="off" required />
        </label>
        <button class="button" :disabled="busy">Tambah akun</button>
      </form>
    </template>
    <button class="button primary" @click="dialog?.close()">Selesai</button>
  </dialog>
</template>
