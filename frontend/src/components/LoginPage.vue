<script setup lang="ts">
import { ref } from 'vue'
import { api } from '../lib/api'
import type { User } from '../lib/types'
import { messageOf } from '../lib/useQuery'
import '../styles/account.css'
import NetworkArt from './NetworkArt.vue'

/** `setup`: belum ada akun, jadi yang diisi adalah akun pertama. */
const props = defineProps<{ setup: boolean }>()
const emit = defineEmits<{ enter: [user: User] }>()

const name = ref('')
const password = ref('')
const busy = ref(false)
const failure = ref<string | null>(null)

async function submit() {
  busy.value = true
  failure.value = null
  try {
    const body = { name: name.value, password: password.value }
    emit('enter', await (props.setup ? api.setup(body) : api.login(body)))
  } catch (cause) {
    failure.value = messageOf(cause)
    password.value = ''
  } finally {
    busy.value = false
  }
}
</script>

<template>
  <main class="login">
    <div class="login-side">
      <p class="brand"><img src="/favicon.svg" alt="" /><strong>Connected Data</strong></p>
      <NetworkArt />
      <p class="login-pitch">Temukan pola yang saling terhubung di data Excel dan CSV.</p>
    </div>
    <form class="login-form" @submit.prevent="submit">
      <img src="/favicon.svg" alt="" width="44" height="44" />
      <h1>{{ setup ? 'Buat akun pertama' : 'Masuk' }}</h1>
      <p class="muted">
        {{
          setup
            ? 'Akun ini jadi admin dan bisa membuat akun lain. File yang sudah tersimpan otomatis jadi miliknya.'
            : 'Masuk untuk membuka datamu di Connected Data.'
        }}
      </p>
      <label class="login-field">
        Nama akun
        <input v-model="name" class="input" autocomplete="username" autocapitalize="none" maxlength="40" required autofocus />
      </label>
      <label class="login-field">
        Password{{ setup ? ' (minimal 8 karakter)' : '' }}
        <input
          v-model="password"
          class="input"
          type="password"
          :autocomplete="setup ? 'new-password' : 'current-password'"
          :minlength="setup ? 8 : undefined"
          maxlength="200"
          required
        />
      </label>
      <p v-if="failure" class="invalid" role="alert">{{ failure }}</p>
      <button class="button primary" :disabled="busy">{{ busy ? 'Sebentar…' : setup ? 'Buat akun' : 'Masuk' }}</button>
      <p v-if="!setup" class="muted small">Lupa password? Minta admin membuatkan yang baru.</p>
    </form>
  </main>
</template>
