/** Simpan isi sebagai file di perangkat pengguna. */
export function saveFile(content: Blob, name: string) {
  const url = URL.createObjectURL(content)
  const link = document.createElement('a')
  link.href = url
  link.download = name
  link.click()
  setTimeout(() => URL.revokeObjectURL(url), 1000)
}

export const withoutExtension = (fileName: string) => fileName.replace(/\.[^.]+$/, '')
