import { detectDateOrder, parseDate } from './dates'
import { detectDecimalMark, parseNumber } from './numbers'
import type { Cell, Column, ColumnType, Dataset, RawTable } from './types'

/** Minimal segini bagian kolom harus terbaca supaya dianggap tanggal atau angka. */
const MAJORITY = 0.9
const BLANKS = new Set(['', '-', '–', 'n/a', '#n/a', 'null', 'nan'])
const ID_NAME = /(^|[\s_.-])(id|no|nomor|nomer|kode|code|nik|npwp|sku|telp|telepon|hp|phone|invoice|faktur|resi)($|[\s_.-])/i
const YEAR_NAME = /tahun|year/i

export type TypeOverrides = Record<string, ColumnType>

const isBlank = (cell: Cell) =>
  cell === null || (typeof cell === 'string' && BLANKS.has(cell.trim().toLowerCase()))

const toText = (cell: string | number) => String(cell).trim().replace(/\s+/g, ' ')

type Converter = (cell: string | number) => Cell

function converters(values: (string | number)[]): Record<ColumnType, Converter> {
  const texts = values.filter((v) => typeof v === 'string')
  const order = detectDateOrder(texts)
  const mark = detectDecimalMark(texts)
  return {
    date: (v) => (typeof v === 'string' ? parseDate(v, order) : null),
    number: (v) => (typeof v === 'number' ? v : parseNumber(v, mark)),
    category: toText,
    text: toText,
  }
}

function inferType(name: string, values: (string | number)[], convert: Record<ColumnType, Converter>): ColumnType {
  if (!values.length) return 'text'
  const ratio = (type: ColumnType) => values.filter((v) => convert[type](v) !== null).length / values.length
  if (ratio('date') >= MAJORITY) return 'date'

  const isId = ID_NAME.test(name) || values.some((v) => typeof v === 'string' && /^0\d+$/.test(v.trim()))
  const isYear = YEAR_NAME.test(name) && values.every((v) => /^\d{4}$/.test(toText(v)))
  if (!isId && !isYear && ratio('number') >= MAJORITY) return 'number'

  const distinct = new Set(values.map(toText)).size
  const averageLength = values.reduce<number>((sum, v) => sum + toText(v).length, 0) / values.length
  const allUnique = distinct === values.length && values.length > 1
  if (averageLength > 60 || (isId && allUnique)) return 'text'
  return distinct <= 30 || distinct / values.length <= 0.5 ? 'category' : 'text'
}

export function buildDataset(raw: RawTable, overrides: TypeOverrides = {}): Dataset {
  const rows: Cell[][] = raw.rows.map(() => new Array<Cell>(raw.headers.length).fill(null))
  const columns = raw.headers.map((name, index): Column => {
    const values: (string | number)[] = []
    for (const row of raw.rows) {
      const cell = row[index] ?? null
      if (!isBlank(cell)) values.push(cell as string | number)
    }
    const convert = converters(values)
    const type = overrides[name] ?? inferType(name, values, convert)
    const distinct = new Set<Cell>()
    let invalid = 0
    raw.rows.forEach((row, r) => {
      const cell = row[index] ?? null
      if (isBlank(cell)) return
      const value = convert[type](cell as string | number)
      if (value === null) invalid++
      else distinct.add(value)
      rows[r][index] = value
    })
    return { name, index, type, distinct: distinct.size, invalid }
  })
  return { columns, rows }
}

const PRODUCT = /produk|product|barang|item|menu|merek|brand/i
const LOCATION = /lokasi|location|kota|city|provinsi|cabang|branch|wilayah|region|area|toko|store|negara|country/i

/** Kolom kategori, diurutkan dari yang paling mungkin dicari: produk, lokasi, lalu sisanya. */
export function dimensions(dataset: Dataset): Column[] {
  const rank = (c: Column) => (PRODUCT.test(c.name) ? 0 : LOCATION.test(c.name) ? 1 : 2)
  return dataset.columns
    .filter((c) => c.type === 'category' && c.distinct > 0)
    .sort((a, b) => rank(a) - rank(b) || a.index - b.index)
}

export const columnsOf = (dataset: Dataset, type: ColumnType) => dataset.columns.filter((c) => c.type === type)
