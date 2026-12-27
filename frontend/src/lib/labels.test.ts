import { expect, test } from 'vitest'
import { visibleLabels } from './labels'

const at = (name: string, x: number, y = 0) => ({ name, x, y, r: 5 })

test('nama yang bertabrakan disembunyikan, yang terbesar menang', () => {
  expect([...visibleLabels([at('Jakarta', 0), at('Bekasi', 20), at('Medan', 200)])]).toEqual(['Jakarta', 'Medan'])
})

test('titik yang ditunjuk selalu bernama', () => {
  expect([...visibleLabels([at('Jakarta', 0), at('Bekasi', 20)], new Set(['Bekasi']))]).toEqual(['Bekasi'])
})
