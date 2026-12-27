import { useCallback, useEffect, useMemo, useState } from 'react'
import { buildDataset, columnsOf, dimensions, type TypeOverrides } from '../lib/dataset'
import { applyFilters, fits, type Filters } from '../lib/filter'
import { formatNumber } from '../lib/format'
import type { Measure } from '../lib/measure'
import { loadSegments, makeSegment, saveSegments, segmentsFromColumn, type Segment } from '../lib/segments'
import type { Column, ColumnType, RawTable } from '../lib/types'
import '../styles/table.css'
import '../styles/workspace.css'
import { ColumnSettings } from './ColumnSettings'
import { CompareView } from './CompareView'
import { FilterBar } from './FilterBar'
import { GraphView } from './GraphView'
import { SegmentBar } from './SegmentBar'
import { TableView } from './TableView'

type View = 'graph' | 'compare' | 'table'
const VIEWS: [View, string][] = [
  ['graph', 'Graf'],
  ['compare', 'Bandingkan segmen'],
  ['table', 'Tabel'],
]

/** Ukuran awal: nilai uang dulu, baru jumlah barang. */
const MEASURE_NAMES = [/penjualan|sales|omzet|omset|revenue|pendapatan/i, /total|amount|nilai/i, /jumlah|qty|quantity/i]

function defaultMeasure(numbers: Column[]): string {
  for (const pattern of MEASURE_NAMES) {
    const match = numbers.find((c) => pattern.test(c.name))
    if (match) return match.name
  }
  return ''
}

interface Props {
  fileName: string
  raw: RawTable
  sheets: string[]
  sheet: number
  onSheet: (index: number) => void
  onClose: () => void
}

