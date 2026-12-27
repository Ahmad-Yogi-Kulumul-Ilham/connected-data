import { describe, expect, it } from 'vitest'
import { buildDataset } from './dataset'
import { amountOf, byMonth, groupBy, monthsBetween, total } from './measure'

const dataset = buildDataset({
  headers: ['Tanggal', 'Kota', 'Qty'],
  rows: [
    ['2024-12-05', 'Medan', 10],
    ['2025-02-01', 'Medan', 20],
    ['2025-02-09', 'Solo', null],
  ],
})
const [date, , qty] = dataset.columns

describe('ukuran', () => {
  it('menghitung total, rata-rata, dan jumlah baris', () => {
    const amount = (column: typeof qty | null, agg: 'sum' | 'avg') =>
      amountOf(total(dataset.rows, { column, agg }), { column, agg })
    expect(amount(qty, 'sum')).toBe(30)
    expect(amount(qty, 'avg')).toBe(15)
    expect(amount(null, 'sum')).toBe(3)
  })
  it('mengelompokkan per nilai', () => {
    expect(groupBy(dataset.rows, 1, { column: qty, agg: 'sum' }).get('Medan')).toEqual({ rows: 2, sum: 30, filled: 2 })
  })
  it('mengisi bulan yang kosong', () => {
    expect(byMonth(dataset.rows, date, { column: qty, agg: 'sum' })).toEqual([
      { month: '2024-12', amount: 10 },
      { month: '2025-01', amount: 0 },
      { month: '2025-02', amount: 20 },
    ])
    expect(monthsBetween('2025-02', '2025-01')).toEqual([])
  })
})
