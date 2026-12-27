import { onBeforeUnmount, onMounted, reactive, useTemplateRef } from 'vue'

/** Ukuran elemen dengan `ref` bernama `name` di template. */
export function useSize(name: string) {
  const element = useTemplateRef<HTMLElement>(name)
  const size = reactive({ width: 0, height: 0 })
  const observer = new ResizeObserver(([entry]) => {
    size.width = entry.contentRect.width
    size.height = entry.contentRect.height
  })
  onMounted(() => element.value && observer.observe(element.value))
  onBeforeUnmount(() => observer.disconnect())
  return size
}
