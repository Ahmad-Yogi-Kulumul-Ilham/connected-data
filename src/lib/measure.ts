import type { Cell, Column } from './types'

/** Ukuran yang dianalisis; `column` null berarti jumlah baris. */
export interface Measure {
  column: Column | null
  agg: 'sum' | 'avg'
}

export interface Tally {
  rows: number
  sum: number
  /** Jumlah baris yang nilainya terisi, dipakai untuk rata-rata. */
  filled: number
}

export const emptyTally = (): Tally => ({ rows: 0, sum: 0, filled: 0 })

export function addTo(tally: Tally, row: Cell[], measure: Measure): void {
  tally.rows++
  const value = measure.column ? row[measure.column.index] : null
  if (typeof value === 'number') {
    tally.sum += value
    tally.filled++
  }
}

export function amountOf(tally: Tally, measure: Measure): number {
  if (!measure.column) return tally.rows
  if (measure.agg === 'sum') return tally.sum
  return tally.filled ? tally.sum / tally.filled : 0
}

export function total(rows: Cell[][], measure: Measure): Tally {
  const tally = emptyTally()
  for (const row of rows) addTo(tally, row, measure)
  return tally
}

export function groupBy(rows: Cell[][], index: number, measure: Measure): Map<string, Tally> {
  const groups = new Map<string, Tally>()
  for (const row of rows) {
    if (row[index] === null) continue
    const key = String(row[index])
    let tally = groups.get(key)
    if (!tally) groups.set(key, (tally = emptyTally()))
    addTo(tally, row, measure)
  }
  return groups
}

export interface MonthPoint {
  month: string
  amount: number
}

/** Bulan tanpa transaksi tetap muncul sebagai 0 supaya garis tren tidak menyesatkan. */
export function byMonth(rows: Cell[][], date: Column, measure: Measure, range?: [string, string]): MonthPoint[] {
  const groups = new Map<string, Tally>()
  for (const row of rows) {
    const cell = row[date.index]
    if (typeof cell !== 'string') continue
    const month = cell.slice(0, 7)
    let tally = groups.get(month)
    if (!tally) groups.set(month, (tally = emptyTally()))
    addTo(tally, row, measure)
  }
  const months = [...groups.keys()].sort()
  const [first, last] = range ?? [months[0], months[months.length - 1]]
  return first && last
    ? monthsBetween(first, last).map((month) => ({
        month,
        amount: amountOf(groups.get(month) ?? emptyTally(), measure),
      }))
    : []
}

export function monthsBetween(first: string, last: string): string[] {
  const months: string[] = []
  let [year, month] = first.split('-').map(Number)
  // Batas 1200 bulan menjaga dari salah ketik tahun, misalnya 0205.
  while (months.length < 1200) {
    const key = `${String(year).padStart(4, '0')}-${String(month).padStart(2, '0')}`
    if (key > last) break
    months.push(key)
    if (++month > 12) {
      month = 1
      year++
    }
  }
  return months
}
