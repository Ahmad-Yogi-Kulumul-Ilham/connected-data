import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'

export default defineConfig({
  plugins: [vue()],
  // Font kecil jangan ditanam sebagai data URL, karena diblokir Content-Security-Policy backend.
  build: { assetsInlineLimit: 0 },
  server: {
    proxy: {
      '/api': {
        // Backend Rust; ubah lewat BACKEND_URL kalau alamatnya beda.
        target: process.env.BACKEND_URL ?? 'http://127.0.0.1:8080',
        // Backend mencocokkan Host dengan Origin untuk menolak permintaan dari situs lain.
        changeOrigin: false,
      },
    },
  },
})
