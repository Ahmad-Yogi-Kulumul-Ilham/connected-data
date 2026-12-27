export interface LabelSpot {
  name: string
  x: number
  y: number
  r: number
}

interface Box {
  left: number
  right: number
  top: number
  bottom: number
}

/** Lebar rata-rata satu huruf pada ukuran 12px. */
const LETTER = 6.6
const HEIGHT = 15

const overlaps = (a: Box, b: Box) => a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom

export const shorten = (text: string) => (text.length > 24 ? `${text.slice(0, 23)}…` : text)

/**
 * Nama yang bisa ditulis di bawah titiknya tanpa saling menimpa.
 * `spots` diurutkan dari yang paling penting; `always` selalu ditulis.
 */
export function visibleLabels(spots: LabelSpot[], always: ReadonlySet<string> = new Set()): Set<string> {
  const taken: Box[] = []
  const shown = new Set<string>()
  const first = spots.filter((spot) => always.has(spot.name))
  for (const { name, x, y, r } of [...first, ...spots.filter((spot) => !always.has(spot.name))]) {
    const half = (shorten(name).length * LETTER) / 2
    const box = { left: x - half, right: x + half, top: y + r + 1, bottom: y + r + 1 + HEIGHT }
    if (!always.has(name) && taken.some((other) => overlaps(box, other))) continue
    taken.push(box)
    shown.add(name)
  }
  return shown
}
