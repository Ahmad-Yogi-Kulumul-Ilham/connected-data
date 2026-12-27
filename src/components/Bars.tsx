import { formatCompact, formatNumber } from '../lib/format'
import '../styles/charts.css'

export interface Bar {
  key: string
  name: string
  amount: number
}

/** Batang mendatar dengan satu warna; panjangnya relatif ke nilai terbesar. */
export function Bars({ items }: { items: Bar[] }) {
  const max = items.reduce((m, item) => Math.max(m, item.amount), 0)
  return (
    <ul className="bars">
      {items.map((item) => (
        <li key={item.key} title={`${item.name}: ${formatNumber(item.amount)}`}>
          <span className="truncate">{item.name}</span>
          <span className="bar-value">{formatCompact(item.amount)}</span>
          <span className="bar-track">
            <span style={{ width: `${max > 0 ? (Math.max(0, item.amount) / max) * 100 : 0}%` }} />
          </span>
        </li>
      ))}
    </ul>
  )
}
