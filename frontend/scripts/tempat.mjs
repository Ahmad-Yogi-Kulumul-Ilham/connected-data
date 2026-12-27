// Membuat backend/data/tempat.csv dari GeoNames (CC BY 4.0) dan Natural Earth (domain publik).
//
// Unduh ID.zip, cities15000.zip, dan countryInfo.txt dari https://download.geonames.org/export/dump/,
// ekstrak ke satu folder, lalu jalankan dari folder frontend:
//   node scripts/tempat.mjs FOLDER
//
// Urutan baris menentukan prioritas kalau ada nama yang sama: kota, provinsi, kabupaten, pulau, lalu luar negeri.
import { geoArea, geoCentroid } from 'd3-geo'
import fs from 'node:fs'
import { createRequire } from 'node:module'
import path from 'node:path'
import { feature } from 'topojson-client'

const folder = process.argv[2]
const require = createRequire(import.meta.url)
const rows = (file) => fs.readFileSync(path.join(folder, file), 'utf8').split('\n').filter((l) => l && !l.startsWith('#')).map((l) => l.split('\t'))
const place = (r) => ({ id: r[0], name: r[1], other: r[3].split(','), lat: +r[4], lon: +r[5], code: r[7], country: r[8], admin: r[10], people: +r[14] })

const local = rows('ID.txt').filter((r) => /^(ADM[12]|PPLA2?|PPLC)$/.test(r[7])).map(place)
const cities = rows('cities15000.txt').map(place).sort((a, b) => b.people - a.people)
const seen = new Set()
const lines = []
const add = (kind, name, { lat, lon }) => {
  const id = `${kind === 'kabupaten'}|${name.toLowerCase()}`
  if (!name || name.includes(',') || seen.has(id)) return
  seen.add(id)
  lines.push(`${kind},${name},${lat.toFixed(3)},${lon.toFixed(3)}`)
}

const PROVINCES = {
  '01': 'Aceh|NAD|Nanggroe Aceh Darussalam', '02': 'Bali', '03': 'Bengkulu', '04': 'DKI Jakarta|DKI|Jakarta|Daerah Khusus Jakarta',
  '05': 'Jambi', '07': 'Jawa Tengah|Jateng|Central Java', '08': 'Jawa Timur|Jatim|East Java',
  '10': 'DI Yogyakarta|DIY|Daerah Istimewa Yogyakarta', '11': 'Kalimantan Barat|Kalbar|West Kalimantan',
  '12': 'Kalimantan Selatan|Kalsel|South Kalimantan', '13': 'Kalimantan Tengah|Kalteng|Central Kalimantan',
  '14': 'Kalimantan Timur|Kaltim|East Kalimantan', '15': 'Lampung', '17': 'Nusa Tenggara Barat|NTB|West Nusa Tenggara',
  '18': 'Nusa Tenggara Timur|NTT|East Nusa Tenggara', '21': 'Sulawesi Tengah|Sulteng|Central Sulawesi',
  '22': 'Sulawesi Tenggara|Sultra|Southeast Sulawesi', '24': 'Sumatra Barat|Sumbar|West Sumatra',
  '26': 'Sumatra Utara|Sumut|North Sumatra', '28': 'Maluku', '29': 'Maluku Utara|Malut|North Maluku',
  '30': 'Jawa Barat|Jabar|West Java', '31': 'Sulawesi Utara|Sulut|North Sulawesi', '32': 'Sumatra Selatan|Sumsel|South Sumatra',
  '33': 'Banten', '34': 'Gorontalo', '35': 'Kepulauan Bangka Belitung|Bangka Belitung|Babel', '36': 'Papua', '37': 'Riau',
  '38': 'Sulawesi Selatan|Sulsel|South Sulawesi', '39': 'Papua Barat|Pabar|West Papua', '40': 'Kepulauan Riau|Kepri|Riau Islands',
  '41': 'Sulawesi Barat|Sulbar|West Sulawesi', '42': 'Kalimantan Utara|Kaltara|North Kalimantan',
}
const PROVINCES_NEW = ['Papua Selatan', 'Papua Tengah', 'Papua Pegunungan', 'Papua Barat Daya']
const CITY_ALIASES = {
  Surakarta: 'Solo', Yogyakarta: 'Yogya', Makassar: 'Ujung Pandang', Surabaya: 'Sby', Jakarta: 'Jkt', Bandung: 'Bdg',
  'Jakarta Selatan': 'Jaksel', 'Jakarta Barat': 'Jakbar', 'Jakarta Timur': 'Jaktim', 'Jakarta Utara': 'Jakut',
  'Jakarta Pusat': 'Jakpus', 'Tangerang Selatan': 'Tangsel',
}
/** Titik tengah kira-kira; diperiksa supaya jatuh di wilayah Indonesia. */
const ISLANDS = {
  'Jawa|Java|Pulau Jawa': [-7.3, 110], 'Sumatra|Pulau Sumatra': [-0.6, 101.8], 'Kalimantan|Borneo': [-1, 114],
  'Sulawesi|Celebes': [-1.9, 120.3], 'Nusa Tenggara': [-8.65, 121.1], 'Bali dan Nusa Tenggara|Bali Nusra|Balinusra': [-8.65, 117.5],
  'Kepulauan Maluku': [-3.1, 129.5], 'Maluku dan Papua': [-4, 137], 'Papua dan Maluku': [-4, 137],
  Lombok: [-8.6, 116.3], Sumbawa: [-8.7, 118], Sumba: [-9.7, 120], Flores: [-8.65, 121.1], Timor: [-9.8, 124.3],
  Madura: [-7.05, 113.4], Nias: [1.1, 97.6], Bangka: [-2.2, 106], Belitung: [-2.85, 107.95], Halmahera: [0.8, 127.9], Seram: [-3.1, 129.5],
}

