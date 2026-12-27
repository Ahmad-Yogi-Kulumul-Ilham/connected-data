import { useMemo, useState } from 'react'
import { downloadCsv } from '../lib/exportCsv'
import { formatDate, formatNumber } from '../lib/format'
import type { Cell, Column, Dataset } from '../lib/types'

const PAGE = 100

interface Props {
  dataset: Dataset
  rows: Cell[][]
  fileName: string
}

const show = (cell: Cell, column: Column) => {
  if (cell === null) return ''
  if (typeof cell === 'number') return formatNumber(cell)
  return column.type === 'date' ? formatDate(cell) : cell
}

export function TableView({ dataset, rows, fileName }: Props) {
  const [search, setSearch] = useState('')
  const [sort, setSort] = useState<{ index: number; down: boolean } | null>(null)
  const [page, setPage] = useState(0)

  const result = useMemo(() => {
    const query = search.trim().toLowerCase()
    const found = query
      ? rows.filter((row) => row.some((cell) => cell !== null && String(cell).toLowerCase().includes(query)))
      : rows
    if (!sort) return found
    const { index, down } = sort
    return [...found].sort((a, b) => {
      const [x, y] = [a[index], b[index]]
      // Sel kosong selalu di bawah, ke arah mana pun diurutkan.
      if (x === null || y === null) return Number(x === null) - Number(y === null)
      const order = typeof x === 'number' && typeof y === 'number' ? x - y : String(x).localeCompare(String(y), 'id')
      return down ? -order : order
    })
  }, [rows, search, sort])

  const pages = Math.max(1, Math.ceil(result.length / PAGE))
  const at = Math.min(page, pages - 1)

  return (
    <div className="data-table">
      <div className="table-head">
        <input
          className="input"
          type="search"
          placeholder="Cari di semua kolom"
          aria-label="Cari di semua kolom"
          value={search}
          onChange={(event) => {
            setSearch(event.target.value)
            setPage(0)
          }}
        />
        <span className="muted">{formatNumber(result.length)} baris</span>
        <span className="spacer" />
        <button
          className="button"
          disabled={!result.length}
          onClick={() => downloadCsv(`${fileName.replace(/\.[^.]+$/, '')} - terfilter.csv`, dataset.columns, result)}
        >
          Unduh CSV
        </button>
      </div>
      <div className="table-scroll">
        <table>
          <thead>
            <tr>
              {dataset.columns.map((column) => {
                const down = sort?.index === column.index ? sort.down : null
                return (
                  <th
                    key={column.name}
                    className={column.type === 'number' ? 'number' : ''}
                    aria-sort={down === null ? 'none' : down ? 'descending' : 'ascending'}
                  >
                    <button
                      className="sort"
                      onClick={() => setSort({ index: column.index, down: down === null ? column.type === 'number' : !down })}
                    >
                      {column.name}
                      <span aria-hidden>{down === null ? '' : down ? ' ↓' : ' ↑'}</span>
                    </button>
                  </th>
                )
              })}
            </tr>
          </thead>
          <tbody>
            {result.slice(at * PAGE, (at + 1) * PAGE).map((row, i) => (
              <tr key={at * PAGE + i}>
                {dataset.columns.map((column) => (
                  <td key={column.name} className={column.type === 'number' ? 'number' : ''}>
                    {show(row[column.index], column)}
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {pages > 1 && (
        <div className="table-head">
          <button className="button" disabled={at === 0} onClick={() => setPage(at - 1)}>
            Sebelumnya
          </button>
          <span className="muted">
            Halaman {formatNumber(at + 1)} dari {formatNumber(pages)}
          </span>
          <button className="button" disabled={at >= pages - 1} onClick={() => setPage(at + 1)}>
            Berikutnya
          </button>
        </div>
      )}
    </div>
  )
}
