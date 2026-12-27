export interface User {
  id: number
  name: string
  admin: boolean
}

export interface Session {
  user: User | null
  /** Belum ada akun sama sekali. */
  setup: boolean
}

export type Cell = string | number | null

export type ColumnType = 'category' | 'date' | 'number' | 'text'

export interface Column {
  name: string
  index: number
  type: ColumnType
  distinct: number
  /** Sel yang terisi tapi tidak bisa dibaca sebagai tipe kolom ini. */
  invalid: number
  bounds: [Cell, Cell] | null
}

export interface Sheet {
  id: number
  name: string
  rowCount: number
  columns: string[]
}

export interface Upload {
  id: number
  fileName: string
  createdAt: string
  sheets: Sheet[]
}

export interface Dataset {
  id: number
  fileName: string
  sheets: Sheet[]
  rowCount: number
  columns: Column[]
  /** Nama kolom kategori, dari yang paling mungkin dicari. */
  dimensions: string[]
  /** Kolom yang bisa dipakai membandingkan kemiripan. */
  basis: string[]
  date: string | null
}

export type Filter =
  | { kind: 'in'; values: string[] }
  | { kind: 'range'; min: string | number | null; max: string | number | null }

export type Filters = Record<string, Filter>

/** `column` null berarti jumlah baris. */
export interface Measure {
  column: string | null
  agg: 'sum' | 'avg'
}

export interface Segment {
  id: number
  name: string
  filters: Filters
}

export interface GraphNode {
  id: string
  column: string
  value: string
  rows: number
  amount: number
  /** Rata-rata tanggal dalam hari sejak 1970. */
  day: number | null
}

export interface GraphEdge {
  source: string
  target: string
  strength: number
  reasons: { column: string; value: string }[]
}

export interface Graph {
  nodes: GraphNode[]
  edges: GraphEdge[]
  hidden: number
}

export type GraphRequest = { filters: Filters; measure: Measure; limit: number } & (
  | { mode: 'similar'; dimension: string; basis: string[] }
  | { mode: 'related'; dimensions: string[] }
)

export interface MonthPoint {
  month: string
  amount: number
}

export interface Ranked {
  name: string
  amount: number
}

export interface Summary {
  rows: number
  amount: number
  share: number | null
  trend: MonthPoint[]
  breakdowns: { column: string; items: Ranked[] }[]
}

export interface Compared {
  id: number
  rows: number
  amount: number
  share: number | null
  trend: MonthPoint[]
  top: Ranked[]
}

export interface Place {
  name: string
  rows: number
  amount: number
  /** Lintang dan bujur; kosong kalau tidak dikenali. */
  at: [number, number] | null
}

export type LocatedPlace = Place & { at: [number, number] }

export interface Places {
  column: string
  places: Place[]
  /** Jumlah lokasi sebelum dipotong. */
  total: number
}

export interface PeriodTotal {
  rows: number
  amount: number
}

export interface PeriodReport {
  current: PeriodTotal
  previous: PeriodTotal
  /** Dari perubahan terbesar, naik maupun turun. */
  changes: { name: string; current: number; previous: number }[]
  /** Jumlah nilai sebelum dipotong. */
  totalChanges: number
}

export interface RowsRequest {
  filters: Filters
  search: string
  sort: { column: string; down: boolean } | null
  page: number
}
