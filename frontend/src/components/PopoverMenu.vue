<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, useTemplateRef, watch } from 'vue'
import '../styles/popover.css'

defineProps<{ active?: boolean }>()

const open = ref(false)
const shift = ref(0)
const root = useTemplateRef('root')
const panel = useTemplateRef('panel')
const trigger = useTemplateRef('trigger')

const close = () => (open.value = false)

function onPointer(event: PointerEvent) {
  if (!root.value?.contains(event.target as Node)) close()
}

function onKey(event: KeyboardEvent) {
  if (event.key !== 'Escape') return
  close()
  trigger.value?.focus()
}

function unlisten() {
  document.removeEventListener('pointerdown', onPointer)
  document.removeEventListener('keydown', onKey)
}

watch(open, async (value) => {
  if (!value) return unlisten()
  document.addEventListener('pointerdown', onPointer)
  document.addEventListener('keydown', onKey)
  shift.value = 0
  await nextTick()
  // Geser ke kiri kalau panel keluar dari tepi kanan layar.
  const right = panel.value?.getBoundingClientRect().right ?? 0
  shift.value = Math.min(0, document.documentElement.clientWidth - 12 - right)
  panel.value?.querySelector<HTMLElement>('[data-autofocus]')?.focus()
})
onBeforeUnmount(unlisten)
</script>

<template>
  <div ref="root" class="popover">
    <button ref="trigger" class="button" :class="{ active }" :aria-expanded="open" @click="open = !open">
      <span class="truncate"><slot name="label" /></span>
      <span aria-hidden="true" class="caret" />
    </button>
    <div v-if="open" ref="panel" class="popover-panel" :style="{ left: `${shift}px` }">
      <slot :close="close" />
    </div>
  </div>
</template>
