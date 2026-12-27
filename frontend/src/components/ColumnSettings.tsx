import { useEffect, useRef } from 'react'
import { formatNumber } from '../lib/format'
import type { ColumnType, Dataset } from '../lib/types'
import '../styles/columns.css'

const TYPES: [ColumnType, string][] = [
  ['category', 'Kategori (bisa jadi titik)'],
  ['date', 'Tanggal'],
  ['number', 'Angka'],
  ['text', 'Teks bebas (tidak dianalisis)'],
]

interface Props {
  dataset: Dataset
  onType: (name: string, type: ColumnType) => void
  onClose: () => void
}

export function ColumnSettings({ dataset, onType, onClose }: Props) {
  const dialog = useRef<HTMLDialogElement>(null)
  useEffect(() => {
    const element = dialog.current
    element?.showModal()
    return () => element?.close()
  }, [])

  return (
    <dialog ref={dialog} className="columns" aria-labelledby="columns-title" onCancel={onClose}>
      <h2 id="columns-title">Tipe kolom</h2>
      <p className="muted">Tipe ditebak dari isi file. Ubah kalau ada yang keliru.</p>
      <ul>
        {dataset.columns.map((column) => (
          <li key={column.name}>
            <div>
              <p className="truncate" title={column.name}>
                {column.name}
              </p>
              <p className="muted small">
                {formatNumber(column.distinct)} nilai berbeda
                {column.invalid > 0 && (
                  <strong className="invalid"> · {formatNumber(column.invalid)} sel tidak terbaca, dianggap kosong</strong>
                )}
              </p>
            </div>
            <select
              className="select"
              aria-label={`Tipe ${column.name}`}
              value={column.type}
              onChange={(event) => onType(column.name, event.target.value as ColumnType)}
            >
              {TYPES.map(([type, label]) => (
                <option key={type} value={type}>
                  {label}
                </option>
              ))}
            </select>
          </li>
        ))}
      </ul>
      <button className="button primary" onClick={onClose}>
        Selesai
      </button>
    </dialog>
  )
}
