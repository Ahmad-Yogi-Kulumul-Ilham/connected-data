import Papa from 'papaparse'
import type { Cell, RawTable } from './types'

export interface Sheet {
  name: string
  table: RawTable
}

const HEADER_SEARCH_ROWS = 15
const isFilled = (cell: Cell) => cell !== null && String(cell).trim() !== ''

/**
 * Laporan Excel sering diawali judul atau baris kosong. Header dianggap baris
 * pertama yang terisi minimal 60% dari baris terlebar.
 */
export function toTable(grid: Cell[][]): RawTable {
  const filled = grid.map((row) => row.filter(isFilled).length)
  const widest = filled.reduce((max, n) => Math.max(max, n), 0)
  if (!widest) return { headers: [], rows: [] }
  const found = filled.slice(0, HEADER_SEARCH_ROWS).findIndex((n) => n >= widest * 0.6)
  const headerAt = found >= 0 ? found : filled.findIndex((n) => n > 0)

  const body = grid.slice(headerAt + 1).filter((_, i) => filled[headerAt + 1 + i] > 0)
  const width = grid.reduce((max, row) => Math.max(max, row.length), 0)
  const keep = Array.from({ length: width }, (_, i) => i).filter(
    (i) => isFilled(grid[headerAt][i] ?? null) || body.some((row) => isFilled(row[i] ?? null)),
  )

  const used = new Set<string>()
  const headers = keep.map((i) => {
    const cell = grid[headerAt][i] ?? null
    const base = isFilled(cell) ? String(cell).trim().replace(/\s+/g, ' ') : `Kolom ${i + 1}`
    let name = base
    for (let n = 2; used.has(name); n++) name = `${base} (${n})`
    used.add(name)
    return name
  })
  return { headers, rows: body.map((row) => keep.map((i) => row[i] ?? null)) }
}

function decode(buffer: ArrayBuffer): string {
  const bytes = new Uint8Array(buffer)
  if (bytes[0] === 0xff && bytes[1] === 0xfe) return new TextDecoder('utf-16le').decode(buffer)
  try {
    return new TextDecoder('utf-8', { fatal: true }).decode(buffer)
  } catch {
    return new TextDecoder('windows-1252').decode(buffer)
  }
}

export function parseCsv(buffer: ArrayBuffer): RawTable {
  // Baris `sep=;` ditulis Excel sebagai petunjuk pemisah, bukan data.
  const text = decode(buffer).replace(/^sep=.\r?\n/i, '')
  return toTable(Papa.parse<string[]>(text, { skipEmptyLines: 'greedy' }).data)
}

export async function parseWorkbook(buffer: ArrayBuffer): Promise<Sheet[]> {
  // Pustaka Excel cukup besar, jadi baru diunduh saat dibutuhkan.
  const XLSX = await import('xlsx')
  const book = XLSX.read(buffer, { dense: true, cellNF: true })
  const pad = (n: number) => String(n).padStart(2, '0')

  return book.SheetNames.map((name) => {
    const grid: Cell[][] = []
    const data = (book.Sheets[name]['!data'] ?? []) as (import('xlsx').CellObject | undefined)[][]
    for (let r = 0; r < data.length; r++) {
      grid.push(
        Array.from(data[r] ?? [], (cell): Cell => {
          if (!cell || cell.v === undefined || cell.t === 'e' || cell.t === 'z') return null
          if (cell.t === 'n' && cell.z && XLSX.SSF.is_date(String(cell.z))) {
            const value = cell.v as number
            if (value < 1) return cell.w ?? value
            const date = XLSX.SSF.parse_date_code(value, { date1904: book.Workbook?.WBProps?.date1904 })
            return `${date.y}-${pad(date.m)}-${pad(date.d)}`
          }
          if (cell.t === 'b') return cell.v ? 'Ya' : 'Tidak'
          return typeof cell.v === 'number' ? cell.v : String(cell.v)
        }),
      )
    }
    return { name, table: toTable(grid) }
  })
}

export async function parseFile(file: File): Promise<Sheet[]> {
  const extension = file.name.split('.').pop()?.toLowerCase() ?? ''
  if (!['csv', 'tsv', 'txt', 'xlsx', 'xls', 'xlsm', 'xlsb'].includes(extension)) {
    throw new Error('Format file belum didukung. Pakai file .xlsx, .xls, atau .csv.')
  }
  const buffer = await file.arrayBuffer()
  const sheets = ['csv', 'tsv', 'txt'].includes(extension)
    ? [{ name: file.name, table: parseCsv(buffer) }]
    : await parseWorkbook(buffer)
  const usable = sheets.filter((sheet) => sheet.table.rows.length > 0)
  if (!usable.length) throw new Error('File ini tidak berisi baris data. Cek lagi isi file atau sheet-nya.')
  return usable
}
