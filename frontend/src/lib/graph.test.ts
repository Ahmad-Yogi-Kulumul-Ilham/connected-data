import { describe, expect, it } from 'vitest'
import { buildDataset } from './dataset'
import { neighbours, nodeId, relationGraph, similarityGraph } from './graph'

// Kopi & Teh laku di Medan, Sabun & Sampo laku di Solo.
const rows = [
  ['Kopi', 'Medan', '2025-01-01', 90], ['Kopi', 'Solo', '2025-01-01', 10],
  ['Teh', 'Medan', '2025-01-01', 80], ['Teh', 'Solo', '2025-01-01', 20],
  ['Sabun', 'Medan', '2025-03-01', 10], ['Sabun', 'Solo', '2025-03-01', 90],
  ['Sampo', 'Medan', '2025-03-01', 5], ['Sampo', 'Solo', '2025-03-01', 95],
]
const dataset = buildDataset({ headers: ['Produk', 'Kota', 'Tanggal', 'Qty'], rows })
const [product, city, date, qty] = dataset.columns
const measure = { column: qty, agg: 'sum' } as const
const id = (value: string) => nodeId('Produk', value)

describe('graf kemiripan', () => {
  const graph = similarityGraph(dataset.rows, { dimension: product, basis: [city], measure, date, limit: 10 })

  it('menghubungkan produk dengan pola sama saja', () => {
    const pairs = graph.edges.map((e) => [e.source, e.target].map((s) => s.split('\u0000')[1]).sort().join('-'))
    expect(pairs.sort()).toEqual(['Kopi-Teh', 'Sabun-Sampo'])
  })
  it('menjelaskan alasannya', () => {
    expect(graph.explain(id('Kopi'), id('Teh'))).toEqual([
      { column: 'Kota', value: 'Medan', shareA: 0.9, shareB: 0.8 },
    ])
  })
  it('memakai bobot ukuran, bukan jumlah baris', () => {
    const byRows = similarityGraph(dataset.rows, {
      dimension: product, basis: [city], measure: { column: null, agg: 'sum' }, date, limit: 10,
    })
    expect(byRows.edges).toEqual([])
  })
  it('membatasi jumlah titik tapi melaporkan sisanya', () => {
    const small = similarityGraph(dataset.rows, { dimension: product, basis: [city], measure, date, limit: 3 })
    expect(small.nodes).toHaveLength(3)
    expect(small.hidden).toBe(1)
  })
  it('tetap berguna kalau hanya ada dua titik', () => {
    const two = similarityGraph(dataset.rows.slice(0, 4), { dimension: product, basis: [city], measure, date, limit: 10 })
    expect(two.edges).toHaveLength(1)
  })
  it('aman tanpa kolom pembanding', () => {
    expect(similarityGraph(dataset.rows, { dimension: product, basis: [], measure, date, limit: 10 }).edges).toEqual([])
  })
})

describe('graf hubungan', () => {
  const graph = relationGraph(dataset.rows, { dimensions: [product, city], measure, date: null, limit: 10, perNode: 1 })

  it('hanya menghubungkan kolom yang berbeda', () => {
    expect(graph.nodes).toHaveLength(6)
    for (const edge of graph.edges) {
      expect(edge.source.split('\u0000')[0]).not.toBe(edge.target.split('\u0000')[0])
      expect(edge.strength).toBeLessThanOrEqual(1)
    }
  })
  it('mengurutkan tetangga dari yang terkuat', () => {
    expect(neighbours(graph, id('Kopi'))[0].id).toBe(nodeId('Kota', 'Medan'))
  })
})
