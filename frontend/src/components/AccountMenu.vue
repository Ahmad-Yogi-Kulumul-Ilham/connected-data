<script setup lang="ts">
import { ref } from 'vue'
import type { User } from '../lib/types'
import AccountDialog from './AccountDialog.vue'
import PopoverMenu from './PopoverMenu.vue'

defineProps<{ user: User }>()
const emit = defineEmits<{ logout: [] }>()

const settings = ref(false)
</script>

<template>
  <PopoverMenu class="account">
    <template #label><span class="visually-hidden">Akun </span>{{ user.name }}</template>
    <template #default="{ close }">
      <div class="options">
        <button class="option" @click="((settings = true), close())">
          {{ user.admin ? 'Password dan akun lain' : 'Ganti password' }}
        </button>
        <button class="option" @click="emit('logout')">Keluar</button>
      </div>
    </template>
  </PopoverMenu>
  <AccountDialog v-if="settings" :user="user" @close="settings = false" />
</template>
