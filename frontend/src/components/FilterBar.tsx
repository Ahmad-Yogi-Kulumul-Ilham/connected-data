import { useMemo, useState } from 'react'
import { columnsOf, dimensions } from '../lib/dataset'
import { applyFilters, countValues, extent, withFilter, type Filter, type Filters } from '../lib/filter'
import { formatDate, formatNumber } from '../lib/format'
import { describeFilter } from '../lib/segments'
import type { Column, Dataset } from '../lib/types'
import { Popover } from './Popover'

const VISIBLE = 7
const MAX_OPTIONS = 200

interface Props {
  dataset: Dataset
  filters: Filters
  onChange: (filters: Filters) => void
}

export function FilterBar({ dataset, filters, onChange }: Props) {
  const [expanded, setExpanded] = useState(false)
  const columns = useMemo(
    () => [...columnsOf(dataset, 'date'), ...dimensions(dataset), ...columnsOf(dataset, 'number')],
    [dataset],
  )
  const shown = columns.filter((c, i) => expanded || i < VISIBLE || filters[c.name])
  const hidden = columns.length - shown.length

  return (
    <div className="bar" role="group" aria-label="Filter">
      <span className="bar-title">Filter</span>
      {shown.map((column) => {
        const filter = filters[column.name]
        return (
          <Popover
            key={column.name}
            active={!!filter}
            label={
              <span className="truncate">
                {column.name}
                {filter && <strong>: {describeFilter(filter)}</strong>}
              </span>
            }
          >
            {(close) => {
              const props = {
                dataset,
                filters,
                column,
                close,
                onFilter: (next: Filter | null) => onChange(withFilter(filters, column.name, next)),
              }
              if (column.type === 'date') return <DateFilter {...props} />
              if (column.type === 'number') return <NumberFilter {...props} />
              return <CategoryFilter {...props} />
            }}
          </Popover>
        )
      })}
      {hidden > 0 && (
        <button className="link" onClick={() => setExpanded(true)}>
          +{hidden} kolom lain
        </button>
      )}
      {Object.keys(filters).length > 0 && (
        <button className="link" onClick={() => onChange({})}>
          Hapus semua filter
        </button>
      )}
    </div>
  )
}

interface FilterProps {
  dataset: Dataset
  filters: Filters
  column: Column
  close: () => void
  onFilter: (filter: Filter | null) => void
}

function CategoryFilter({ dataset, filters, column, onFilter }: FilterProps) {
  const [search, setSearch] = useState('')
  const filter = filters[column.name]
  const selected = new Set(filter?.kind === 'in' ? filter.values : [])

  // Jumlah mengikuti filter lain, tapi pilihan yang nol tetap ditampilkan.
  const options = useMemo(() => {
    const counts = countValues(applyFilters(dataset, filters, column.name), column.index)
    return [...countValues(dataset.rows, column.index).keys()]
      .map((value) => ({ value, count: counts.get(value) ?? 0 }))
      .sort((a, b) => b.count - a.count || a.value.localeCompare(b.value, 'id'))
  }, [dataset, filters, column])
  const matches = options.filter((o) => (o.value || '(kosong)').toLowerCase().includes(search.trim().toLowerCase()))

  const apply = (values: Set<string>) => onFilter(values.size ? { kind: 'in', values: [...values] } : null)
  const toggle = (value: string) => {
    const next = new Set(selected)
    if (!next.delete(value)) next.add(value)
    apply(next)
  }

  return (
    <>
      <input
        className="input"
        type="search"
        autoFocus
        placeholder={`Cari ${column.name.toLowerCase()}`}
        aria-label={`Cari ${column.name}`}
        value={search}
        onChange={(event) => setSearch(event.target.value)}
      />
      <div className="options">
        {matches.slice(0, MAX_OPTIONS).map(({ value, count }) => (
          <label className="option" key={value}>
            <input type="checkbox" checked={selected.has(value)} onChange={() => toggle(value)} />
            <span className="truncate" title={value}>
              {value || '(kosong)'}
            </span>
            <span className="count">{formatNumber(count)}</span>
          </label>
        ))}
        {!matches.length && <p className="muted small">Tidak ada yang cocok.</p>}
        {matches.length > MAX_OPTIONS && (
          <p className="muted small">
            {formatNumber(matches.length - MAX_OPTIONS)} lainnya belum tampil. Persempit dengan pencarian.
          </p>
        )}
      </div>
      <div className="popover-actions">
        <button className="link" onClick={() => apply(new Set([...selected, ...matches.map((o) => o.value)]))}>
          {search ? 'Pilih hasil pencarian' : 'Pilih semua'}
        </button>
        <button className="link" disabled={!filter} onClick={() => onFilter(null)}>
          Kosongkan
        </button>
      </div>
    </>
  )
}

