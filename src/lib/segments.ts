import type { Filter, Filters } from './filter'
import { groupBy, type Measure } from './measure'
import type { Cell, Column, Dataset } from './types'
import { formatDate, formatNumber } from './format'

export interface Segment {
  id: string
  name: string
  filters: Filters
}

/**
 * Segmen diingat per susunan kolom. Upload file bulan depan dengan kolom yang
 * sama akan memunculkan segmen yang sama. Yang disimpan hanya definisi filternya.
 */
const storageKey = (dataset: Dataset) =>
  `connected-data:segments:${JSON.stringify(dataset.columns.map((c) => c.name).sort())}`

export function loadSegments(dataset: Dataset, storage: Storage = localStorage): Segment[] {
  try {
    const saved: unknown = JSON.parse(storage.getItem(storageKey(dataset)) ?? '[]')
    return Array.isArray(saved) ? (saved as Segment[]) : []
  } catch {
    return []
  }
}

export function saveSegments(dataset: Dataset, segments: Segment[], storage: Storage = localStorage): void {
  try {
    storage.setItem(storageKey(dataset), JSON.stringify(segments))
  } catch {
    // Penyimpanan browser bisa penuh atau diblokir; segmen tetap jalan selama tab terbuka.
  }
}

export const makeSegment = (name: string, filters: Filters): Segment => ({
  id: crypto.randomUUID(),
  name,
  filters,
})

/** Satu segmen untuk setiap nilai terbesar di sebuah kolom. */
export function segmentsFromColumn(rows: Cell[][], column: Column, measure: Measure, base: Filters, limit = 8): Segment[] {
  return [...groupBy(rows, column.index, measure)]
    .sort(([, a], [, b]) => (measure.column ? b.sum - a.sum : b.rows - a.rows))
    .slice(0, limit)
    .map(([value]) => makeSegment(value, { ...base, [column.name]: { kind: 'in', values: [value] } }))
}

const sameFilter = (a: Filter, b: Filter | undefined) => {
  if (!b || a.kind !== b.kind) return false
  if (a.kind === 'in' && b.kind === 'in') {
    const values = new Set(b.values)
    return a.values.length === b.values.length && a.values.every((v) => values.has(v))
  }
  return a.kind === 'range' && b.kind === 'range' && a.min === b.min && a.max === b.max
}

export const sameFilters = (a: Filters, b: Filters) =>
  Object.keys(a).length === Object.keys(b).length && Object.entries(a).every(([name, f]) => sameFilter(f, b[name]))

export function describeFilter(filter: Filter): string {
  if (filter.kind === 'in') {
    const names = filter.values.map((v) => v || '(kosong)')
    return names.length > 2 ? `${names.slice(0, 2).join(', ')} +${names.length - 2}` : names.join(', ')
  }
  const show = (v: string | number) => (typeof v === 'string' ? formatDate(v) : formatNumber(v))
  if (filter.min !== null && filter.max !== null) return `${show(filter.min)} – ${show(filter.max)}`
  if (filter.min !== null) return `≥ ${show(filter.min)}`
  return filter.max !== null ? `≤ ${show(filter.max)}` : 'semua'
}

export const describeFilters = (filters: Filters) =>
  Object.entries(filters)
    .map(([name, filter]) => `${name}: ${describeFilter(filter)}`)
    .join(' · ')
