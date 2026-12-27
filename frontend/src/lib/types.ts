export type Cell = string | number | null

export type ColumnType = 'category' | 'date' | 'number' | 'text'

/** Isi file apa adanya, sebelum tipe kolom ditentukan. */
export interface RawTable {
  headers: string[]
  rows: Cell[][]
}

export interface Column {
  name: string
  index: number
  type: ColumnType
  distinct: number
  /** Jumlah sel yang terisi tapi tidak bisa dibaca sebagai tipe kolom ini. */
  invalid: number
}

/** Tanggal disimpan sebagai string `YYYY-MM-DD` supaya bisa dibandingkan langsung. */
export interface Dataset {
  columns: Column[]
  rows: Cell[][]
}
