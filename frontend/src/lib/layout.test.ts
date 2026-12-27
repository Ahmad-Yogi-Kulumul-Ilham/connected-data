import { expect, it } from 'vitest'
import type { Graph } from './graph'
import { layout, radius } from './layout'

const node = (id: string, amount: number) => ({ id, column: 'P', value: id, rows: 1, amount, day: null })
const graph: Graph = {
  nodes: [node('a', 100), node('b', 90), node('c', 1), node('d', 0)],
  edges: [{ source: 'a', target: 'b', strength: 0.9 }],
  hidden: 0,
  explain: () => [],
}

it('titik yang mirip berdekatan dan tidak bertumpuk', () => {
  const placed = layout(graph)
  const gap = (a: string, b: string) =>
    Math.hypot(placed.get(a)!.x - placed.get(b)!.x, placed.get(a)!.y - placed.get(b)!.y)
  expect(gap('a', 'b')).toBeLessThan(gap('a', 'd') + gap('b', 'd'))
  for (const [a, b] of [['a', 'b'], ['a', 'c'], ['c', 'd']]) {
    expect(gap(a, b)).toBeGreaterThan(placed.get(a)!.r + placed.get(b)!.r)
  }
})

it('luas titik sebanding dengan nilainya', () => {
  expect(radius(25, 100)).toBe(radius(100, 100) / 2)
  expect(radius(-5, 100)).toBe(radius(0, 0))
})
