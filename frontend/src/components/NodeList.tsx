import { useState } from 'react'
import { formatCompact, formatNumber } from '../lib/format'
import type { Graph, GraphNode } from '../lib/graph'

interface Props {
  graph: Graph
  colorOf: (node: GraphNode) => string
  selected: string | null
  onSelect: (id: string | null) => void
  onHover: (id: string | null) => void
}

export function NodeList({ graph, colorOf, selected, onSelect, onHover }: Props) {
  const [search, setSearch] = useState('')
  const query = search.trim().toLowerCase()
  const nodes = [...graph.nodes]
    .filter((node) => node.value.toLowerCase().includes(query))
    .sort((a, b) => b.amount - a.amount)

  return (
    <aside className="node-list" aria-label="Daftar titik">
      <input
        className="input"
        type="search"
        placeholder="Cari di graf"
        aria-label="Cari di graf"
        value={search}
        onChange={(event) => setSearch(event.target.value)}
      />
      <ul>
        {nodes.map((node) => (
          <li key={node.id}>
            <button
              className="option"
              aria-pressed={node.id === selected}
              onClick={() => onSelect(node.id === selected ? null : node.id)}
              onPointerEnter={() => onHover(node.id)}
              onPointerLeave={() => onHover(null)}
            >
              <span className="dot" style={{ background: colorOf(node) }} />
              <span className="truncate" title={node.value}>
                {node.value}
              </span>
              <span className="count">{formatCompact(node.amount)}</span>
            </button>
          </li>
        ))}
      </ul>
      {!nodes.length && <p className="muted small">Tidak ada yang cocok.</p>}
      {graph.hidden > 0 && (
        <p className="muted small">
          {formatNumber(graph.hidden)} nilai yang lebih kecil tidak digambar. Naikkan “Titik” atau pakai filter.
        </p>
      )}
    </aside>
  )
}
