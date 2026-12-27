<script setup lang="ts">
import { computed, onMounted, ref, shallowRef, useTemplateRef } from 'vue'
import { api } from '../lib/api'
import { formatNumber, formatTime } from '../lib/format'
import type { Upload } from '../lib/types'
import { messageOf } from '../lib/useQuery'
import '../styles/home.css'

const props = defineProps<{ opening: boolean; error: string | null }>()
const emit = defineEmits<{ open: [id: number] }>()

const input = useTemplateRef('input')
const over = ref(false)
const sending = ref(false)
const failure = ref<string | null>(null)
const uploads = shallowRef<Upload[]>([])
const busy = computed(() => sending.value || props.opening)
const message = computed(() => failure.value ?? props.error)

async function attempt(work: () => Promise<void>) {
  failure.value = null
  sending.value = true
  try {
    await work()
  } catch (cause) {
    failure.value = messageOf(cause)
  } finally {
    sending.value = false
  }
}

const send = (work: () => Promise<Upload>) => attempt(async () => emit('open', (await work()).sheets[0].id))

function pick(event: Event) {
  const element = event.target as HTMLInputElement
  const file = element.files?.[0]
  element.value = ''
  if (file) void send(() => api.upload(file))
}

function drop(event: DragEvent) {
  over.value = false
  const file = event.dataTransfer?.files[0]
  if (file && !busy.value) void send(() => api.upload(file))
}

function remove(upload: Upload) {
  if (!confirm(`Hapus “${upload.fileName}” dari database? File aslimu tidak ikut terhapus.`)) return
  void attempt(async () => {
    await api.removeUpload(upload.id)
    uploads.value = uploads.value.filter((u) => u.id !== upload.id)
  })
}

const rowsOf = (upload: Upload) => upload.sheets.reduce((sum, sheet) => sum + sheet.rowCount, 0)

onMounted(async () => {
  try {
    uploads.value = await api.uploads()
  } catch (cause) {
    failure.value = messageOf(cause)
  }
})
</script>

<template>
  <main class="home">
    <div>
      <h1>Connected Data</h1>
      <p class="home-lead">Upload Excel atau CSV, lalu lihat produk, lokasi, dan data lain yang saling terhubung.</p>
    </div>
    <div class="dropzone" :class="{ over }" @dragover.prevent="over = true" @dragleave="over = false" @drop.prevent="drop">
      <input
        ref="input"
        type="file"
        accept=".xlsx,.xls,.xlsm,.xlsb,.csv,.tsv,.txt"
        class="visually-hidden"
        tabindex="-1"
        aria-label="Pilih file data"
        @change="pick"
      />
      <button class="button primary" :disabled="busy" @click="input?.click()">
        {{ busy ? 'Membuka data…' : 'Pilih file' }}
      </button>
      <p class="muted">atau tarik file .xlsx, .xls, atau .csv ke sini (maksimal 50 MB)</p>
    </div>
    <p v-if="message" class="home-error" role="alert">{{ message }}</p>
    <p>
      Belum punya file?
      <button class="link" :disabled="busy" @click="send(api.uploadSample)">Coba data contoh</button>
    </p>
    <section v-if="uploads.length" class="uploads">
      <h2>File tersimpan</h2>
      <ul>
        <li v-for="upload in uploads" :key="upload.id">
          <div>
            <button class="link truncate" :disabled="busy" @click="emit('open', upload.sheets[0].id)">
              {{ upload.fileName }}
            </button>
            <p class="muted small">
              {{ formatNumber(rowsOf(upload)) }} baris
              <template v-if="upload.sheets.length > 1"> · {{ upload.sheets.length }} sheet</template>
              · {{ formatTime(upload.createdAt) }}
            </p>
          </div>
          <button class="button" :disabled="busy" :aria-label="`Hapus ${upload.fileName}`" @click="remove(upload)">
            Hapus
          </button>
        </li>
      </ul>
    </section>
  </main>
</template>