function shiftDays(iso: string, days: number): string {
  return new Date(Date.parse(iso) + days * 86_400_000).toISOString().slice(0, 10)
}

function DateFilter({ dataset, filters, column, close, onFilter }: FilterProps) {
  const filter = filters[column.name]
  const bounds = extent(dataset.rows, column.index) as [string, string] | null
  if (!bounds) return <p className="muted">Kolom ini tidak berisi tanggal.</p>
  const [first, last] = bounds
  const min = filter?.kind === 'range' ? (filter.min as string | null) : null
  const max = filter?.kind === 'range' ? (filter.max as string | null) : null

  const lastYear = Number(last.slice(0, 4))
  const years = Array.from({ length: 4 }, (_, i) => lastYear - i).filter((y) => y >= Number(first.slice(0, 4)))
  const presets: [label: string, min: string | null, max: string | null][] = [
    ['Semua tanggal', null, null],
    ['30 hari terakhir', shiftDays(last, -29), last],
    ['90 hari terakhir', shiftDays(last, -89), last],
    ['Bulan terakhir', `${last.slice(0, 7)}-01`, last],
    ...years.map((y): [string, string, string] => [`Tahun ${y}`, `${y}-01-01`, `${y}-12-31`]),
  ]
  const set = (a: string | null, b: string | null) => onFilter(a || b ? { kind: 'range', min: a, max: b } : null)

  return (
    <>
      <p className="muted small">Dihitung dari tanggal terakhir di data, {formatDate(last)}.</p>
      <div className="options">
        {presets.map(([label, a, b]) => (
          <button
            key={label}
            className="option"
            aria-pressed={min === a && max === b}
            onClick={() => {
              set(a, b)
              close()
            }}
          >
            <span className="truncate">{label}</span>
            <span className="check" aria-hidden>
              {min === a && max === b ? '✓' : ''}
            </span>
          </button>
        ))}
      </div>
      <div className="popover-actions range">
        <label>
          Dari
          <input
            className="input"
            type="date"
            min={first}
            max={max ?? last}
            value={min ?? ''}
            onChange={(event) => set(event.target.value || null, max)}
          />
        </label>
        <label>
          Sampai
          <input
            className="input"
            type="date"
            min={min ?? first}
            max={last}
            value={max ?? ''}
            onChange={(event) => set(min, event.target.value || null)}
          />
        </label>
      </div>
    </>
  )
}

function NumberFilter({ dataset, filters, column, onFilter }: FilterProps) {
  const filter = filters[column.name]
  const bounds = extent(dataset.rows, column.index) as [number, number] | null
  const [min, setMin] = useState(filter?.kind === 'range' ? String(filter.min ?? '') : '')
  const [max, setMax] = useState(filter?.kind === 'range' ? String(filter.max ?? '') : '')
  const set = (a: string, b: string) => {
    setMin(a)
    setMax(b)
    onFilter(a || b ? { kind: 'range', min: a ? Number(a) : null, max: b ? Number(b) : null } : null)
  }
  return (
    <>
      <p className="muted small">
        {bounds ? `Isi data: ${formatNumber(bounds[0])} sampai ${formatNumber(bounds[1])}` : 'Kolom ini kosong.'}
      </p>
      <div className="range">
        <label>
          Minimal
          <input className="input" type="number" step="any" autoFocus value={min} onChange={(e) => set(e.target.value, max)} />
        </label>
        <label>
          Maksimal
          <input className="input" type="number" step="any" value={max} onChange={(e) => set(min, e.target.value)} />
        </label>
      </div>
      <div className="popover-actions">
        <button className="link" disabled={!filter} onClick={() => set('', '')}>
          Kosongkan
        </button>
      </div>
    </>
  )
}
