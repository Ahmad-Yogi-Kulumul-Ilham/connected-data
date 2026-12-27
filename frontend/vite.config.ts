import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'

export default defineConfig({
  plugins: [vue()],
  server: {
    // Backend Rust; ubah lewat BACKEND_URL kalau alamatnya beda.
    proxy: { '/api': process.env.BACKEND_URL ?? 'http://127.0.0.1:8080' },
  },
})
