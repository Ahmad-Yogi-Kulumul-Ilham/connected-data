import { useCallback, useMemo, useState } from 'react'
import { dimensions } from '../lib/dataset'
import { formatCompact, formatEpochDay } from '../lib/format'
import { relationGraph, similarityGraph, type GraphNode } from '../lib/graph'
import type { Measure } from '../lib/measure'
import type { Cell, Column, Dataset } from '../lib/types'
import '../styles/graph.css'
import { DetailPanel } from './DetailPanel'
import { GraphCanvas } from './GraphCanvas'
import { NodeList } from './NodeList'
import { Popover } from './Popover'

type Mode = 'similar' | 'related'

const SERIES = ['var(--series-1)', 'var(--series-2)', 'var(--series-3)']
/** Kolom dengan terlalu banyak nilai jarang membentuk pola dan membuat hitungan berat. */
const MAX_BASIS_VALUES = 500
/** Di bawah selisih ini semua titik praktis seumur, jadi warna lebih berguna untuk ukuran. */
const MIN_DAY_SPREAD = 45

interface Props {
  dataset: Dataset
  rows: Cell[][]
  measure: Measure
  measureLabel: string
  date: Column | null
  onFilter: (column: string, values: string[]) => void
  onSaveGroup: (name: string, column: string, values: string[]) => void
}

