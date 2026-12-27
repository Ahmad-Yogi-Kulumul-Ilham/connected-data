import { expect, it } from 'vitest'
import { buildDataset } from './dataset'
import { toCsv } from './exportCsv'

it('mengamankan rumus tapi membiarkan angka negatif', () => {
  const { columns, rows } = buildDataset({ headers: ['Nama', 'Nilai'], rows: [['=1+1', -5], ['a,b', null]] })
  expect(toCsv(columns, rows)).toBe('Nama,Nilai\r\n"\'=1+1",-5\r\n"a,b",')
})
