import { useMemo, useState } from 'react'
import { dimensions } from '../lib/dataset'
import { applyFilters, extent, filtersFit } from '../lib/filter'
import { formatCompact, formatNumber, formatPercent } from '../lib/format'
import { amountOf, byMonth, groupBy, total, type Measure } from '../lib/measure'
import { describeFilters, type Segment } from '../lib/segments'
import type { Column, Dataset } from '../lib/types'
import '../styles/compare.css'
import { Trend } from './Trend'

interface Props {
  dataset: Dataset
  segments: Segment[]
  measure: Measure
  measureLabel: string
  date: Column | null
  onOpen: (segment: Segment) => void
  onSplit: (column: Column) => void
}

export function CompareView({ dataset, segments, measure, measureLabel, date, onOpen, onSplit }: Props) {
  const dims = useMemo(() => dimensions(dataset), [dataset])
  const [topName, setTop] = useState(dims[0]?.name ?? '')
  const top = dims.find((c) => c.name === topName) ?? dims[0]
  const additive = !measure.column || measure.agg === 'sum'

  const results = useMemo(() => {
    const bounds = date && (extent(dataset.rows, date.index) as [string, string] | null)
    const range = bounds && ([bounds[0].slice(0, 7), bounds[1].slice(0, 7)] as [string, string])
    return segments
      .filter((segment) => filtersFit(dataset, segment.filters))
      .map((segment) => {
        const rows = applyFilters(dataset, segment.filters)
        return {
          segment,
          rows: rows.length,
          amount: amountOf(total(rows, measure), measure),
          points: date && range ? byMonth(rows, date, measure, range) : [],
          top: top
            ? [...groupBy(rows, top.index, measure)]
                .map(([name, tally]) => ({ name, amount: amountOf(tally, measure) }))
                .sort((a, b) => b.amount - a.amount)
                .slice(0, 3)
            : [],
        }
      })
      .sort((a, b) => b.amount - a.amount)
  }, [dataset, segments, measure, date, top])

  if (!results.length) {
    return (
      <div className="notice">
        <h2>Belum ada segmen untuk dibandingkan</h2>
        <p>Pasang filter lalu pilih “Simpan filter ini”, atau buat satu segmen untuk tiap nilai di kolom ini:</p>
        <div className="notice-actions">
          {dims.slice(0, 6).map((column) => (
            <button key={column.name} className="button" onClick={() => onSplit(column)}>
              {column.name}
            </button>
          ))}
        </div>
      </div>
    )
  }

  const whole = amountOf(total(dataset.rows, measure), measure)
  const max = Math.max(...results.map((r) => r.amount), 0)
  const amounts = results.flatMap((r) => r.points.map((p) => p.amount))
  const domain: [number, number] = [Math.min(0, ...amounts), Math.max(0, ...amounts)]

  return (
    <div className="compare">
      <div className="compare-head">
        <h2>{measureLabel} per segmen</h2>
        <label className="field">
          Tampilkan teratas dari
          <select className="select" value={top?.name} onChange={(event) => setTop(event.target.value)}>
            {dims.map((c) => (
              <option key={c.name}>{c.name}</option>
            ))}
          </select>
        </label>
      </div>
      <div className="table-scroll">
        <table>
          <thead>
            <tr>
              <th>Segmen</th>
              <th className="compare-bar">{measureLabel}</th>
              {additive && <th className="number">% semua data</th>}
              <th className="number">Baris</th>
              {date && <th className="compare-trend">Tren per bulan, skala sama</th>}
              <th>{top?.name} teratas</th>
            </tr>
          </thead>
          <tbody>
            {results.map((r) => (
              <tr key={r.segment.id}>
                <th scope="row">
                  <button className="link" onClick={() => onOpen(r.segment)}>
                    {r.segment.name}
                  </button>
                  <p className="muted small">{describeFilters(r.segment.filters)}</p>
                </th>
                <td className="compare-bar" title={formatNumber(r.amount)}>
                  <span
                    className="compare-fill"
                    style={{ width: `${max > 0 ? (Math.max(0, r.amount) / max) * 65 : 0}%` }}
                  />
                  {formatCompact(r.amount)}
                </td>
                {additive && <td className="number">{whole > 0 ? formatPercent(r.amount / whole) : '–'}</td>}
                <td className="number">{formatNumber(r.rows)}</td>
                {date && (
                  <td className="compare-trend">
                    <Trend points={r.points} label={`${measureLabel} ${r.segment.name}`} domain={domain} height={68} />
                  </td>
                )}
                <td>
                  {r.top.map((item) => (
                    <p key={item.name}>
                      {item.name} <span className="muted small">{formatCompact(item.amount)}</span>
                    </p>
                  ))}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <p className="muted small">
        Perbandingan memakai semua data, tidak ikut filter yang sedang aktif. Isi segmen boleh beririsan, jadi totalnya
        bisa lebih dari 100%.
      </p>
    </div>
  )
}
