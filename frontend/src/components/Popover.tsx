import { useEffect, useLayoutEffect, useRef, useState, type ReactNode } from 'react'
import '../styles/popover.css'

interface Props {
  label: ReactNode
  active?: boolean
  children: (close: () => void) => ReactNode
}

export function Popover({ label, active = false, children }: Props) {
  const [open, setOpen] = useState(false)
  const root = useRef<HTMLDivElement>(null)
  const panel = useRef<HTMLDivElement>(null)
  const trigger = useRef<HTMLButtonElement>(null)

  useEffect(() => {
    if (!open) return
    const onPointer = (event: PointerEvent) => {
      if (!root.current?.contains(event.target as Node)) setOpen(false)
    }
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== 'Escape') return
      setOpen(false)
      trigger.current?.focus()
    }
    document.addEventListener('pointerdown', onPointer)
    document.addEventListener('keydown', onKey)
    return () => {
      document.removeEventListener('pointerdown', onPointer)
      document.removeEventListener('keydown', onKey)
    }
  }, [open])

  // Geser ke kiri kalau panel keluar dari tepi kanan layar.
  useLayoutEffect(() => {
    if (!open || !panel.current) return
    const overflow = panel.current.getBoundingClientRect().right - document.documentElement.clientWidth + 12
    if (overflow > 0) panel.current.style.left = `${-overflow}px`
  }, [open])

  return (
    <div className="popover" ref={root}>
      <button
        ref={trigger}
        className={`button${active ? ' active' : ''}`}
        aria-expanded={open}
        onClick={() => setOpen(!open)}
      >
        {label}
        <span aria-hidden className="caret" />
      </button>
      {open && (
        <div className="popover-panel" ref={panel}>
          {children(() => setOpen(false))}
        </div>
      )}
    </div>
  )
}
