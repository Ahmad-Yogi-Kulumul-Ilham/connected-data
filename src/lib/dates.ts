export type DateOrder = 'dmy' | 'mdy'

const MONTHS = [
  ['januari', 'january'],
  ['februari', 'february', 'pebruari'],
  ['maret', 'march'],
  ['april'],
  ['mei', 'may'],
  ['juni', 'june'],
  ['juli', 'july'],
  ['agustus', 'august', 'agt', 'ags'],
  ['september'],
  ['oktober', 'october'],
  ['november', 'nopember'],
  ['desember', 'december'],
]

const NUMERIC = /^(\d{1,2})[-/.](\d{1,2})[-/.](\d{4}|\d{2})(?:[\sT,].*)?$/

function monthOf(word: string): number {
  const w = word.toLowerCase()
  if (w.length < 3) return 0
  return MONTHS.findIndex((names) => names.some((name) => name.startsWith(w))) + 1
}

function iso(year: string, month: number, day: number): string | null {
  const y = year.length === 2 ? 2000 + Number(year) : Number(year)
  const date = new Date(Date.UTC(y, month - 1, day))
  const valid = date.getUTCFullYear() === y && date.getUTCMonth() === month - 1 && date.getUTCDate() === day
  return valid ? date.toISOString().slice(0, 10) : null
}

/** `03/04/2025` ambigu, jadi urutannya dilihat dari seluruh kolom. Default: hari dulu. */
export function detectDateOrder(values: Iterable<string>): DateOrder {
  let dayFirst = 0
  let monthFirst = 0
  for (const value of values) {
    const m = NUMERIC.exec(value.trim())
    if (!m) continue
    if (Number(m[1]) > 12) dayFirst++
    else if (Number(m[2]) > 12) monthFirst++
  }
  return monthFirst > dayFirst ? 'mdy' : 'dmy'
}

export function parseDate(text: string, order: DateOrder): string | null {
  const s = text.trim()
  let m = /^(\d{4})[-/.](\d{1,2})[-/.](\d{1,2})(?:[\sT].*)?$/.exec(s)
  if (m) return iso(m[1], Number(m[2]), Number(m[3]))

  m = NUMERIC.exec(s)
  if (m) {
    const [a, b] = [Number(m[1]), Number(m[2])]
    return order === 'dmy' ? iso(m[3], b, a) : iso(m[3], a, b)
  }

  m = /^(\d{4})[-/](\d{1,2})$/.exec(s)
  if (m) return iso(m[1], Number(m[2]), 1)

  m = /^(?:[a-z']+,\s*)?(\d{1,2})[\s-]+([a-z]+)\.?[\s,-]+(\d{4}|\d{2})(?:\s.*)?$/i.exec(s)
  if (m && monthOf(m[2])) return iso(m[3], monthOf(m[2]), Number(m[1]))

  m = /^([a-z]+)\.?\s+(\d{1,2}),?\s+(\d{4})$/i.exec(s)
  if (m && monthOf(m[1])) return iso(m[3], monthOf(m[1]), Number(m[2]))

  m = /^([a-z]+)\.?[\s-]+(\d{4})$/i.exec(s)
  if (m && monthOf(m[1])) return iso(m[2], monthOf(m[1]), 1)
  return null
}
