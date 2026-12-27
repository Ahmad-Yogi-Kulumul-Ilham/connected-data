import type { PeriodPair } from './periods'
import type {
  ColumnType, Cell, Compared, Dataset, Filters, Graph, GraphRequest, Measure, PeriodReport, Places, RowsRequest, Segment,
  Summary, Upload,
} from './types'

const OFFLINE = 'Server tidak bisa dihubungi. Pastikan backend sudah jalan, lalu coba lagi.'

async function request(path: string, init: RequestInit = {}): Promise<Response> {
  let response: Response
  try {
    response = await fetch(`/api${path}`, init)
  } catch (cause) {
    if (init.signal?.aborted) throw cause
    throw new Error(OFFLINE)
  }
  if (response.ok) return response
  const body = (await response.json().catch(() => null)) as { error?: string } | null
  throw new Error(body?.error ?? OFFLINE)
}

function json(method: string, body: unknown, signal?: AbortSignal): RequestInit {
  return { method, body: JSON.stringify(body), headers: { 'Content-Type': 'application/json' }, signal }
}

const read = async <T>(path: string, init?: RequestInit) => (await (await request(path, init)).json()) as T

export const api = {
  uploads: () => read<Upload[]>('/uploads'),
  upload(file: File) {
    const body = new FormData()
    body.append('file', file)
    return read<Upload>('/uploads', { method: 'POST', body })
  },
  uploadSample: () => read<Upload>('/uploads/sample', { method: 'POST' }),
  mergeUploads: (name: string, datasets: number[]) =>
    read<Upload>('/uploads/merge', json('POST', { name, datasets })),
  removeUpload: (id: number) => request(`/uploads/${id}`, { method: 'DELETE' }),

  dataset: (id: number) => read<Dataset>(`/datasets/${id}`),
  setColumnType: (id: number, index: number, type: ColumnType) =>
    read<Dataset>(`/datasets/${id}/columns/${index}`, json('PUT', { type })),

  values: (id: number, body: { column: string; filters: Filters }, signal?: AbortSignal) =>
    read<{ value: string; count: number }[]>(`/datasets/${id}/values`, json('POST', body, signal)),
  graph: (id: number, body: GraphRequest, signal?: AbortSignal) =>
    read<Graph>(`/datasets/${id}/graph`, json('POST', body, signal)),
  summary: (
    id: number,
    body: { filters: Filters; measure: Measure; item: { column: string; value: string } | null },
    signal?: AbortSignal,
  ) => read<Summary>(`/datasets/${id}/summary`, json('POST', body, signal)),
  compare: (id: number, body: { measure: Measure; top: string | null }, signal?: AbortSignal) =>
    read<Compared[]>(`/datasets/${id}/compare`, json('POST', body, signal)),
  places: (
    id: number,
    body: { filters: Filters; measure: Measure; column: string | null },
    signal?: AbortSignal,
  ) => read<Places | null>(`/datasets/${id}/places`, json('POST', body, signal)),
  periods: (
    id: number,
    body: { filters: Filters; measure: Measure; dimension: string | null } & PeriodPair,
    signal?: AbortSignal,
  ) => read<PeriodReport>(`/datasets/${id}/periods`, json('POST', body, signal)),
  rows: (id: number, body: RowsRequest, signal?: AbortSignal) =>
    read<{ total: number; rows: Cell[][] }>(`/datasets/${id}/rows`, json('POST', body, signal)),
  download: async (id: number, format: 'xlsx' | 'csv', body: RowsRequest) =>
    (await request(`/datasets/${id}/${format}`, json('POST', body))).blob(),

  segments: (id: number) => read<Segment[]>(`/datasets/${id}/segments`),
  addSegment: (id: number, body: { name: string; filters: Filters }) =>
    read<Segment[]>(`/datasets/${id}/segments`, json('POST', body)),
  splitSegments: (id: number, body: { column: string; filters: Filters; measure: Measure }) =>
    read<Segment[]>(`/datasets/${id}/segments/split`, json('POST', body)),
  renameSegment: (id: number, name: string) => request(`/segments/${id}`, json('PUT', { name })),
  removeSegment: (id: number) => request(`/segments/${id}`, { method: 'DELETE' }),
  clearSegments: (id: number) => request(`/datasets/${id}/segments`, { method: 'DELETE' }),
}
