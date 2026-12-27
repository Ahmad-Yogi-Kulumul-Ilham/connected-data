import { addTo, amountOf, emptyTally, type Measure, type Tally } from './measure'
import type { Cell, Column } from './types'

export interface GraphNode {
  id: string
  column: string
  value: string
  rows: number
  amount: number
  /** Rata-rata tanggal dalam hitungan hari sejak 1970; null kalau tidak ada tanggal. */
  day: number | null
}

export interface GraphEdge {
  source: string
  target: string
  /** 0 sampai 1. */
  strength: number
}

export interface Reason {
  column: string
  value: string
  shareA: number
  shareB: number
}

export interface Graph {
  nodes: GraphNode[]
  edges: GraphEdge[]
  /** Nilai yang tidak digambar karena melebihi batas jumlah titik. */
  hidden: number
  /** Ciri yang paling membuat dua titik mirip; kosong di mode hubungan. */
  explain: (a: string, b: string) => Reason[]
}

export const nodeId = (column: string, value: string) => `${column}\u0000${value}`

const DAY = 86_400_000

/** Bobot baris: ikut ukuran kalau dijumlahkan, selain itu setiap baris bernilai sama. */
function weightOf(row: Cell[], measure: Measure): number {
  if (!measure.column || measure.agg === 'avg') return 1
  const value = row[measure.column.index]
  return typeof value === 'number' ? Math.max(0, value) : 0
}

function collectNodes(rows: Cell[][], column: Column, measure: Measure, date: Column | null): GraphNode[] {
  const groups = new Map<string, { tally: Tally; days: number; dated: number }>()
  for (const row of rows) {
    const cell = row[column.index]
    if (cell === null) continue
    const value = String(cell)
    let group = groups.get(value)
    if (!group) groups.set(value, (group = { tally: emptyTally(), days: 0, dated: 0 }))
    addTo(group.tally, row, measure)
    const when = date && row[date.index]
    if (typeof when === 'string') {
      group.days += Date.parse(when) / DAY
      group.dated++
    }
  }
  return [...groups]
    .map(([value, { tally, days, dated }]) => ({
      id: nodeId(column.name, value),
      column: column.name,
      value,
      rows: tally.rows,
      amount: amountOf(tally, measure),
      day: dated ? days / dated : null,
    }))
    .sort((a, b) => b.amount - a.amount || a.value.localeCompare(b.value))
}

/** Ambil beberapa hubungan terkuat dari setiap titik supaya graf tidak jadi benang kusut. */
function strongest(pairs: GraphEdge[], perNode: number): GraphEdge[] {
  const byNode = new Map<string, GraphEdge[]>()
  for (const edge of pairs) {
    for (const id of [edge.source, edge.target]) {
      const list = byNode.get(id)
      if (list) list.push(edge)
      else byNode.set(id, [edge])
    }
  }
  const kept = new Set<GraphEdge>()
  for (const list of byNode.values()) {
    list.sort((a, b) => b.strength - a.strength)
    list.slice(0, perNode).forEach((edge) => kept.add(edge))
  }
  return [...kept]
}

export interface SimilarityOptions {
  dimension: Column
  /** Kolom yang dibandingkan. Tanggal dibandingkan per bulan. */
  basis: Column[]
  measure: Measure
  date: Column | null
  limit: number
  perNode?: number
  minStrength?: number
}

const featureKey = (cell: string | number, column: Column) =>
  column.type === 'date' ? String(cell).slice(0, 7) : String(cell)

/**
 * Seperti Connected Papers: dua titik dekat kalau polanya mirip, bukan karena
 * muncul bersama. Pola setiap titik dibandingkan terhadap pola umum seluruh data,
 * jadi "sama-sama laku di Jakarta" tidak dihitung kalau semua memang laku di sana.
 */
