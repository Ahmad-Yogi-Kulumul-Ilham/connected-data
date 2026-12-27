import { useState } from 'react'
import { formatCompact, formatMonth, formatNumber } from '../lib/format'
import type { MonthPoint } from '../lib/measure'
import { useSize } from '../lib/useSize'
import '../styles/charts.css'

interface Props {
  points: MonthPoint[]
  label: string
  /** Samakan skala antar grafik yang dibandingkan. */
  domain?: [number, number]
  height?: number
}

const PAD = { top: 10, right: 8, bottom: 20, left: 8 }

export function Trend({ points, label, domain, height = 96 }: Props) {
  const [ref, { width }] = useSize<HTMLDivElement>()
  const [hover, setHover] = useState<number | null>(null)
  if (points.length < 2) return <p className="muted small">Tren butuh data minimal dua bulan.</p>

  const amounts = points.map((p) => p.amount)
  const low = Math.min(0, domain?.[0] ?? Math.min(...amounts))
  const high = Math.max(domain?.[1] ?? Math.max(...amounts), low + 1e-9)
  const x = (i: number) => PAD.left + (i / (points.length - 1)) * Math.max(0, width - PAD.left - PAD.right)
  const y = (v: number) => PAD.top + (1 - (v - low) / (high - low)) * (height - PAD.top - PAD.bottom)
  const line = points.map((p, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)},${y(p.amount).toFixed(1)}`).join('')
  const at = hover !== null && hover < points.length ? hover : null
  const last = points.length - 1

  const move = (step: number) => setHover(Math.min(last, Math.max(0, (at ?? last) + step)))

  return (
    <div className="trend" ref={ref} style={{ height }}>
      {width > 0 && (
        <svg
          width={width}
          height={height}
          role="img"
          tabIndex={0}
          aria-label={`${label} per bulan, ${formatMonth(points[0].month)} sampai ${formatMonth(points[last].month)}. Terakhir ${formatNumber(points[last].amount)}.`}
          onPointerMove={(event) => {
            const left = event.currentTarget.getBoundingClientRect().left
            const ratio = (event.clientX - left - PAD.left) / Math.max(1, width - PAD.left - PAD.right)
            setHover(Math.min(last, Math.max(0, Math.round(ratio * last))))
          }}
          onPointerLeave={() => setHover(null)}
          onBlur={() => setHover(null)}
          onKeyDown={(event) => {
            if (event.key === 'ArrowLeft') move(-1)
            else if (event.key === 'ArrowRight') move(1)
            else return
            event.preventDefault()
          }}
        >
          <line className="axis" x1={PAD.left} x2={width - PAD.right} y1={y(0)} y2={y(0)} />
          <path className="trend-area" d={`${line}L${x(last)},${y(0)}L${x(0)},${y(0)}Z`} />
          <path className="trend-line" d={line} />
          {at !== null && <line className="axis" x1={x(at)} x2={x(at)} y1={PAD.top} y2={height - PAD.bottom} />}
          <circle className="trend-dot" cx={x(at ?? last)} cy={y(points[at ?? last].amount)} r={4} />
          <text className="tick" x={PAD.left} y={height - 5}>
            {formatMonth(points[0].month)}
          </text>
          <text className="tick" x={width - PAD.right} y={height - 5} textAnchor="end">
            {formatMonth(points[last].month)}
          </text>
        </svg>
      )}
      {at !== null && (
        <div
          className="tooltip"
          style={x(at) > width / 2 ? { right: width - x(at) + 10, top: 0 } : { left: x(at) + 10, top: 0 }}
        >
          <strong>{formatCompact(points[at].amount)}</strong> <span>{formatMonth(points[at].month)}</span>
        </div>
      )}
    </div>
  )
}