export function Workspace({ fileName, raw, sheets, sheet, onSheet, onClose }: Props) {
  const [overrides, setOverrides] = useState<TypeOverrides>({})
  const dataset = useMemo(() => buildDataset(raw, overrides), [raw, overrides])
  const [filters, setFilters] = useState<Filters>({})
  const [segments, setSegments] = useState<Segment[]>(() => loadSegments(dataset))
  const [view, setView] = useState<View>('graph')
  const [settings, setSettings] = useState(false)
  const [measureName, setMeasureName] = useState(() => defaultMeasure(columnsOf(dataset, 'number')))
  const [agg, setAgg] = useState<Measure['agg']>('sum')

  useEffect(() => saveSegments(dataset, segments), [dataset, segments])

  const numbers = columnsOf(dataset, 'number')
  const measure = useMemo<Measure>(
    () => ({ column: columnsOf(dataset, 'number').find((c) => c.name === measureName) ?? null, agg }),
    [dataset, measureName, agg],
  )
  const measureLabel = !measure.column
    ? 'Jumlah baris'
    : `${agg === 'sum' ? 'Total' : 'Rata-rata'} ${measure.column.name}`
  const date = columnsOf(dataset, 'date')[0] ?? null
  const rows = useMemo(() => applyFilters(dataset, filters), [dataset, filters])
  const invalid = dataset.columns.reduce((sum, c) => sum + c.invalid, 0)
  const hasDimensions = dimensions(dataset).length > 0

  const changeType = (name: string, type: ColumnType) => {
    const next = { ...overrides, [name]: type }
    const columns = buildDataset(raw, next).columns
    setOverrides(next)
    setFilters(Object.fromEntries(Object.entries(filters).filter(([n, f]) => fits(f, columns.find((c) => c.name === n)))))
  }

  const split = (column: Column) => {
    const created = segmentsFromColumn(rows, column, measure, filters)
    const known = new Set(segments.map((s) => JSON.stringify(s.filters)))
    setSegments([...segments, ...created.filter((s) => !known.has(JSON.stringify(s.filters)))])
    setView('compare')
  }

  const filterTo = useCallback(
    (column: string, values: string[]) => setFilters((f) => ({ ...f, [column]: { kind: 'in', values } })),
    [],
  )
  const saveGroup = (name: string, column: string, values: string[]) => {
    const next: Filters = { ...filters, [column]: { kind: 'in', values } }
    setSegments([...segments, makeSegment(name, next)])
    setFilters(next)
  }

  return (
    <div className="workspace">
      <header className="topbar">
        <h1 className="brand">
          <img src="./favicon.svg" alt="" />
          Connected Data
        </h1>
        <span className="muted truncate file-name" title={fileName}>
          {fileName}
        </span>
        {sheets.length > 1 && (
          <label className="field">
            Sheet
            <select className="select" value={sheet} onChange={(event) => onSheet(Number(event.target.value))}>
              {sheets.map((name, i) => (
                <option key={name} value={i}>
                  {name}
                </option>
              ))}
            </select>
          </label>
        )}
        <button className="button" onClick={onClose}>
          Ganti file
        </button>
        <button className="button" onClick={() => setSettings(true)}>
          Tipe kolom{invalid > 0 && <span className="invalid">({formatNumber(invalid)} sel tidak terbaca)</span>}
        </button>
        <span className="spacer" />
        <label className="field">
          Ukuran
          <select className="select" value={measure.column?.name ?? ''} onChange={(e) => setMeasureName(e.target.value)}>
            <option value="">Jumlah baris</option>
            {numbers.map((c) => (
              <option key={c.name}>{c.name}</option>
            ))}
          </select>
        </label>
        {measure.column && (
          <select
            className="select"
            aria-label="Cara menghitung"
            value={agg}
            onChange={(event) => setAgg(event.target.value as Measure['agg'])}
          >
            <option value="sum">Total</option>
            <option value="avg">Rata-rata</option>
          </select>
        )}
        <div className="tabs" role="group" aria-label="Tampilan">
          {VIEWS.map(([id, label]) => (
            <button key={id} aria-pressed={view === id} onClick={() => setView(id)}>
              {label}
            </button>
          ))}
        </div>
      </header>
      <FilterBar dataset={dataset} filters={filters} onChange={setFilters} />
      <SegmentBar
        dataset={dataset}
        filters={filters}
        segments={segments}
        onApply={setFilters}
        onSave={(name) => setSegments([...segments, makeSegment(name, filters)])}
        onSplit={split}
        onRemove={(id) => setSegments(segments.filter((s) => s.id !== id))}
        onClear={() => setSegments([])}
      />
      {view === 'compare' ? (
        <CompareView
          dataset={dataset}
          segments={segments}
          measure={measure}
          measureLabel={measureLabel}
          date={date}
          onSplit={split}
          onOpen={(segment) => {
            setFilters(segment.filters)
            setView('graph')
          }}
        />
      ) : !rows.length ? (
        <div className="notice">
          <h2>Tidak ada baris yang cocok</h2>
          <p>Kombinasi filter ini tidak menghasilkan data.</p>
          <button className="button" onClick={() => setFilters({})}>
            Hapus semua filter
          </button>
        </div>
      ) : view === 'table' ? (
        <TableView dataset={dataset} rows={rows} fileName={fileName} />
      ) : !hasDimensions ? (
        <div className="notice">
          <h2>Belum ada kolom kategori</h2>
          <p>Graf butuh minimal satu kolom seperti produk atau lokasi. Atur tipe kolomnya jadi “Kategori”.</p>
          <button className="button primary" onClick={() => setSettings(true)}>
            Atur tipe kolom
          </button>
        </div>
      ) : (
        <GraphView
          dataset={dataset}
          rows={rows}
          measure={measure}
          measureLabel={measureLabel}
          date={date}
          onFilter={filterTo}
          onSaveGroup={saveGroup}
        />
      )}
      {settings && <ColumnSettings dataset={dataset} onType={changeType} onClose={() => setSettings(false)} />}
    </div>
  )
}
