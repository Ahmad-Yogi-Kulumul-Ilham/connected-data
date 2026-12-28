<script setup lang="ts">
import { computed, onMounted, reactive, ref, shallowRef, useTemplateRef } from 'vue'
import { api } from '../lib/api'
import { formatNumber, formatTime } from '../lib/format'
import { chosenSheets, unevenColumns } from '../lib/merge'
import type { Upload } from '../lib/types'
import { messageOf } from '../lib/useQuery'
import '../styles/home.css'
import '../styles/popover.css'
import AppIcon from './AppIcon.vue'
import NetworkArt from './NetworkArt.vue'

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

/** Satu file langsung dibuka. Beberapa file disiapkan untuk digabungkan. */
function receive(files: File[]) {
  if (files.length === 1) return void send(() => api.upload(files[0]))
  void attempt(async () => {
    const failed: string[] = []
    const added: Upload[] = []
    for (const file of files) {
      try {
        added.push(await api.upload(file))
      } catch (cause) {
        failed.push(`${file.name}: ${messageOf(cause)}`)
      }
    }
    uploads.value = await api.uploads()
    startMerge(added.flatMap((upload) => upload.sheets.map((sheet) => sheet.id)))
    if (failed.length) throw new Error(failed.join('\n'))
  })
}

function pick(event: Event) {
  const element = event.target as HTMLInputElement
  const files = [...(element.files ?? [])]
  element.value = ''
  if (files.length) receive(files)
}

function drop(event: DragEvent) {
  over.value = false
  const files = [...(event.dataTransfer?.files ?? [])]
  if (files.length && !busy.value) receive(files)
}

const merging = ref(false)
const mergeName = ref('')
const chosen = reactive(new Set<number>())
const sheetCount = computed(() => uploads.value.reduce((sum, upload) => sum + upload.sheets.length, 0))
const sheets = computed(() => chosenSheets(uploads.value, chosen))
const uneven = computed(() => unevenColumns(sheets.value))

function startMerge(ids: number[]) {
  chosen.clear()
  ids.forEach((id) => chosen.add(id))
  mergeName.value = 'Gabungan'
  merging.value = true
}

const toggle = (id: number) => void (chosen.delete(id) || chosen.add(id))
const merge = () => send(() => api.mergeUploads(mergeName.value.trim(), sheets.value.map((sheet) => sheet.id)))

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
    <header class="home-top">
      <p class="brand"><img src="/favicon.svg" alt="" /><strong>Connected Data</strong></p>
      <slot name="account" />
    </header>
    <div class="home-body">
      <div>
        <h1>Lihat apa yang saling terhubung di datamu</h1>
        <p class="home-lead">Upload Excel atau CSV, lalu temukan produk, lokasi, dan data lain yang polanya mirip.</p>
        <p class="home-sample">
          Belum punya file?
          <button class="link" :disabled="busy" @click="send(api.uploadSample)">Coba data contoh</button>
        </p>
        <NetworkArt />
      </div>
      <div class="home-work">
        <div
          class="dropzone"
          :class="{ over }"
          @dragover.prevent="over = true"
          @dragleave="over = false"
          @drop.prevent="drop"
        >
          <input
            ref="input"
            type="file"
            multiple
            accept=".xlsx,.xls,.xlsm,.xlsb,.csv,.tsv,.txt"
            class="visually-hidden"
            tabindex="-1"
            aria-label="Pilih file data"
            @change="pick"
          />
          <AppIcon name="upload" />
          <h2>Tarik file ke sini</h2>
          <button class="button primary" :disabled="busy" @click="input?.click()">
            {{ busy ? 'Membuka data…' : 'Pilih file' }}
          </button>
          <p class="muted small">Satu atau beberapa file .xlsx, .xls, atau .csv. Maksimal 50 MB per file.</p>
        </div>
        <p v-if="message" class="home-error" role="alert">{{ message }}</p>
        <section v-if="uploads.length" class="uploads">
          <div class="uploads-head">
            <h2>{{ merging ? 'Pilih yang mau digabungkan' : 'File tersimpan' }}</h2>
            <button v-if="!merging && sheetCount > 1" class="link" :disabled="busy" @click="startMerge([])">
              <AppIcon name="merge" />Gabungkan file
            </button>
          </div>
          <form v-if="merging" class="merge" @submit.prevent="merge">
            <ul>
              <li v-for="upload in uploads" :key="upload.id">
                <label v-for="sheet in upload.sheets" :key="sheet.id" class="option">
                  <input type="checkbox" :checked="chosen.has(sheet.id)" @change="toggle(sheet.id)" />
                  <span class="truncate">
                    {{ upload.fileName }}<template v-if="upload.sheets.length > 1"> – {{ sheet.name }}</template>
                  </span>
                  <span class="count">{{ formatNumber(sheet.rowCount) }} baris</span>
                </label>
              </li>
            </ul>
            <p v-if="sheets.length < 2" class="muted small">
              Pilih minimal dua. Kolom dengan nama yang sama akan disatukan.
            </p>
            <p v-else-if="uneven.length" class="small">
              Tidak ada di semua file: <strong>{{ uneven.join(', ') }}</strong>. Barisnya dibiarkan kosong.
            </p>
            <p v-else class="muted small">Semua kolomnya sama. Kolom “Asal file” ditambahkan otomatis.</p>
            <div class="merge-actions">
              <input v-model="mergeName" class="input" maxlength="100" aria-label="Nama hasil gabungan" />
              <button class="button primary" :disabled="busy || sheets.length < 2 || !mergeName.trim()">
                {{ busy ? 'Menggabungkan…' : `Gabungkan ${sheets.length || ''}` }}
              </button>
              <button type="button" class="button" :disabled="busy" @click="merging = false">Batal</button>
            </div>
          </form>
          <ul v-else>
            <li v-for="upload in uploads" :key="upload.id">
              <AppIcon name="file" />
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
              <button
                class="button quiet icon-only"
                title="Hapus"
                :disabled="busy"
                :aria-label="`Hapus ${upload.fileName}`"
                @click="remove(upload)"
              >
                <AppIcon name="trash" />
              </button>
            </li>
          </ul>
        </section>
      </div>
    </div>
  </main>
</template>
