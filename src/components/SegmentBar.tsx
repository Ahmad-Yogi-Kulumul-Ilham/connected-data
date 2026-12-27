import { useState } from 'react'
import { dimensions } from '../lib/dataset'
import { filtersFit, type Filters } from '../lib/filter'
import { formatNumber } from '../lib/format'
import { describeFilters, sameFilters, type Segment } from '../lib/segments'
import type { Column, Dataset } from '../lib/types'
import { Popover } from './Popover'

interface Props {
  dataset: Dataset
  filters: Filters
  segments: Segment[]
  onApply: (filters: Filters) => void
  onSave: (name: string) => void
  onSplit: (column: Column) => void
  onRemove: (id: string) => void
  onClear: () => void
}

export function SegmentBar({ dataset, filters, segments, onApply, onSave, onSplit, onRemove, onClear }: Props) {
  const filtered = Object.keys(filters).length > 0
  const active = segments.find((segment) => sameFilters(segment.filters, filters))

  return (
    <div className="bar" role="group" aria-label="Segmen">
      <span className="bar-title">Segmen</span>
      <button className="chip" aria-pressed={!filtered} onClick={() => onApply({})}>
        Semua data
      </button>
      {segments.map((segment) => {
        const usable = filtersFit(dataset, segment.filters)
        const pressed = segment === active
        return (
          <span className="chip-group" key={segment.id}>
            <button
              className="chip truncate"
              aria-pressed={pressed}
              disabled={!usable}
              title={usable ? describeFilters(segment.filters) : 'Tipe kolomnya berubah, jadi segmen ini tidak bisa dipakai.'}
              onClick={() => onApply(segment.filters)}
            >
              {segment.name}
            </button>
            {(pressed || !usable) && (
              <button className="chip-remove" aria-label={`Hapus segmen ${segment.name}`} onClick={() => onRemove(segment.id)}>
                ×
              </button>
            )}
          </span>
        )
      })}
      {filtered && !active && (
        <Popover label="Simpan filter ini">
          {(close) => (
            <SaveForm
              filters={filters}
              onSave={(name) => {
                onSave(name)
                close()
              }}
            />
          )}
        </Popover>
      )}
      <Popover label="Buat otomatis">
        {(close) => (
          <>
            <p className="muted small">Satu segmen untuk tiap nilai terbesar (maksimal 8) di kolom:</p>
            <div className="options">
              {dimensions(dataset).map((column) => (
                <button
                  key={column.name}
                  className="option"
                  onClick={() => {
                    onSplit(column)
                    close()
                  }}
                >
                  <span className="truncate">{column.name}</span>
                  <span className="count">{formatNumber(column.distinct)} nilai</span>
                </button>
              ))}
            </div>
            {segments.length > 0 && (
              <div className="popover-actions">
                <button
                  className="link"
                  onClick={() => {
                    if (confirm(`Hapus ${segments.length} segmen? Data tidak ikut terhapus.`)) onClear()
                    close()
                  }}
                >
                  Hapus semua segmen
                </button>
              </div>
            )}
          </>
        )}
      </Popover>
    </div>
  )
}

function SaveForm({ filters, onSave }: { filters: Filters; onSave: (name: string) => void }) {
  const [name, setName] = useState('')
  return (
    <form
      style={{ display: 'grid', gap: 10 }}
      onSubmit={(event) => {
        event.preventDefault()
        if (name.trim()) onSave(name.trim())
      }}
    >
      <p className="muted small">{describeFilters(filters)}</p>
      <input
        className="input"
        autoFocus
        maxLength={60}
        placeholder="Misalnya: Kopi di Jawa"
        aria-label="Nama segmen"
        value={name}
        onChange={(event) => setName(event.target.value)}
      />
      <button className="button primary" disabled={!name.trim()}>
        Simpan segmen
      </button>
    </form>
  )
}
