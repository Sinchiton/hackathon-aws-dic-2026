import { defineConfig } from 'vitest/config'
import react from '@vitejs/plugin-react'

const apiTarget = process.env.API_TARGET ?? 'http://127.0.0.1:9000'
const apiProxy = { '/api': { target: apiTarget, changeOrigin: true } }

export default defineConfig({
  plugins: [react()],
  server: { proxy: apiProxy },
  preview: { proxy: apiProxy },
  build: { assetsInlineLimit: 0 },
  test: { exclude: ['**/node_modules/**', '**/dist/**', 'e2e/**'] },
})
