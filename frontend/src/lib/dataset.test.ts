import { describe, expect, it } from 'vitest'
import { buildDataset, dimensions } from './dataset'

const raw = {
  headers: ['Tanggal', 'Kota', 'Produk', 'No Invoice', 'Penjualan', 'Tahun'],
  rows: [
    ['01/02/2025', ' Bandung ', 'Kopi', '001', '1.500.000', 2025],
    ['15/02/2025', 'Bandung', 'Teh', '002', '750.000', 2025],
    ['20/02/2025', 'Medan', 'Kopi', '003', '-', 2025],
  ],
}

describe('buildDataset', () => {
  it('menebak tipe setiap kolom', () => {
    const types = Object.fromEntries(buildDataset(raw).columns.map((c) => [c.name, c.type]))
    expect(types).toEqual({
      Tanggal: 'date',
      Kota: 'category',
      Produk: 'category',
      'No Invoice': 'text',
      Penjualan: 'number',
      Tahun: 'category',
    })
  })
  it('merapikan nilai', () => {
    const { rows, columns } = buildDataset(raw)
    expect(rows[0]).toEqual(['2025-02-01', 'Bandung', 'Kopi', '001', 1500000, '2025'])
    expect(rows[2][4]).toBeNull()
    expect(columns[1].distinct).toBe(2)
    expect(columns[4].invalid).toBe(0)
  })
  it('menghitung sel yang tidak terbaca', () => {
    const rows = Array.from({ length: 20 }, (_, i) => [i ? String(i) : 'rusak'])
    const [column] = buildDataset({ headers: ['Qty'], rows }).columns
    expect(column).toMatchObject({ type: 'number', invalid: 1 })
  })
  it('mengikuti tipe pilihan pengguna', () => {
    const { rows, columns } = buildDataset(raw, { Penjualan: 'category' })
    expect(columns[4].type).toBe('category')
    expect(rows[0][4]).toBe('1.500.000')
  })
  it('mendahulukan produk lalu lokasi', () => {
    expect(dimensions(buildDataset(raw)).map((c) => c.name)).toEqual(['Produk', 'Kota', 'Tahun'])
  })
})
