import { expect, test } from 'vitest'
import { growth, periodPair } from './periods'

test('bulan penuh dibandingkan dengan bulan penuh', () => {
  expect(periodPair('month', '2025-02-28')).toEqual({
    current: { from: '2025-02-01', to: '2025-02-28' },
    previous: { from: '2025-01-01', to: '2025-01-31' },
  })
})

test('bulan yang belum penuh dipotong di tanggal yang sama', () => {
  expect(periodPair('month', '2025-12-15').previous).toEqual({ from: '2025-11-01', to: '2025-11-15' })
  expect(periodPair('month', '2025-03-30').previous).toEqual({ from: '2025-02-01', to: '2025-02-28' })
})

test('melewati pergantian tahun', () => {
  expect(periodPair('month', '2025-01-10').previous).toEqual({ from: '2024-12-01', to: '2024-12-10' })
  expect(periodPair('month-last-year', '2025-02-28').previous).toEqual({ from: '2024-02-01', to: '2024-02-29' })
})

test('triwulan dan tahun', () => {
  expect(periodPair('quarter', '2025-11-15')).toEqual({
    current: { from: '2025-10-01', to: '2025-11-15' },
    previous: { from: '2025-07-01', to: '2025-08-15' },
  })
  expect(periodPair('year', '2025-12-31').previous).toEqual({ from: '2024-01-01', to: '2024-12-31' })
})

test('pertumbuhan', () => {
  expect(growth(15, 10)).toBe(0.5)
  expect(growth(-5, -10)).toBe(0.5)
  expect(growth(5, 0)).toBeNull()
})
