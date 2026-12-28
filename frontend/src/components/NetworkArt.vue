<script setup lang="ts">
import '../styles/art.css'

/** Hiasan: graf kecil seperti yang dihasilkan aplikasi ini. Isi titik: x, y, jari-jari, warna. */
const NODES = [
  [96, 128, 30, 1],
  [196, 62, 18, 2],
  [214, 176, 40, 3],
  [330, 104, 24, 1],
  [316, 238, 20, 2],
  [122, 256, 22, 2],
  [420, 190, 34, 3],
  [452, 74, 14, 1],
  [40, 214, 12, 1],
  [236, 300, 14, 1],
  [402, 296, 16, 4],
] as const
/** Titik asal, titik tujuan, tebal garis. */
const EDGES = [
  [0, 1, 3], [0, 2, 5], [1, 2, 2], [1, 3, 2], [2, 3, 3], [2, 4, 5], [2, 5, 4], [3, 6, 3], [3, 7, 2], [4, 6, 4],
  [5, 8, 2], [5, 9, 2], [4, 9, 2], [6, 10, 3], [6, 7, 1.5], [0, 8, 1.5],
] as const
</script>

<template>
  <svg class="art" viewBox="0 0 480 330" aria-hidden="true">
    <line
      v-for="[a, b, width] in EDGES"
      :key="`${a}-${b}`"
      class="art-edge"
      :x1="NODES[a][0]"
      :y1="NODES[a][1]"
      :x2="NODES[b][0]"
      :y2="NODES[b][1]"
      :stroke-width="width"
    />
    <circle v-for="([x, y, r, tone], i) in NODES" :key="i" :class="`art-node tone-${tone}`" :cx="x" :cy="y" :r="r" />
  </svg>
</template>
