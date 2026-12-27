import type { Cell, Column, Dataset } from './types'

export type Filter =
  | { kind: 'in'; values: string[] }
  | { kind: 'range'; min: string | number | null; max: string | number | null }

/** Filter disimpan per nama kolom supaya tetap berlaku saat file yang sama diperbarui. */
export type Filters = Record<string, Filter>

/** Penanda sel kosong di filter kategori. */
export const EMPTY = ''

/** Filter cocok hanya kalau kolomnya masih ada dan jenis nilainya sesuai. */
export function fits(filter: Filter, column: Column | undefined): boolean {
  if (!column) return false
  if (filter.kind === 'in') return column.type === 'category' || column.type === 'text'
  if (column.type !== 'date' && column.type !== 'number') return false
  const expected = column.type === 'date' ? 'string' : 'number'
  return [filter.min, filter.max].every((bound) => bound === null || typeof bound === expected)
}

export const filtersFit = (dataset: Dataset, filters: Filters) =>
  Object.entries(filters).every(([name, filter]) =>
    fits(filter, dataset.columns.find((c) => c.name === name)),
  )

function predicate(filter: Filter): (cell: Cell) => boolean {
  if (filter.kind === 'in') {
    const allowed = new Set(filter.values)
    return (cell) => allowed.has(cell === null ? EMPTY : String(cell))
  }
  const { min, max } = filter
  return (cell) => cell !== null && (min === null || cell >= min) && (max === null || cell <= max)
}

export function applyFilters(dataset: Dataset, filters: Filters, except?: string): Cell[][] {
  const tests: [number, (cell: Cell) => boolean][] = []
  for (const [name, filter] of Object.entries(filters)) {
    if (name === except) continue
    const column = dataset.columns.find((c) => c.name === name)
    if (column && fits(filter, column)) tests.push([column.index, predicate(filter)])
  }
  return tests.length ? dataset.rows.filter((row) => tests.every(([i, test]) => test(row[i]))) : dataset.rows
}

/** Pasang filter, atau lepas kalau null. */
export function withFilter(filters: Filters, name: string, filter: Filter | null): Filters {
  const next = { ...filters }
  if (filter) next[name] = filter
  else delete next[name]
  return next
}

export function countValues(rows: Cell[][], index: number): Map<string, number> {
  const counts = new Map<string, number>()
  for (const row of rows) {
    const key = row[index] === null ? EMPTY : String(row[index])
    counts.set(key, (counts.get(key) ?? 0) + 1)
  }
  return counts
}

export function extent(rows: Cell[][], index: number): [string | number, string | number] | null {
  let min: Cell = null
  let max: Cell = null
  for (const row of rows) {
    const cell = row[index]
    if (cell === null) continue
    if (min === null || cell < min) min = cell
    if (max === null || cell > max) max = cell
  }
  return min === null || max === null ? null : [min, max]
}
