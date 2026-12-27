import { describe, expect, it } from 'vitest'
import { buildDataset } from './dataset'
import { describeFilters, loadSegments, makeSegment, sameFilters, saveSegments, segmentsFromColumn } from './segments'

const make = (headers: string[]) =>
  buildDataset({ headers, rows: [['Medan', 5], ['Solo', 9], ['Medan', 1]].map((r) => r.slice(0, headers.length)) })

function memoryStorage(): Storage {
  const data = new Map<string, string>()
  return { getItem: (k: string) => data.get(k) ?? null, setItem: (k: string, v: string) => void data.set(k, v) } as Storage
}

describe('segmen', () => {
  it('tersimpan untuk file dengan kolom yang sama', () => {
    const storage = memoryStorage()
    const segment = makeSegment('Sumatra', { Kota: { kind: 'in', values: ['Medan'] } })
    saveSegments(make(['Kota', 'Qty']), [segment], storage)
    expect(loadSegments(make(['Kota', 'Qty']), storage)).toEqual([segment])
    expect(loadSegments(make(['Kota']), storage)).toEqual([])
  })
  it('dibuat otomatis dari kolom, terbesar dulu', () => {
    const dataset = make(['Kota', 'Qty'])
    const segments = segmentsFromColumn(dataset.rows, dataset.columns[0], { column: dataset.columns[1], agg: 'sum' }, {})
    expect(segments.map((s) => s.name)).toEqual(['Solo', 'Medan'])
  })
  it('mengenali filter yang sama walau urutannya beda', () => {
    expect(sameFilters({ Kota: { kind: 'in', values: ['A', 'B'] } }, { Kota: { kind: 'in', values: ['B', 'A'] } })).toBe(true)
    expect(sameFilters({}, { Kota: { kind: 'in', values: ['A'] } })).toBe(false)
  })
  it('meringkas filter', () => {
    expect(
      describeFilters({ Kota: { kind: 'in', values: ['A', 'B', 'C'] }, Qty: { kind: 'range', min: 5, max: null } }),
    ).toBe('Kota: A, B +1 · Qty: ≥ 5')
  })
})
