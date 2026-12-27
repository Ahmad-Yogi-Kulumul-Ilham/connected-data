import { describe, expect, it } from 'vitest'
import { detectDecimalMark, parseNumber } from './numbers'

const parseAll = (values: string[]) => {
  const mark = detectDecimalMark(values)
  return values.map((v) => parseNumber(v, mark))
}

describe('angka', () => {
  it('membaca format Indonesia', () => {
    expect(parseAll(['1.234.567', '1.234,5', '900'])).toEqual([1234567, 1234.5, 900])
  })
  it('membaca format Inggris', () => {
    expect(parseAll(['1,234,567', '1,234.5', '900'])).toEqual([1234567, 1234.5, 900])
  })
  it('menganggap tiga digit sebagai ribuan kalau seluruh kolom ambigu', () => {
    expect(parseAll(['12.500', '7.000'])).toEqual([12500, 7000])
  })
  it('memakai konteks kolom untuk nilai yang ambigu', () => {
    expect(parseAll(['1.234', '2.5'])).toEqual([1.234, 2.5])
    expect(parseAll(['0.125', '1.250'])).toEqual([0.125, 1.25])
  })
  it('menangani mata uang, persen, dan negatif', () => {
    expect(parseAll(['Rp 1.500.000', '-Rp2.000', '(500)', '12%'])).toEqual([1500000, -2000, -500, 0.12])
    expect(parseAll(['Rp 15.000,-'])).toEqual([15000])
  })
  it('menolak teks', () => {
    expect(parseAll(['A12', '1.2.3', '12 pcs', ''])).toEqual([null, null, null, null])
  })
})
