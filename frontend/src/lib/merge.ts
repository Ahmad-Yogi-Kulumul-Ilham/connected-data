import type { Sheet, Upload } from './types'

/** Harus sejalan dengan `key` di backend/src/merge.rs. */
const key = (name: string) => name.trim().split(/\s+/).join(' ').toLowerCase()

/** Kolom yang tidak ada di semua sheet, jadi sebagian barisnya akan kosong. */
export function unevenColumns(sheets: Sheet[]): string[] {
  const found = new Map<string, { name: string; count: number }>()
  for (const { columns } of sheets) {
    for (const [id, name] of new Map(columns.map((c) => [key(c), c]))) {
      const known = found.get(id)
      if (known) known.count++
      else found.set(id, { name, count: 1 })
    }
  }
  return [...found].filter(([id, c]) => c.count < sheets.length && id !== 'asal file').map(([, c]) => c.name)
}

/** Urutan penggabungan: file yang diupload lebih dulu ada di atas. */
export const chosenSheets = (uploads: Upload[], ids: ReadonlySet<number>): Sheet[] =>
  uploads.toReversed().flatMap((upload) => upload.sheets.filter((sheet) => ids.has(sheet.id)))
