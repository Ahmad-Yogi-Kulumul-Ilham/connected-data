import { useState } from 'react'
import { Upload } from './components/Upload'
import { Workspace } from './components/Workspace'
import { parseFile, type Sheet } from './lib/parse'
import { sampleTable } from './lib/sample'

interface Source {
  id: number
  fileName: string
  sheets: Sheet[]
}

export function App() {
  const [source, setSource] = useState<Source | null>(null)
  const [sheet, setSheet] = useState(0)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const open = (fileName: string, sheets: Sheet[]) => {
    setSource({ id: Date.now(), fileName, sheets })
    setSheet(0)
    setError(null)
  }

  const load = async (file: File) => {
    setBusy(true)
    setError(null)
    try {
      open(file.name, await parseFile(file))
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'File tidak bisa dibaca.')
    } finally {
      setBusy(false)
    }
  }

  if (!source) {
    return (
      <Upload
        busy={busy}
        error={error}
        onFile={load}
        onSample={() => open('Data contoh (karangan)', [{ name: 'Penjualan', table: sampleTable() }])}
      />
    )
  }
  return (
    <Workspace
      key={`${source.id}-${sheet}`}
      fileName={source.fileName}
      raw={source.sheets[sheet].table}
      sheets={source.sheets.map((s) => s.name)}
      sheet={sheet}
      onSheet={setSheet}
      onClose={() => setSource(null)}
    />
  )
}