export function similarityGraph(rows: Cell[][], options: SimilarityOptions): Graph {
  const { dimension, measure, date, limit, perNode = 3, minStrength = 0.1 } = options
  const basis = options.basis.filter((c) => c.name !== dimension.name)
  const all = collectNodes(rows, dimension, measure, date)
  const nodes = all.slice(0, limit)
  const position = new Map(nodes.map((node, i) => [node.value, i]))
  // Dengan 2-3 titik saja, selisih dari pola umum selalu berlawanan arah.
  const center = all.length > 3

  const features = basis.map((column) => {
    const shares = nodes.map(() => new Map<string, number>())
    const sums = nodes.map(() => 0)
    const common = new Map<string, number>()
    let commonSum = 0
    for (const row of rows) {
      const item = row[dimension.index]
      const cell = row[column.index]
      if (item === null || cell === null) continue
      const weight = weightOf(row, measure)
      if (!weight) continue
      const key = featureKey(cell, column)
      common.set(key, (common.get(key) ?? 0) + weight)
      commonSum += weight
      const i = position.get(String(item))
      if (i === undefined) continue
      shares[i].set(key, (shares[i].get(key) ?? 0) + weight)
      sums[i] += weight
    }
    const keys = [...common.keys()]
    const baseline = keys.map((key) => (common.get(key) ?? 0) / (commonSum || 1))
    const vectors = shares.map((share, i) => {
      if (!sums[i]) return null
      const vector = keys.map((key, k) => (share.get(key) ?? 0) / sums[i] - (center ? baseline[k] : 0))
      const norm = Math.sqrt(vector.reduce((sum, v) => sum + v * v, 0))
      return norm > 1e-9 ? vector.map((v) => v / norm) : null
    })
    return { column, keys, baseline, vectors, share: (i: number, k: number) => (shares[i].get(keys[k]) ?? 0) / (sums[i] || 1) }
  })

  const pairs: GraphEdge[] = []
  for (let i = 0; i < nodes.length; i++) {
    for (let j = i + 1; j < nodes.length; j++) {
      let sum = 0
      for (const { vectors } of features) {
        const [a, b] = [vectors[i], vectors[j]]
        if (a && b) for (let k = 0; k < a.length; k++) sum += a[k] * b[k]
      }
      const strength = features.length ? Math.min(1, sum / features.length) : 0
      if (strength >= minStrength) pairs.push({ source: nodes[i].id, target: nodes[j].id, strength })
    }
  }

  const byId = new Map(nodes.map((node, i) => [node.id, i]))
  const explain = (a: string, b: string): Reason[] => {
    const [i, j] = [byId.get(a), byId.get(b)]
    if (i === undefined || j === undefined) return []
    const reasons: (Reason & { score: number })[] = []
    for (const feature of features) {
      const [va, vb] = [feature.vectors[i], feature.vectors[j]]
      if (!va || !vb) continue
      feature.keys.forEach((value, k) => {
        if (va[k] <= 0 || vb[k] <= 0) return
        reasons.push({
          column: feature.column.name,
          value,
          shareA: feature.share(i, k),
          shareB: feature.share(j, k),
          score: va[k] * vb[k],
        })
      })
    }
    return reasons
      .sort((x, y) => y.score - x.score)
      .slice(0, 3)
      .map(({ score: _, ...reason }) => reason)
  }
  return { nodes, edges: strongest(pairs, perNode), hidden: all.length - nodes.length, explain }
}

export interface RelationOptions {
  dimensions: Column[]
  measure: Measure
  date: Column | null
  /** Batas titik per dimensi. */
  limit: number
  perNode?: number
}

/** Menghubungkan nilai dari kolom berbeda yang muncul di baris yang sama. */
export function relationGraph(rows: Cell[][], options: RelationOptions): Graph {
  const { dimensions, measure, date, limit, perNode = 3 } = options
  let hidden = 0
  const nodes = dimensions.flatMap((column) => {
    const all = collectNodes(rows, column, measure, date)
    hidden += Math.max(0, all.length - limit)
    return all.slice(0, limit)
  })
  const shown = new Set(nodes.map((node) => node.id))
  const totals = new Map<string, number>()
  const together = new Map<string, { source: string; target: string; weight: number }>()
  for (const row of rows) {
    const weight = weightOf(row, measure)
    if (!weight) continue
    const ids = dimensions.flatMap((c) => {
      const cell = row[c.index]
      const id = cell === null ? '' : nodeId(c.name, String(cell))
      return shown.has(id) ? [id] : []
    })
    ids.forEach((source, i) => {
      totals.set(source, (totals.get(source) ?? 0) + weight)
      for (const target of ids.slice(i + 1)) {
        const key = `${source}\u0001${target}`
        const pair = together.get(key)
        if (pair) pair.weight += weight
        else together.set(key, { source, target, weight })
      }
    })
  }
  const pairs = [...together.values()].map(({ source, target, weight }) => ({
    source,
    target,
    strength: Math.min(1, weight / Math.sqrt((totals.get(source) ?? 1) * (totals.get(target) ?? 1))),
  }))
  return { nodes, edges: strongest(pairs, perNode), hidden, explain: () => [] }
}

export function neighbours(graph: Graph, id: string): { id: string; strength: number }[] {
  return graph.edges
    .filter((edge) => edge.source === id || edge.target === id)
    .map((edge) => ({ id: edge.source === id ? edge.target : edge.source, strength: edge.strength }))
    .sort((a, b) => b.strength - a.strength)
}
