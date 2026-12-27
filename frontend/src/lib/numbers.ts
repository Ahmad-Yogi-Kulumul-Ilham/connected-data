export type DecimalMark = ',' | '.'

const SHAPE = /^\d[\d.,]*$/

/** Buang simbol mata uang, persen, dan tanda negatif; sisakan angka dan pemisahnya. */
function strip(text: string): { body: string; negative: boolean; percent: boolean } | null {
  let s = text.trim()
  let negative = false
  if (/^\(.*\)$/.test(s)) {
    negative = true
    s = s.slice(1, -1).trim()
  }
  const percent = s.endsWith('%')
  if (percent) s = s.slice(0, -1).trim()
  if (/^[-−]/.test(s)) {
    negative = true
    s = s.slice(1).trim()
  }
  s = s.replace(/^(rp\.?|idr|usd|\$|€)\s*/i, '')
  if (/^[-−]/.test(s)) {
    negative = true
    s = s.slice(1)
  }
  s = s.replace(/[\s\u00a0]/g, '').replace(/,-$/, '')
  return SHAPE.test(s) ? { body: s, negative, percent } : null
}

/** Tebak pemisah desimal dari satu angka; null kalau ambigu (misalnya `1.234`). */
function markOf(body: string): DecimalMark | null {
  const dot = body.lastIndexOf('.')
  const comma = body.lastIndexOf(',')
  if (dot >= 0 && comma >= 0) return dot > comma ? '.' : ','
  if (dot < 0 && comma < 0) return null
  const mark = dot >= 0 ? '.' : ','
  const parts = body.split(mark)
  if (parts.length > 2) return mark === '.' ? ',' : '.'
  const isThousands = parts[1].length === 3 && parts[0].length <= 3 && parts[0] !== '0'
  return isThousands ? null : mark
}

/** Format angka ditentukan per kolom, karena satu sel saja sering ambigu. */
export function detectDecimalMark(values: Iterable<string>): DecimalMark | null {
  let dot = 0
  let comma = 0
  for (const value of values) {
    const parsed = strip(value)
    const mark = parsed && markOf(parsed.body)
    if (mark === '.') dot++
    else if (mark === ',') comma++
  }
  if (!dot && !comma) return null
  return dot > comma ? '.' : ','
}

/** `mark` null berarti semua pemisah dianggap pemisah ribuan. */
export function parseNumber(text: string, mark: DecimalMark | null): number | null {
  const parsed = strip(text)
  if (!parsed) return null
  let whole = parsed.body
  let fraction = ''
  if (mark) {
    const at = whole.lastIndexOf(mark)
    if (at >= 0) {
      fraction = whole.slice(at + 1)
      whole = whole.slice(0, at)
    }
    if (whole.includes(mark) || /[.,]/.test(fraction)) return null
  }
  if (/[.,]/.test(whole) && !/^\d{1,3}([.,]\d{3})+$/.test(whole)) return null
  const n = Number(`${whole.replace(/[.,]/g, '')}.${fraction || '0'}`)
  if (!Number.isFinite(n)) return null
  return (parsed.negative ? -n : n) / (parsed.percent ? 100 : 1)
}
