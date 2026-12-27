import { describe, expect, it } from 'vitest'
import { describeFilters, filtersFit, sameFilters, withFilter } from './filters'
import type { Column, ColumnType, Dataset } from './types'

const column = (name: string, type: ColumnType): Column => ({ name, type, index: 0, distinct: 1, invalid: 0, bounds: null })
const dataset = { columns: [column('Kota', 'category'), column('Qty', 'number')] } as Dataset

describe('filter', () => {
  it('mengenali filter yang sama walau urutannya beda', () => {
    expect(sameFilters({ Kota: { kind: 'in', values: ['A', 'B'] } }, { Kota: { kind: 'in', values: ['B', 'A'] } })).toBe(true)
    expect(sameFilters({}, { Kota: { kind: 'in', values: ['A'] } })).toBe(false)
  })
  it('mendeteksi filter yang tidak cocok dengan kolom', () => {
    expect(filtersFit(dataset, { Kota: { kind: 'in', values: ['A'] } })).toBe(true)
    expect(filtersFit(dataset, { Produk: { kind: 'in', values: ['A'] } })).toBe(false)
    expect(filtersFit(dataset, { Qty: { kind: 'range', min: '2025-01-01', max: null } })).toBe(false)
  })
  it('meringkas filter', () => {
    expect(
      describeFilters({ Kota: { kind: 'in', values: ['A', 'B', 'C'] }, Qty: { kind: 'range', min: 5, max: null } }),
    ).toBe('Kota: A, B +1 · Qty: ≥ 5')
  })
  it('melepas filter', () => {
    expect(withFilter({ Kota: { kind: 'in', values: ['A'] } }, 'Kota', null)).toEqual({})
  })
})
