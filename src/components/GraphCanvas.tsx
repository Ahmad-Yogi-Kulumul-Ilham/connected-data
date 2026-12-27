import { select } from 'd3-selection'
import { zoom, zoomIdentity, type ZoomBehavior } from 'd3-zoom'
import { useEffect, useMemo, useRef, useState, type PointerEvent } from 'react'
import { formatNumber } from '../lib/format'
import { neighbours, type Graph, type GraphNode } from '../lib/graph'
import { layout, type Placed, type Point } from '../lib/layout'
import { useSize } from '../lib/useSize'

const LABELLED = 30
const LABELLED_NARROW = 12

interface Props {
  graph: Graph
  colorOf: (node: GraphNode) => string
  measureLabel: string
  selected: string | null
  hovered: string | null
  onSelect: (id: string | null) => void
  onHover: (id: string | null) => void
}

const shorten = (text: string) => (text.length > 24 ? `${text.slice(0, 23)}…` : text)

export function GraphCanvas({ graph, colorOf, measureLabel, selected, hovered, onSelect, onHover }: Props) {
  const [box, size] = useSize<HTMLDivElement>()
  const svg = useRef<SVGSVGElement>(null)
  const behavior = useRef<ZoomBehavior<SVGSVGElement, unknown> | null>(null)
  const [transform, setTransform] = useState(zoomIdentity)
  const settled = useRef<ReadonlyMap<string, Point>>(new Map())
  const drag = useRef<{ id: string; x: number; y: number; from: Point; moved: boolean } | null>(null)

  const placed = useMemo(() => layout(graph, settled.current), [graph])
  const [moved, setMoved] = useState<{ base: typeof placed; points: Map<string, Point> }>({ base: placed, points: new Map() })
  const moves = moved.base === placed ? moved.points : null
  const place = (id: string): Placed => ({ ...placed.get(id)!, ...moves?.get(id) })

  useEffect(() => {
    settled.current = placed
  }, [placed])

  useEffect(() => {
    if (!svg.current) return
    const z = zoom<SVGSVGElement, unknown>()
      .scaleExtent([0.2, 5])
      .filter((event: Event & { button?: number }) => {
        const onNode = (event.target as Element).closest('.node') !== null
        return !event.button && (event.type === 'wheel' || !onNode)
      })
      .on('zoom', (event) => setTransform(event.transform))
    behavior.current = z
    const selection = select(svg.current).call(z).on('dblclick.zoom', null)
    return () => void selection.on('.zoom', null)
  }, [])

  const fit = () => {
    if (!svg.current || !behavior.current || !size.width || !placed.size) return
    let [left, right, top, bottom] = [Infinity, -Infinity, Infinity, -Infinity]
    for (const { x, y, r } of placed.values()) {
      left = Math.min(left, x - r - 40)
      right = Math.max(right, x + r + 40)
      top = Math.min(top, y - r - 16)
      bottom = Math.max(bottom, y + r + 28)
    }
    const k = Math.min(1.6, size.width / (right - left), size.height / (bottom - top))
    const next = zoomIdentity
      .translate(size.width / 2, size.height / 2)
      .scale(k)
      .translate(-(left + right) / 2, -(top + bottom) / 2)
    behavior.current.transform(select(svg.current), next)
  }
  // Paskan ulang hanya saat graf atau ukuran layar berubah, bukan tiap digeser.
  useEffect(fit, [placed, size.width, size.height])

  const scaleBy = (factor: number) => {
    if (svg.current) behavior.current?.scaleBy(select(svg.current), factor)
  }

  const focus = hovered ?? selected
  const related = useMemo(
    () => (focus ? new Set([focus, ...neighbours(graph, focus).map((n) => n.id)]) : null),
    [graph, focus],
  )
  const narrow = size.width < 600
  const labelled = useMemo(
    () => new Set([...graph.nodes].sort((a, b) => b.amount - a.amount).slice(0, narrow ? LABELLED_NARROW : LABELLED).map((n) => n.id)),
    [graph, narrow],
  )

  const startDrag = (event: PointerEvent<SVGGElement>, id: string) => {
    if (event.button) return
    event.currentTarget.setPointerCapture(event.pointerId)
    drag.current = { id, x: event.clientX, y: event.clientY, from: place(id), moved: false }
  }
  const moveDrag = (event: PointerEvent<SVGGElement>) => {
    const current = drag.current
    if (!current) return
    const dx = event.clientX - current.x
    const dy = event.clientY - current.y
    if (!current.moved && Math.hypot(dx, dy) < 4) return
    const next = new Map(moves ?? [])
    next.set(current.id, { x: current.from.x + dx / transform.k, y: current.from.y + dy / transform.k })
    setMoved({ base: placed, points: next })
    current.moved = true
  }

  return (
    <div className="canvas" ref={box}>
      <svg ref={svg} aria-label={`Graf berisi ${graph.nodes.length} titik dan ${graph.edges.length} hubungan`}>
        <rect className="canvas-hit" width="100%" height="100%" onClick={() => onSelect(null)} />
        <g transform={transform.toString()}>
          {graph.edges.map((edge) => {
            const [a, b] = [place(edge.source), place(edge.target)]
            const on = focus === edge.source || focus === edge.target
            return (
              <line
                key={`${edge.source}\u0001${edge.target}`}
                className={`edge${on ? ' on' : ''}`}
                x1={a.x}
                y1={a.y}
                x2={b.x}
                y2={b.y}
                strokeWidth={0.75 + edge.strength * 3}
                opacity={related && !on ? 0.12 : 0.35 + edge.strength * 0.6}
              />
            )
          })}
          {graph.nodes.map((node) => {
            const { x, y, r } = place(node.id)
            const faded = related !== null && !related.has(node.id)
            return (
              <g
                key={node.id}
                className={`node${node.id === selected ? ' selected' : ''}`}
                transform={`translate(${x},${y})`}
                opacity={faded ? 0.2 : 1}
                role="button"
                tabIndex={0}
                aria-pressed={node.id === selected}
                aria-label={`${node.column}: ${node.value}, ${measureLabel} ${formatNumber(node.amount)}`}
                onPointerDown={(event) => startDrag(event, node.id)}
                onPointerMove={moveDrag}
                onPointerEnter={() => onHover(node.id)}
                onPointerLeave={() => onHover(null)}
                onFocus={() => onHover(node.id)}
                onBlur={() => onHover(null)}
                onClick={() => {
                  if (!drag.current?.moved) onSelect(node.id)
                  drag.current = null
                }}
                onPointerCancel={() => (drag.current = null)}
                onKeyDown={(event) => {
                  if (event.key !== 'Enter' && event.key !== ' ') return
                  event.preventDefault()
                  onSelect(node.id)
                }}
              >
                <circle className="node-hit" r={Math.max(r + 4, 14)} />
                <circle className="node-mark" r={r} style={{ fill: colorOf(node) }} />
              </g>
            )
          })}
          {graph.nodes.map((node) => {
            const show = related ? related.has(node.id) : labelled.has(node.id)
            if (!show) return null
            const { x, y, r } = place(node.id)
            return (
              <text key={node.id} className="node-label" x={x} y={y + r + 13 / transform.k} style={{ fontSize: 12 / transform.k, strokeWidth: 3 / transform.k }}>
                {shorten(node.value)}
              </text>
            )
          })}
        </g>
      </svg>
      <div className="canvas-tools">
        <button className="button" aria-label="Perbesar" onClick={() => scaleBy(1.3)}>
          +
        </button>
        <button className="button" aria-label="Perkecil" onClick={() => scaleBy(1 / 1.3)}>
          −
        </button>
        <button className="button" onClick={fit}>
          Paskan
        </button>
      </div>
    </div>
  )
}