export function GraphView({ dataset, rows, measure, measureLabel, date, onFilter, onSaveGroup }: Props) {
  const dims = useMemo(() => dimensions(dataset), [dataset])
  const [mode, setMode] = useState<Mode>('similar')
  const [dimensionName, setDimension] = useState(dims[0]?.name ?? '')
  const [slots, setSlots] = useState<string[]>([dims[0]?.name ?? '', dims[1]?.name ?? '', ''])
  const [excluded, setExcluded] = useState<ReadonlySet<string>>(new Set())
  const [limit, setLimit] = useState(40)
  const [selected, setSelected] = useState<string | null>(null)
  const [hovered, setHovered] = useState<string | null>(null)

  const dimension = dims.find((c) => c.name === dimensionName) ?? dims[0]
  const candidates = useMemo(
    () => [...dims.filter((c) => c.distinct <= MAX_BASIS_VALUES), ...(date ? [date] : [])],
    [dims, date],
  )
  const basis = useMemo(
    () => candidates.filter((c) => c !== dimension && !excluded.has(c.name)),
    [candidates, dimension, excluded],
  )
  const slotColumns = useMemo(() => slots.map((name) => dims.find((c) => c.name === name)), [slots, dims])

  const graph = useMemo(() => {
    if (mode === 'similar') return similarityGraph(rows, { dimension, basis, measure, date, limit })
    const chosen = slotColumns.filter((c) => c !== undefined)
    return relationGraph(rows, { dimensions: chosen, measure, date, limit: Math.ceil(limit / Math.max(1, chosen.length)) })
  }, [mode, rows, dimension, basis, measure, date, limit, slotColumns])

  const scale = useMemo(() => {
    const days = graph.nodes.map((n) => n.day).filter((d) => d !== null)
    const useDay = days.length > 0 && Math.max(...days) - Math.min(...days) >= MIN_DAY_SPREAD
    const valueOf = (n: GraphNode) => (useDay ? n.day : n.amount)
    const values = graph.nodes.map(valueOf).filter((v) => v !== null)
    const min = Math.min(...values)
    const max = Math.max(...values)
    return { useDay, min, max, ratio: (n: GraphNode) => (max > min ? ((valueOf(n) ?? min) - min) / (max - min) : 0.5) }
  }, [graph])

  const colorOf = useCallback(
    (node: GraphNode) => {
      if (mode === 'related') return SERIES[slots.indexOf(node.column)] ?? SERIES[0]
      return `color-mix(in oklab, var(--seq-high) ${Math.round(scale.ratio(node) * 100)}%, var(--seq-low))`
    },
    [mode, slots, scale],
  )

  const current = graph.nodes.some((n) => n.id === selected) ? selected : null
  const pointed = graph.nodes.some((n) => n.id === hovered) ? hovered : null

  return (
    <div className="graph-view">
      <div className="graph-controls">
        <div className="tabs" role="group" aria-label="Jenis graf">
          <button aria-pressed={mode === 'similar'} onClick={() => setMode('similar')}>
            Kemiripan
          </button>
          <button aria-pressed={mode === 'related'} onClick={() => setMode('related')}>
            Hubungan
          </button>
        </div>
        {mode === 'similar' ? (
          <>
            <label className="field">
              Titik = tiap
              <select className="select" value={dimension.name} onChange={(event) => setDimension(event.target.value)}>
                {dims.map((c) => (
                  <option key={c.name}>{c.name}</option>
                ))}
              </select>
            </label>
            <Popover label={<span className="truncate">Mirip dari: {basis.map((c) => c.name).join(', ') || 'belum dipilih'}</span>}>
              {() => (
                <div className="options">
                  {candidates
                    .filter((c) => c !== dimension)
                    .map((c) => (
                      <label className="option" key={c.name}>
                        <input
                          type="checkbox"
                          checked={!excluded.has(c.name)}
                          onChange={() => {
                            const next = new Set(excluded)
                            if (!next.delete(c.name)) next.add(c.name)
                            setExcluded(next)
                          }}
                        />
                        <span className="truncate">{c.type === 'date' ? `${c.name} (per bulan)` : c.name}</span>
                      </label>
                    ))}
                </div>
              )}
            </Popover>
          </>
        ) : (
          slots.map((name, slot) => (
            <label className="field" key={slot}>
              <span className="dot" style={{ background: SERIES[slot] }} />
              <span className="visually-hidden">Kolom {slot + 1}</span>
              <select
                className="select"
                value={name}
                onChange={(event) => setSlots(slots.map((s, i) => (i === slot ? event.target.value : s)))}
              >
                <option value="">Tidak dipakai</option>
                {dims
                  .filter((c) => c.name === name || !slots.includes(c.name))
                  .map((c) => (
                    <option key={c.name}>{c.name}</option>
                  ))}
              </select>
            </label>
          ))
        )}
        <label className="field">
          Titik maks.
          <select className="select" value={limit} onChange={(event) => setLimit(Number(event.target.value))}>
            {[20, 40, 80, 120].map((n) => (
              <option key={n}>{n}</option>
            ))}
          </select>
        </label>
      </div>
      <div className="graph-body">
        <NodeList graph={graph} colorOf={colorOf} selected={current} onSelect={setSelected} onHover={setHovered} />
        <div className="graph-stage">
          <GraphCanvas
            graph={graph}
            colorOf={colorOf}
            measureLabel={measureLabel}
            selected={current}
            hovered={pointed}
            onSelect={setSelected}
            onHover={setHovered}
          />
          <div className="legend small">
            <span>Ukuran: {measureLabel}</span>
            {mode === 'similar' && scale.max > scale.min && (
              <span className="legend-scale">
                {scale.useDay ? 'Rata-rata tanggal:' : `Warna: ${measureLabel}`}
                <span>{scale.useDay ? formatEpochDay(scale.min) : formatCompact(scale.min)}</span>
                <span className="legend-ramp" />
                <span>{scale.useDay ? formatEpochDay(scale.max) : formatCompact(scale.max)}</span>
              </span>
            )}
            <span>{mode === 'similar' ? 'Garis: pola yang mirip' : 'Garis: muncul di baris yang sama'}</span>
          </div>
          {graph.nodes.length > 1 && !graph.edges.length && (
            <p className="canvas-note">
              {mode === 'similar'
                ? 'Belum ada yang polanya mirip. Coba tambah kolom di “Mirip dari” atau longgarkan filter.'
                : 'Belum ada hubungan. Pilih minimal dua kolom.'}
            </p>
          )}
        </div>
        <DetailPanel
          dataset={dataset}
          rows={rows}
          graph={graph}
          mode={mode}
          measure={measure}
          measureLabel={measureLabel}
          date={date}
          selected={current}
          onSelect={setSelected}
          onFilter={onFilter}
          onSaveGroup={onSaveGroup}
        />
      </div>
    </div>
  )
}
