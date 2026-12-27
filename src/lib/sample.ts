import type { RawTable } from './types'

/** Data penjualan karangan untuk mencoba aplikasi. Pola dibuat supaya ada kelompok yang terlihat. */
const PRODUCTS: [name: string, category: string, price: number, taste: number][] = [
  ['Kopi Susu', 'Minuman', 18000, 0], ['Kopi Hitam', 'Minuman', 12000, 0], ['Es Teh', 'Minuman', 8000, 1],
  ['Matcha Latte', 'Minuman', 25000, 0], ['Jus Jeruk', 'Minuman', 15000, 1], ['Croissant', 'Roti', 22000, 0],
  ['Roti Bakar', 'Roti', 16000, 2], ['Donat', 'Roti', 9000, 2], ['Bagel', 'Roti', 24000, 0],
  ['Nasi Goreng', 'Makanan', 28000, 1], ['Mie Ayam', 'Makanan', 22000, 1], ['Ayam Geprek', 'Makanan', 25000, 1],
  ['Rice Bowl', 'Makanan', 32000, 0], ['Soto', 'Makanan', 20000, 1], ['Keripik', 'Camilan', 12000, 2],
  ['Pisang Goreng', 'Camilan', 10000, 2], ['Cookies', 'Camilan', 18000, 0], ['Martabak Mini', 'Camilan', 15000, 2],
]
const CITIES: [name: string, region: string, taste: [number, number, number]][] = [
  ['Jakarta', 'Jawa', [9, 3, 2]], ['Bandung', 'Jawa', [6, 2, 5]], ['Surabaya', 'Jawa', [3, 8, 2]],
  ['Yogyakarta', 'Jawa', [2, 5, 5]], ['Semarang', 'Jawa', [1, 5, 3]], ['Medan', 'Sumatra', [2, 6, 1]],
  ['Palembang', 'Sumatra', [1, 4, 2]], ['Denpasar', 'Bali', [6, 1, 1]], ['Makassar', 'Sulawesi', [1, 4, 3]],
]
const CHANNELS: [name: string, taste: [number, number, number]][] = [
  ['Gerai', [4, 5, 3]], ['GoFood', [4, 3, 1]], ['GrabFood', [3, 2, 1]], ['Marketplace', [1, 0.3, 4]],
]

/** Menu baru, dengan hari pertama dijual dalam tahun itu. */
const LAUNCHED: Record<string, number> = { 'Matcha Latte': 180, 'Rice Bowl': 220, Cookies: 150, 'Martabak Mini': 120 }

export function sampleTable(rowCount = 2400): RawTable {
  let seed = 20250101
  const random = () => {
    seed = (seed + 0x6d2b79f5) | 0
    let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296
  }
  const pick = <T>(items: T[], weight: (item: T) => number): T => {
    let at = random() * items.reduce((sum, item) => sum + weight(item), 0)
    return items.find((item) => (at -= weight(item)) < 0) ?? items[items.length - 1]
  }
  const start = Date.UTC(2025, 0, 1)
  const rows = Array.from({ length: rowCount }, () => {
    const [product, category, price, taste] = pick(PRODUCTS, ([, , p]) => 40000 / p)
    const [city, region] = pick(CITIES, (c) => c[2][taste])
    const [channel] = pick(CHANNELS, (c) => c[1][taste])
    // Condong ke akhir periode supaya ada tren naik.
    const first = LAUNCHED[product] ?? 0
    const day = first + Math.floor(random() ** 0.8 * (365 - first))
    const quantity = 1 + Math.floor(random() * 12)
    const date = new Date(start + day * 86_400_000).toISOString().slice(0, 10)
    return [date, product, category, city, region, channel, quantity, quantity * price]
  })
  rows.sort((a, b) => String(a[0]).localeCompare(String(b[0])))
  return { headers: ['Tanggal', 'Produk', 'Kategori', 'Kota', 'Wilayah', 'Channel', 'Jumlah', 'Penjualan'], rows }
}
