import { formatDate, formatNumber } from './format'
import type { Column, Dataset, Filter, Filters } from './types'

/** Harus sejalan dengan `fits` di backend/src/filter.rs. */
export function fits(filter: Filter, column: Column | undefined): boolean {
  if (!column) return false
  if (filter.kind === 'in') return column.type === 'category' || column.type === 'text'
  if (column.type !== 'date' && column.type !== 'number') return false
  const expected = column.type === 'date' ? 'string' : 'number'
  return [filter.min, filter.max].every((bound) => bound === null || typeof bound === expected)
}

export const filtersFit = (dataset: Dataset, filters: Filters) =>
  Object.entries(filters).every(([name, filter]) => fits(filter, dataset.columns.find((c) => c.name === name)))

/** Pasang filter, atau lepas kalau null. */
export function withFilter(filters: Filters, name: string, filter: Filter | null): Filters {
  const next = { ...filters }
  if (filter) next[name] = filter
  else delete next[name]
  return next
}

function sameFilter(a: Filter, b: Filter | undefined): boolean {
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
