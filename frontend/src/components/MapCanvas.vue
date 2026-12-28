<script lang="ts">
import { geoMercator, geoPath } from 'd3-geo'
import { feature, mesh } from 'topojson-client'
import type { GeometryCollection, Topology } from 'topojson-specification'
import atlasUrl from 'world-atlas/countries-50m.json?url'

const projection = geoMercator().scale(100).translate([0, 0])
const ANTARCTICA = '010'

async function loadWorld() {
  const response = await fetch(atlasUrl)
  if (!response.ok) throw new Error('Garis peta gagal dimuat.')
  const atlas = (await response.json()) as Topology<{ countries: GeometryCollection }>
  const { countries } = atlas.objects
  // Proyeksi ini menggambar kutub sangat besar.
  const shown = { ...countries, geometries: countries.geometries.filter((g) => g.id !== ANTARCTICA) }
  const path = geoPath(projection)
  return { land: path(feature(atlas, shown)) ?? '', borders: path(mesh(atlas, shown, (a, b) => a !== b)) ?? '' }
}

/** Dimuat sekali untuk semua peta. Kalau gagal, percobaan berikutnya mengulang. */
let world: ReturnType<typeof loadWorld> | null = null
const getWorld = () => (world ??= loadWorld().catch((cause) => ((world = null), Promise.reject(cause))))
</script>

<script setup lang="ts">
import { select } from 'd3-selection'
import { zoom, zoomIdentity } from 'd3-zoom'
import { computed, onBeforeUnmount, onMounted, shallowRef, useTemplateRef, watch } from 'vue'
import { formatNumber } from '../lib/format'
import { shorten, visibleLabels } from '../lib/labels'
import type { LocatedPlace } from '../lib/types'
import { useSize } from '../lib/useSize'
import '../styles/graph.css'
import '../styles/map.css'
import AppIcon from './AppIcon.vue'

const MAX_ZOOM = 4000
/** Batas perbesaran otomatis, supaya pulau di sekitarnya tetap dikenali kalau tempatnya cuma satu. */
const FIT_ONE = 45
const FIT_MANY = 1500

const props = defineProps<{ places: LocatedPlace[]; measureLabel: string }>()
const selected = defineModel<string | null>('selected', { required: true })
const hovered = defineModel<string | null>('hovered', { required: true })

const size = useSize('box')
const svg = useTemplateRef<SVGSVGElement>('svg')
const transform = shallowRef(zoomIdentity)
const outline = shallowRef<Awaited<ReturnType<typeof loadWorld>> | null>(null)
const failed = shallowRef(false)

const behavior = zoom<SVGSVGElement, unknown>()
  .scaleExtent([1, MAX_ZOOM])
  .on('zoom', (event) => (transform.value = event.transform))

const points = computed(() => {
  const max = Math.max(0, ...props.places.map((p) => p.amount))
  const largest = size.width < 600 ? 22 : 34
  return props.places.map((place) => {
    const [x, y] = projection([place.at[1], place.at[0]]) ?? [0, 0]
    // Luas lingkaran yang mengikuti nilainya, bukan jari-jarinya.
    return { ...place, px: x, py: y, r: Math.max(4, max > 0 ? largest * Math.sqrt(Math.max(0, place.amount) / max) : 4) }
  })
})

function fit() {
  if (!svg.value || !size.width || !points.value.length) return
  const xs = points.value.map((p) => p.px)
  const ys = points.value.map((p) => p.py)
  const [left, right, top, bottom] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)]
  const room = size.width < 600 ? 40 : 90
  const limit = points.value.length > 1 ? FIT_MANY : FIT_ONE
  const k = Math.min(limit, (size.width - room * 2) / (right - left), (size.height - room * 2) / (bottom - top))
  const next = zoomIdentity
    .translate(size.width / 2, size.height / 2)
    .scale(Math.max(1, k))
    .translate(-(left + right) / 2, -(top + bottom) / 2)
  behavior.transform(select(svg.value), next)
}

function scaleBy(factor: number) {
  if (svg.value) behavior.scaleBy(select(svg.value), factor)
}

onMounted(async () => {
  if (svg.value) select(svg.value).call(behavior).on('dblclick.zoom', null)
  fit()
  try {
    outline.value = await getWorld()
  } catch {
    failed.value = true
  }
})
onBeforeUnmount(() => svg.value && select(svg.value).on('.zoom', null))

// Paskan ulang hanya kalau tempatnya berganti, bukan saat nilainya berubah.
watch(() => props.places.map((p) => p.name).sort().join('\u0001'), fit, { flush: 'post' })
watch(() => [size.width, size.height], fit)

const spots = computed(() =>
  points.value.map((p) => ({ ...p, x: transform.value.applyX(p.px), y: transform.value.applyY(p.py) })),
)
const labels = computed(() =>
  visibleLabels(spots.value, new Set([selected.value, hovered.value].filter((name) => name !== null))),
)
</script>

<template>
  <div ref="box" class="canvas map">
    <svg ref="svg" :aria-label="`Peta berisi ${places.length} lokasi`">
      <rect class="canvas-hit" width="100%" height="100%" @click="selected = null" />
      <g v-if="outline" class="map-world" :transform="transform.toString()">
        <path class="map-land" :d="outline.land" />
        <path class="map-border" :d="outline.borders" />
      </g>
      <circle
        v-for="p in spots"
        :key="p.name"
        class="map-place"
        :class="{ selected: p.name === selected, on: p.name === hovered }"
        :cx="p.x"
        :cy="p.y"
        :r="p.r"
        role="button"
        tabindex="0"
        :aria-pressed="p.name === selected"
        :aria-label="`${p.name}, ${measureLabel} ${formatNumber(p.amount)}`"
        @pointerenter="hovered = p.name"
        @pointerleave="hovered = null"
        @focus="hovered = p.name"
        @blur="hovered = null"
        @click="selected = p.name"
        @keydown.enter.prevent="selected = p.name"
        @keydown.space.prevent="selected = p.name"
      />
      <template v-for="p in spots" :key="p.name">
        <text v-if="labels.has(p.name)" class="node-label map-label" :x="p.x" :y="p.y + p.r + 13">
          {{ shorten(p.name) }}
        </text>
      </template>
    </svg>
    <div class="canvas-tools">
      <button class="button icon-only" aria-label="Perbesar" title="Perbesar" @click="scaleBy(1.6)">
        <AppIcon name="plus" />
      </button>
      <button class="button icon-only" aria-label="Perkecil" title="Perkecil" @click="scaleBy(1 / 1.6)">
        <AppIcon name="minus" />
      </button>
      <button class="button" @click="fit"><AppIcon name="fit" />Paskan</button>
    </div>
    <p v-if="failed" class="canvas-note">Garis peta gagal dimuat, tapi letak titiknya tetap benar.</p>
  </div>
</template>
