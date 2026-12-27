import { forceCollide, forceLink, forceManyBody, forceSimulation, forceX, forceY, type SimulationNodeDatum } from 'd3-force'
import type { Graph } from './types'

export interface Point {
  x: number
  y: number
}

export interface Placed extends Point {
  r: number
}

const MIN_RADIUS = 7
const MAX_RADIUS = 30

/** Luas lingkaran, bukan jari-jarinya, yang sebanding dengan nilai. */
export function radius(amount: number, max: number): number {
  return max > 0 ? Math.max(MIN_RADIUS, MAX_RADIUS * Math.sqrt(Math.max(0, amount) / max)) : MIN_RADIUS
}

/** Titik yang sudah ada mulai dari posisi lamanya supaya graf tidak melompat saat difilter. */
export function layout(graph: Graph, previous: ReadonlyMap<string, Point> = new Map()): Map<string, Placed> {
  const max = graph.nodes.reduce((m, node) => Math.max(m, node.amount), 0)
  const items = graph.nodes.map((node): SimulationNodeDatum & { id: string; r: number } => ({
    id: node.id,
    r: radius(node.amount, max),
    ...(previous.has(node.id) ? { x: previous.get(node.id)!.x, y: previous.get(node.id)!.y } : {}),
  }))
  forceSimulation(items)
    .force(
      'link',
      forceLink<(typeof items)[number], { source: string; target: string; strength: number }>(
        graph.edges.map((edge) => ({ ...edge })),
      )
        .id((d) => d.id)
        .distance((d) => 60 + (1 - d.strength) * 90)
        .strength((d) => 0.15 + d.strength * 0.5),
    )
    .force('charge', forceManyBody().strength(-260).distanceMax(420))
    .force('collide', forceCollide<(typeof items)[number]>((d) => d.r + 14))
    .force('x', forceX(0).strength(0.05))
    .force('y', forceY(0).strength(0.08))
    .stop()
    .tick(320)
  return new Map(items.map((item) => [item.id, { x: item.x ?? 0, y: item.y ?? 0, r: item.r }]))
}
