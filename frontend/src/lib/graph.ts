import type { Graph } from './types'

export interface Neighbour {
  id: string
  strength: number
  reasons: { column: string; value: string }[]
}

/** Titik yang terhubung langsung, dari yang terkuat. */
export function neighbours(graph: Graph, id: string): Neighbour[] {
  return graph.edges
    .filter((edge) => edge.source === id || edge.target === id)
    .map((edge) => ({ ...edge, id: edge.source === id ? edge.target : edge.source }))
    .sort((a, b) => b.strength - a.strength)
}
