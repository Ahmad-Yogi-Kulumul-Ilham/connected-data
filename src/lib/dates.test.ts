import { describe, expect, it } from 'vitest'
import { detectDateOrder, parseDate } from './dates'

describe('tanggal', () => {
  it('membaca format yang umum dipakai', () => {
    const cases: Record<string, string> = {
      '2025-01-31': '2025-01-31',
      '2025-01-31 13:45:00': '2025-01-31',
      '31/01/2025': '2025-01-31',
      '5-3-25': '2025-03-05',
      '17 Agustus 2025': '2025-08-17',
      'Senin, 6 Okt 2025': '2025-10-06',
      'Dec 24, 2025': '2025-12-24',
      'Mei 2025': '2025-05-01',
      '2025-07': '2025-07-01',
    }
    for (const [input, expected] of Object.entries(cases)) {
      expect(parseDate(input, 'dmy'), input).toBe(expected)
    }
  })
  it('menentukan urutan hari/bulan dari seluruh kolom', () => {
    expect(detectDateOrder(['03/04/2025', '25/04/2025'])).toBe('dmy')
    expect(detectDateOrder(['03/04/2025', '04/25/2025'])).toBe('mdy')
    expect(detectDateOrder(['03/04/2025'])).toBe('dmy')
    expect(parseDate('03/04/2025', 'mdy')).toBe('2025-03-04')
  })
  it('menolak yang bukan tanggal', () => {
    for (const s of ['31/02/2025', 'Marlboro 2000', '1.234.567', 'A-12', '2025', '']) {
      expect(parseDate(s, 'dmy'), s).toBeNull()
    }
  })
})
