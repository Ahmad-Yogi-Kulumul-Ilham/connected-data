import { ref, shallowRef, watch, type Ref } from 'vue'

/**
 * Ambil data setiap kali `input` berubah. Hasil lama tetap tampil selama memuat,
 * dan jawaban yang sudah kedaluwarsa dibuang.
 */
export function useQuery<I, T>(input: () => I, fetcher: (input: I, signal: AbortSignal) => Promise<T>) {
  const data = shallowRef<T | null>(null) as Ref<T | null>
  const error = ref<string | null>(null)
  const loading = ref(false)

  watch(
    input,
    async (value, _, onCleanup) => {
      const controller = new AbortController()
      onCleanup(() => controller.abort())
      loading.value = true
      try {
        const result = await fetcher(value, controller.signal)
        if (controller.signal.aborted) return
        data.value = result
        error.value = null
      } catch (cause) {
        if (controller.signal.aborted) return
        error.value = messageOf(cause)
      }
      loading.value = false
    },
    { immediate: true },
  )
  return { data, error, loading }
}

export const messageOf = (cause: unknown) => (cause instanceof Error ? cause.message : 'Terjadi kesalahan. Coba lagi.')
