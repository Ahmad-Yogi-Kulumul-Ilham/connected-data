import { expect, it } from 'vitest'
import { buildDataset, columnsOf, dimensions } from './dataset'
import { similarityGraph } from './graph'
import { sampleTable } from './sample'

it('data contoh menghasilkan graf yang terhubung', () => {
  const dataset = buildDataset(sampleTable())
  expect(columnsOf(dataset, 'date').map((c) => c.name)).toEqual(['Tanggal'])
  expect(columnsOf(dataset, 'number').map((c) => c.name)).toEqual(['Jumlah', 'Penjualan'])
  const [product, ...basis] = dimensions(dataset)
  expect(product.name).toBe('Produk')
  const graph = similarityGraph(dataset.rows, {
    dimension: product, basis, measure: { column: null, agg: 'sum' }, date: dataset.columns[0], limit: 40,
  })
  expect(graph.nodes).toHaveLength(18)
  expect(graph.edges.length).toBeGreaterThan(18)
})
