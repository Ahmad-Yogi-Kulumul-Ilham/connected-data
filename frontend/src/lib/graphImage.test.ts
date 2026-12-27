import { expect, test } from 'vitest'
import { withoutExtension } from './download'
import { wrap } from './graphImage'

test('keterangan turun ke baris baru kalau tidak muat', () => {
  const lines = wrap(['aaaa', 'bb', 'cccccc'], (text) => text.length, 8, 1)
  expect(lines).toEqual([['aaaa', 'bb'], ['cccccc']])
})

test('keterangan yang terlalu lebar tetap mendapat barisnya sendiri', () => {
  expect(wrap(['aaaaaaaaaa', 'b'], (text) => text.length, 5, 1)).toEqual([['aaaaaaaaaa'], ['b']])
  expect(wrap([], () => 1, 5, 1)).toEqual([])
})

test('nama file tanpa akhiran', () => {
  expect(withoutExtension('laporan.jan.xlsx')).toBe('laporan.jan')
  expect(withoutExtension('Data contoh')).toBe('Data contoh')
})
