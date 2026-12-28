import fontUrl from '@fontsource-variable/plus-jakarta-sans/files/plus-jakarta-sans-latin-wght-normal.woff2?url'

/** Sama dengan nama font di `--font-body`. */
const FONT = 'Plus Jakarta Sans Variable'

export interface LegendItem {
  text: string
  /** Warna titik di depan teks. */
  dot?: string
  /** Skala warna di belakang teks. */
  ramp?: { from: string; to: string }
}

interface GraphImage {
  svg: SVGSVGElement
  title: string
  subtitle: string
  legend: LegendItem[]
}

/** Gambar SVG tidak membawa stylesheet halaman, jadi gaya ini disalin ke tiap elemen. */
const STYLES = [
  'fill', 'stroke', 'stroke-width', 'stroke-linejoin', 'paint-order', 'text-anchor', 'font-family', 'font-size',
  'font-weight', 'word-spacing', 'stroke-linecap',
]
const SHAPES = 'rect, line, circle, text'
const PADDING = 16
const HEADER = 64
const LEGEND_LINE = 22
const RAMP = 72
const RAMP_STEPS = 8
/** Karakter kontrol dari isi file membuat SVG gagal dibaca. */
const CONTROL = /[\u0000-\u0008\u000b\u000c\u000e-\u001f]/g

export const rampColor = (ratio: number) =>
  `color-mix(in oklab, var(--seq-high) ${Math.round(ratio * 100)}%, var(--seq-low))`

/** SVG yang dijadikan gambar tidak bisa memakai font halaman, jadi fontnya ikut ditanam. */
async function fontFace(): Promise<string> {
  try {
    const response = await fetch(fontUrl)
    if (!response.ok) return ''
    const bytes = new Uint8Array(await response.arrayBuffer())
    let binary = ''
    for (const byte of bytes) binary += String.fromCharCode(byte)
    const source = `url(data:font/woff2;base64,${btoa(binary)}) format('woff2')`
    return `@font-face { font-family: '${FONT}'; font-weight: 200 800; src: ${source}; }`
  } catch {
    // Gambarnya tetap bisa dibuat dengan font bawaan perangkat.
    return ''
  }
}

function standalone(svg: SVGSVGElement, width: number, height: number, font: string): string {
  const copy = svg.cloneNode(true) as SVGSVGElement
  const originals = svg.querySelectorAll(SHAPES)
  copy.querySelectorAll<SVGElement>(SHAPES).forEach((element, i) => {
    const style = getComputedStyle(originals[i])
    for (const name of STYLES) element.style.setProperty(name, style.getPropertyValue(name))
  })
  const style = document.createElementNS('http://www.w3.org/2000/svg', 'style')
  style.textContent = font
  copy.prepend(style)
  copy.setAttribute('width', String(width))
  copy.setAttribute('height', String(height))
  return new XMLSerializer().serializeToString(copy).replace(CONTROL, '')
}

/** Ubah warna seperti `var(--ink)` jadi nilai yang dikenali canvas. */
function resolveColors<T>(use: (color: (css: string) => string) => T): T {
  const probe = document.createElement('span')
  document.body.append(probe)
  try {
    return use((css) => {
      probe.style.color = css
      return getComputedStyle(probe).color
    })
  } finally {
    probe.remove()
  }
}

function truncate(context: CanvasRenderingContext2D, text: string, width: number): string {
  if (context.measureText(text).width <= width) return text
  let end = text.length
  while (end > 0 && context.measureText(`${text.slice(0, end)}…`).width > width) end--
  return `${text.slice(0, end)}…`
}

function legendWidth(context: CanvasRenderingContext2D, { text, dot, ramp }: LegendItem): number {
  const width = (value: string) => context.measureText(value).width
  return width(text) + (dot ? 16 : 0) + (ramp ? width(ramp.from) + width(ramp.to) + RAMP + 18 : 0)
}

/** Susun keterangan jadi beberapa baris kalau gambarnya sempit. */
export function wrap<T>(items: T[], widthOf: (item: T) => number, available: number, gap: number): T[][] {
  const lines: T[][] = []
  let used = Infinity
  for (const item of items) {
    const width = widthOf(item)
    if (used + gap + width > available) {
      lines.push([])
      used = -gap
    }
    lines[lines.length - 1].push(item)
    used += gap + width
  }
  return lines
}

/** Graf seperti yang terlihat di layar, ditambah judul dan keterangan warnanya. */
export async function graphImage({ svg, title, subtitle, legend }: GraphImage): Promise<Blob> {
  const { width, height } = svg.getBoundingClientRect()
  const image = new Image()
  image.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(standalone(svg, width, height, await fontFace()))}`
  await image.decode()

  const canvas = document.createElement('canvas')
  const context = canvas.getContext('2d')
  if (!context) throw new Error('Browser ini tidak bisa membuat gambar.')
  const family = getComputedStyle(document.body).fontFamily
  const small = `12px ${family}`
  context.font = small
  const lines = wrap(legend, (item) => legendWidth(context, item), width - PADDING * 2, 18)
  const total = HEADER + height + lines.length * LEGEND_LINE + PADDING
  const scale = Math.max(2, devicePixelRatio)
  canvas.width = Math.round(width * scale)
  canvas.height = Math.round(total * scale)
  context.scale(scale, scale)

  resolveColors((color) => {
    const [ink, muted] = [color('var(--ink)'), color('var(--ink-2)')]
    context.fillStyle = color('var(--page)')
    context.fillRect(0, 0, width, total)
    context.drawImage(image, 0, HEADER, width, height)

    context.fillStyle = ink
    context.font = `600 18px ${family}`
    context.fillText(truncate(context, title, width - PADDING * 2), PADDING, 30)
    context.fillStyle = muted
    context.font = small
    context.fillText(truncate(context, subtitle, width - PADDING * 2), PADDING, 50)

    lines.forEach((items, line) => {
      let x = PADDING
      const y = HEADER + height + line * LEGEND_LINE + 14
      const write = (text: string) => {
        context.fillStyle = muted
        context.fillText(text, x, y)
        x += context.measureText(text).width
      }
      for (const { text, dot, ramp } of items) {
        if (dot) {
          context.fillStyle = color(dot)
          context.beginPath()
          context.arc(x + 5, y - 4, 5, 0, Math.PI * 2)
          context.fill()
          x += 16
        }
        write(text)
        if (ramp) {
          x += 6
          write(ramp.from)
          x += 6
          const gradient = context.createLinearGradient(x, 0, x + RAMP, 0)
          for (let i = 0; i <= RAMP_STEPS; i++) gradient.addColorStop(i / RAMP_STEPS, color(rampColor(i / RAMP_STEPS)))
          context.fillStyle = gradient
          context.beginPath()
          context.roundRect(x, y - 8, RAMP, 8, 4)
          context.fill()
          x += RAMP + 6
          write(ramp.to)
        }
        x += 18
      }
    })
  })

  return new Promise((resolve, reject) =>
    canvas.toBlob((blob) => (blob ? resolve(blob) : reject(new Error('Gambar gagal dibuat. Coba lagi.'))), 'image/png'),
  )
}
