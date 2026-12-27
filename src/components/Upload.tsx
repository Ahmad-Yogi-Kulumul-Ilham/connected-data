import { useRef, useState, type DragEvent } from 'react'
import '../styles/upload.css'

interface Props {
  busy: boolean
  error: string | null
  onFile: (file: File) => void
  onSample: () => void
}

export function Upload({ busy, error, onFile, onSample }: Props) {
  const input = useRef<HTMLInputElement>(null)
  const [over, setOver] = useState(false)

  const drop = (event: DragEvent) => {
    event.preventDefault()
    setOver(false)
    const file = event.dataTransfer.files[0]
    if (file && !busy) onFile(file)
  }

  return (
    <main className="upload">
      <div>
        <h1>Connected Data</h1>
        <p className="upload-lead">
          Upload Excel atau CSV, lalu lihat produk, lokasi, dan data lain yang saling terhubung.
        </p>
      </div>
      <div
        className={`dropzone${over ? ' over' : ''}`}
        onDragOver={(event) => {
          event.preventDefault()
          setOver(true)
        }}
        onDragLeave={() => setOver(false)}
        onDrop={drop}
      >
        <input
          ref={input}
          type="file"
          accept=".xlsx,.xls,.xlsm,.xlsb,.csv,.tsv,.txt"
          className="visually-hidden"
          tabIndex={-1}
          aria-label="Pilih file data"
          onChange={(event) => {
            const file = event.target.files?.[0]
            event.target.value = ''
            if (file) onFile(file)
          }}
        />
        <button className="button primary" disabled={busy} onClick={() => input.current?.click()}>
          {busy ? 'Membaca file…' : 'Pilih file'}
        </button>
        <p className="muted">atau tarik file .xlsx, .xls, atau .csv ke sini</p>
        <p className="muted small">File diproses di browser ini saja, tidak dikirim ke server.</p>
      </div>
      {error && (
        <p className="upload-error" role="alert">
          {error}
        </p>
      )}
      <p>
        Belum punya file?{' '}
        <button className="link" disabled={busy} onClick={onSample}>
          Coba data contoh
        </button>
      </p>
    </main>
  )
}