const strip = (name) => name.replace(/^(Kota Administrasi|Kotamadya|Kota|Kabupaten Administrasi|Kabupaten|Kab\.?)\s+/i, '')
const admin2 = local.filter((p) => p.code === 'ADM2').map((p) => {
  const names = [p.name, ...p.other]
  const official = names.find((n) => /^(Kota|Kotamadya)\s/i.test(n)) && !/^Kabupaten|Regency$/i.test(p.name) ? 'kota' : 'kabupaten'
  const indonesian = names.find((n) => (official === 'kota' ? /^(Kota|Kotamadya)\s[\x20-\x7e]+$/i : /^Kab(upaten|\.)\s[\x20-\x7e]+$/i).test(n)) ?? p.name
  return { ...p, kind: official, name: strip(indonesian) }
})
// Pusat kotanya lebih tepat daripada titik tengah wilayah administrasinya.
const centers = new Map(local.filter((p) => /^PPL/.test(p.code)).map((p) => [strip(p.name).toLowerCase(), p]))
const city = (p, name) => {
  const at = centers.get(name.toLowerCase()) ?? p
  add('kota', name, at)
  if (CITY_ALIASES[name]) add('kota', CITY_ALIASES[name], at)
}
for (const p of local.filter((p) => /^PPL[AC]$/.test(p.code))) city(p, strip(p.name))
for (const p of admin2.filter((p) => p.kind === 'kota')) city(p, p.name)
for (const p of local.filter((p) => p.code === 'PPLA2')) city(p, strip(p.name))

const provinces = local.filter((p) => p.code === 'ADM1')
for (const [code, names] of Object.entries(PROVINCES)) {
  const at = provinces.find((p) => p.admin === code)
  if (!at) throw new Error(`provinsi ${code} tidak ditemukan`)
  if (!names.split('|').some((n) => [at.name, ...at.other].some((o) => o.toLowerCase().replace('sumatera', 'sumatra').includes(n.toLowerCase())))) throw new Error(`${code}: ${at.name} bukan ${names}`)
  for (const name of names.split('|')) add('provinsi', name, at)
}
for (const name of PROVINCES_NEW) {
  const at = provinces.find((p) => p.other.includes(name))
  if (!at) throw new Error(`provinsi ${name} tidak ditemukan`)
  add('provinsi', name, at)
}
for (const p of admin2.filter((p) => p.kind === 'kabupaten')) add('kabupaten', p.name, p)
for (const [names, [lat, lon]] of Object.entries(ISLANDS)) for (const name of names.split('|')) add('pulau', name, { lat, lon })
for (const p of cities.filter((p) => p.country === 'ID')) add('kota', p.name, p)

const atlas = require('world-atlas/countries-50m.json')
const shapes = new Map(feature(atlas, atlas.objects.countries).features.map((f) => [f.id, f]))
const inIndonesian = new Intl.DisplayNames('id', { type: 'region' })
for (const r of rows('countryInfo.txt')) {
  const shape = shapes.get(r[2].padStart(3, '0'))
  if (!shape) continue
  const { type, coordinates } = shape.geometry
  const parts = (type === 'Polygon' ? [coordinates] : coordinates).map((c) => ({ type: 'Polygon', coordinates: c }))
  const [lon, lat] = geoCentroid(parts.sort((a, b) => geoArea(b) - geoArea(a))[0])
  for (const name of [inIndonesian.of(r[0]), r[4]]) add('negara', name, { lat, lon })
}
for (const p of cities.filter((p) => p.country !== 'ID' && p.people >= 500_000)) add('dunia', p.name, p)

const target = path.join(import.meta.dirname, '../../backend/data/tempat.csv')
fs.mkdirSync(path.dirname(target), { recursive: true })
fs.writeFileSync(target, `jenis,nama,lat,lon\n${lines.join('\n')}\n`)
console.log(`${lines.length} nama tempat`)
