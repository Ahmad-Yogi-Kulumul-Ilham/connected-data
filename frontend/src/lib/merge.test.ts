import { expect, test } from 'vitest'
import { chosenSheets, unevenColumns } from './merge'
import type { Sheet, Upload } from './types'

const sheet = (id: number, ...columns: string[]): Sheet => ({ id, name: 'Data', rowCount: 1, columns })
const upload = (id: number, ...sheets: Sheet[]): Upload => ({ id, fileName: 'x', createdAt: '', sheets })

test('kolom dicocokkan tanpa melihat huruf besar dan spasi', () => {
  expect(unevenColumns([sheet(1, 'Kota', 'Total Harga'), sheet(2, 'total  harga', ' KOTA ')])).toEqual([])
})

test('kolom yang tidak ada di semua file disebutkan', () => {
  expect(unevenColumns([sheet(1, 'Kota', 'Promo'), sheet(2, 'Kota', 'Qty', 'Asal file')])).toEqual(['Promo', 'Qty'])
})

test('file yang lebih dulu diupload ada di atas', () => {
  const uploads = [upload(3, sheet(5)), upload(2, sheet(3), sheet(4)), upload(1, sheet(1))]
  expect(chosenSheets(uploads, new Set([5, 1, 4])).map((s) => s.id)).toEqual([1, 4, 5])
})
