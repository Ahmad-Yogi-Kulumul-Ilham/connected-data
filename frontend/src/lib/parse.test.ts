import { describe, expect, it } from 'vitest'
import * as XLSX from 'xlsx'
import { parseCsv, parseFile, parseWorkbook, toTable } from './parse'

const encode = (text: string) => new TextEncoder().encode(text).buffer as ArrayBuffer

describe('toTable', () => {
  it('melewati judul laporan di atas header', () => {
    const table = toTable([['Laporan Penjualan'], [], ['Kota', 'Produk', 'Qty'], ['Medan', 'Kopi', 2], []])
    expect(table).toEqual({ headers: ['Kota', 'Produk', 'Qty'], rows: [['Medan', 'Kopi', 2]] })
  })
  it('memberi nama header kosong dan kembar', () => {
    expect(toTable([['A', 'A', '', 'B'], [1, 2, 3, 4]]).headers).toEqual(['A', 'A (2)', 'Kolom 3', 'B'])
  })
})

describe('csv', () => {
  it('mengenali titik koma dan baris sep=', () => {
    const table = parseCsv(encode('sep=;\nKota;Penjualan\nMedan;1.500,5\n"Kota; Baru";2\n'))
    expect(table.headers).toEqual(['Kota', 'Penjualan'])
    expect(table.rows).toEqual([['Medan', '1.500,5'], ['Kota; Baru', '2']])
  })
  it('membuang BOM', () => {
    expect(parseCsv(encode('\ufeffKota,Qty\nMedan,1')).headers[0]).toBe('Kota')
  })
})

describe('excel', () => {
  const book = XLSX.utils.book_new()
  const sheet = XLSX.utils.aoa_to_sheet([['Tanggal', 'Kota', 'Qty'], [45688, 'Medan', 3], [45689.75, 'Solo', 4]])
  sheet.A2.z = 'dd/mm/yyyy'
  sheet.A3.z = 'dd/mm/yyyy hh:mm'
  XLSX.utils.book_append_sheet(book, sheet, 'Januari')
  XLSX.utils.book_append_sheet(book, XLSX.utils.aoa_to_sheet([]), 'Kosong')

  for (const bookType of ['xlsx', 'biff8'] as const) {
    it(`membaca tanggal dari ${bookType} tanpa geser hari`, async () => {
      const [first] = await parseWorkbook(XLSX.write(book, { type: 'array', bookType }))
      expect(first.table.rows).toEqual([['2025-01-31', 'Medan', 3], ['2025-02-01', 'Solo', 4]])
    })
  }
  it('melewati sheet kosong dan menolak format lain', async () => {
    const file = new File([XLSX.write(book, { type: 'array', bookType: 'xlsx' })], 'data.xlsx')
    expect((await parseFile(file)).map((s) => s.name)).toEqual(['Januari'])
    await expect(parseFile(new File(['x'], 'a.pdf'))).rejects.toThrow('belum didukung')
    await expect(parseFile(new File([''], 'a.csv'))).rejects.toThrow('tidak berisi')
  })
})
