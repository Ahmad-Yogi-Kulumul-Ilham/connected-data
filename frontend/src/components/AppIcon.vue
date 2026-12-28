<script lang="ts">
/** Garis ikon pada kotak 20×20. */
const PATHS = {
  graph:
    'M7 12.7 8.4 8.6M10.8 8 13.6 11M8 14.2l5.3-1.2M9 6.5m-2.2 0a2.2 2.2 0 1 0 4.4 0a2.2 2.2 0 1 0-4.4 0M15 12.5m-1.8 0a1.8 1.8 0 1 0 3.6 0a1.8 1.8 0 1 0-3.6 0M6 14.5m-2 0a2 2 0 1 0 4 0a2 2 0 1 0-4 0',
  map: 'M10 17.5s5.5-4.6 5.5-9a5.5 5.5 0 0 0-11 0c0 4.4 5.5 9 5.5 9ZM10 8.5m-1.9 0a1.9 1.9 0 1 0 3.8 0a1.9 1.9 0 1 0-3.8 0',
  segments: 'M3.5 5h13M3.5 10h9M3.5 15h5.5',
  period: 'M4 5.5h12v11H4zM4 9h12M7 3.5v3M13 3.5v3',
  table: 'M3.5 4.5h13v11h-13zM3.5 8.2h13M3.5 11.9h13M8 8.2v7.3',
  back: 'M16 10H4.5M9 5l-5 5 5 5',
  columns:
    'M4 6h6.2M13.8 6H16M4 14h2.2M9.8 14H16M12 6m-1.8 0a1.8 1.8 0 1 0 3.6 0a1.8 1.8 0 1 0-3.6 0M8 14m-1.8 0a1.8 1.8 0 1 0 3.6 0a1.8 1.8 0 1 0-3.6 0',
  upload: 'M10 13V4M6.2 7.5 10 3.7l3.8 3.8M4 13v3h12v-3',
  download: 'M10 4v9M6.2 9.3 10 13.1l3.8-3.8M4 13.5v3h12v-3',
  file: 'M5.5 3h6L15 6.5V17H5.5zM11.5 3v3.5H15M8 10.5h4.5M8 13.5h4.5',
  trash: 'M4 6h12M8 6V4h4v2M5.5 6l.7 10.5h7.6L14.5 6M8.5 9v4.5M11.5 9v4.5',
  edit: 'm4 16 .7-3.2 8.7-8.7 2.5 2.5-8.7 8.7L4 16ZM11.6 5.9l2.5 2.5',
  close: 'm5.5 5.5 9 9M14.5 5.5l-9 9',
  plus: 'M10 4.5v11M4.5 10h11',
  minus: 'M4.5 10h11',
  fit: 'M4 7.5V4h3.5M12.5 4H16v3.5M16 12.5V16h-3.5M7.5 16H4v-3.5',
  merge: 'M4 4.5c0 4 6 3 6 7.5v4M16 4.5c0 4-6 3-6 7.5M7.2 13.4 10 16.2l2.8-2.8',
} as const

export type IconName = keyof typeof PATHS
</script>

<script setup lang="ts">
defineProps<{ name: IconName }>()
</script>

<template>
  <svg class="icon" viewBox="0 0 20 20" aria-hidden="true"><path :d="PATHS[name]" /></svg>
</template>
