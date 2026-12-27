export interface Period {
  from: string
  to: string
}

export interface PeriodPair {
  current: Period
  previous: Period
}

/** `span` panjang periode dan `back` jarak ke periode pembanding, dalam bulan. */
export const PRESETS = [
  { id: 'month', label: 'Bulan terakhir dan bulan sebelumnya', span: 1, back: 1 },
  { id: 'month-last-year', label: 'Bulan terakhir dan bulan yang sama tahun lalu', span: 1, back: 12 },
  { id: 'quarter', label: 'Triwulan terakhir dan triwulan sebelumnya', span: 3, back: 3 },
  { id: 'year', label: 'Tahun terakhir dan tahun sebelumnya', span: 12, back: 12 },
] as const

export type PresetId = (typeof PRESETS)[number]['id']

/** `month` dihitung dari tahun 0, jadi bisa langsung dikurangi. */
const iso = (month: number, day: number) =>
  `${String(Math.floor(month / 12)).padStart(4, '0')}-${String((month % 12) + 1).padStart(2, '0')}-${String(day).padStart(2, '0')}`

const daysIn = (month: number) => new Date(Date.UTC(Math.floor(month / 12), (month % 12) + 1, 0)).getUTCDate()

/**
 * Dihitung dari tanggal terakhir di data. Kalau periodenya belum penuh, pembandingnya
 * dipotong di tanggal yang sama supaya setengah bulan tidak dibandingkan dengan sebulan penuh.
 */
export function periodPair(id: PresetId, last: string): PeriodPair {
  const { span, back } = PRESETS.find((preset) => preset.id === id) ?? PRESETS[0]
  const [year, month, day] = last.split('-').map(Number)
  const end = year * 12 + month - 1
  const start = end - (end % span)
  const whole = day === daysIn(end)
  return {
    current: { from: iso(start, 1), to: last },
    previous: { from: iso(start - back, 1), to: iso(end - back, whole ? daysIn(end - back) : Math.min(day, daysIn(end - back))) },
  }
}

/** Kosong kalau tidak ada pembandingnya. */
export const growth = (current: number, previous: number): number | null =>
  previous === 0 ? null : (current - previous) / Math.abs(previous)
