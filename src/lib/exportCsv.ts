import Papa from 'papaparse'
import type { Cell, Column } from './types'

export function toCsv(columns: Column[], rows: Cell[][]): string {
  // escapeFormulae mencegah teks seperti "=HYPERLINK(...)" dijalankan saat dibuka di Excel.
  return Papa.unparse({ fields: columns.map((c) => c.name), data: rows }, { escapeFormulae: true })
}

export function downloadCsv(name: string, columns: Column[], rows: Cell[][]): void {
  // BOM membuat Excel membaca huruf non-ASCII dengan benar.
  const url = URL.createObjectURL(new Blob(['\ufeff', toCsv(columns, rows)], { type: 'text/csv;charset=utf-8' }))
  const link = document.createElement('a')
  link.href = url
  link.download = name
  link.click()
  setTimeout(() => URL.revokeObjectURL(url), 1000)
}
