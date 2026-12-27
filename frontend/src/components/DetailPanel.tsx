import { useMemo } from 'react'
import { dimensions } from '../lib/dataset'
import { formatCompact, formatMonth, formatNumber, formatPercent } from '../lib/format'
import { neighbours, type Graph } from '../lib/graph'
import { amountOf, byMonth, groupBy, total, type Measure } from '../lib/measure'
import type { Cell, Column, Dataset } from '../lib/types'
import { Bars } from './Bars'
import { Trend } from './Trend'

interface Props {
  dataset: Dataset
  rows: Cell[][]
  graph: Graph
  mode: 'similar' | 'related'
  measure: Measure
  measureLabel: string
  date: Column | null
  selected: string | null
  onSelect: (id: string | null) => void
  onFilter: (column: string, values: string[]) => void
  onSaveGroup: (name: string, column: string, values: string[]) => void
}

export function DetailPanel(props: Props) {
  const { dataset, rows, graph, mode, measure, measureLabel, date, selected, onSelect, onFilter, onSaveGroup } = props
  const node = graph.nodes.find((n) => n.id === selected) ?? null
  const column = node && dataset.columns.find((c) => c.name === node.column)

  const own = useMemo(
    () => (node && column ? rows.filter((row) => String(row[column.index]) === node.value) : rows),
    [rows, node, column],
  )
  const summary = total(own, measure)
  const amount = amountOf(summary, measure)
  const whole = amountOf(total(rows, measure), measure)
  const additive = !measure.column || measure.agg === 'sum'
  const points = useMemo(() => (date ? byMonth(own, date, measure) : []), [own, date, measure])
  const breakdowns = useMemo(
    () =>
      dimensions(dataset)
        .filter((c) => c.name !== node?.column)
        .slice(0, 3)
        .map((c) => ({
          column: c,
          items: [...groupBy(own, c.index, measure)]
            .map(([name, tally]) => ({ key: name, name, amount: amountOf(tally, measure) }))
            .sort((a, b) => b.amount - a.amount)
            .slice(0, 5),
        })),
    [dataset, own, measure, node?.column],
  )
  const near = node ? neighbours(graph, node.id) : []
  const nameOf = (id: string) => graph.nodes.find((n) => n.id === id)

  return (
    <aside className="detail" aria-label="Detail">
      <div>
        <p className="muted small">{node ? node.column : 'Ringkasan data yang tampil'}</p>
        <h2>{node ? node.value : 'Semua titik'}</h2>
      </div>
      <div>
        <p className="muted small">{measureLabel}</p>
        <p className="figure" title={formatNumber(amount)}>
          {formatCompact(amount)}
        </p>
        <p className="muted small">
          {node && additive && whole > 0 && `${formatPercent(amount / whole)} dari yang tampil · `}
          {formatNumber(own.length)} baris
        </p>
      </div>
      {!node && <p className="muted">Klik sebuah titik untuk melihat detail dan hubungannya.</p>}
      {node && (
        <div className="detail-actions">
          <button className="button" onClick={() => onFilter(node.column, [node.value])}>
            Filter ke ini
          </button>
          {mode === 'similar' && near.length > 0 && (
            <button
              className="button"
              onClick={() =>
                onSaveGroup(`${node.value} & yang mirip`, node.column, [
                  node.value,
                  ...near.flatMap((n) => nameOf(n.id)?.value ?? []),
                ])
              }
            >
              Jadikan segmen dengan yang mirip
            </button>
          )}
        </div>
      )}
      {node && (
        <section>
          <h3>{mode === 'similar' ? 'Paling mirip' : 'Paling terhubung'}</h3>
          {!near.length && (
            <p className="muted small">
              {mode === 'similar' ? 'Tidak ada yang polanya cukup mirip.' : 'Tidak ada hubungan di data yang tampil.'}
            </p>
          )}
          <ul className="near">
            {near.slice(0, 6).map(({ id, strength }) => {
              const other = nameOf(id)
              if (!other) return null
              const reasons = graph.explain(node.id, id)
              return (
                <li key={id}>
                  <button className="link" onClick={() => onSelect(id)}>
                    {other.value}
                  </button>
                  <span className="count">{formatPercent(strength)}</span>
                  <p className="muted small">
                    {mode === 'related'
                      ? other.column
                      : reasons.length > 0 &&
                        `Sama-sama tinggi di ${reasons
                          .map((r) => (/^\d{4}-\d{2}$/.test(r.value) ? formatMonth(r.value) : r.value))
                          .join(', ')}`}
                  </p>
                </li>
              )
            })}
          </ul>
        </section>
      )}
      {date && (
        <section>
          <h3>Tren per bulan</h3>
          <Trend points={points} label={measureLabel} />
        </section>
      )}
      {breakdowns.map(({ column: c, items }) => (
        <section key={c.name}>
          <h3>{c.name} teratas</h3>
          <Bars items={items} />
        </section>
      ))}
    </aside>
  )
}
