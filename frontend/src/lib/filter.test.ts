import { describe, expect, it } from 'vitest'
import { buildDataset } from './dataset'
import { applyFilters, countValues, EMPTY, extent, filtersFit, withFilter } from './filter'

const dataset = buildDataset({
  headers: ['Tanggal', 'Kota', 'Qty'],
  rows: [
    ['2025-01-05', 'Medan', 1],
    ['2025-02-05', 'Solo', 5],
    ['2025-03-05', null, 10],
    [null, 'Medan', 20],
  ],
})

describe('filter', () => {
  it('menggabungkan beberapa filter', () => {
    const rows = applyFilters(dataset, {
      Kota: { kind: 'in', values: ['Medan', 'Solo'] },
      Qty: { kind: 'range', min: 2, max: null },
    })
    expect(rows.map((r) => r[2])).toEqual([5, 20])
  })
  it('batas tanggal ikut dihitung dan tanggal kosong tersaring', () => {
    const rows = applyFilters(dataset, { Tanggal: { kind: 'range', min: '2025-01-05', max: '2025-02-05' } })
    expect(rows.map((r) => r[2])).toEqual([1, 5])
  })
  it('bisa memilih nilai kosong', () => {
    expect(applyFilters(dataset, { Kota: { kind: 'in', values: [EMPTY] } }).map((r) => r[2])).toEqual([10])
    expect(countValues(dataset.rows, 1)).toEqual(new Map([['Medan', 2], ['Solo', 1], [EMPTY, 1]]))
  })
  it('mengabaikan kolomnya sendiri saat menghitung pilihan', () => {
    expect(applyFilters(dataset, { Kota: { kind: 'in', values: ['Solo'] } }, 'Kota')).toHaveLength(4)
  })
  it('mendeteksi filter yang tidak cocok dengan data', () => {
    expect(filtersFit(dataset, { Kota: { kind: 'in', values: ['Medan'] } })).toBe(true)
    expect(filtersFit(dataset, { Produk: { kind: 'in', values: ['Kopi'] } })).toBe(false)
    expect(filtersFit(dataset, { Qty: { kind: 'range', min: '2025-01-01', max: null } })).toBe(false)
  })
  it('melepas filter dan mencari rentang', () => {
    expect(withFilter({ Kota: { kind: 'in', values: [] } }, 'Kota', null)).toEqual({})
    expect(extent(dataset.rows, 0)).toEqual(['2025-01-05', '2025-03-05'])
  })
})
