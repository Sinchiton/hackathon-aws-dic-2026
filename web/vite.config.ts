import { defineConfig } from 'vitest/config'
import react from '@vitejs/plugin-react'

export default defineConfig({
  plugins: [react()],
  server: { proxy: { '/api': 'http://127.0.0.1:9000' } },
  preview: { proxy: { '/api': 'http://127.0.0.1:9000' } },
  build: { assetsInlineLimit: 0 },
  test: { exclude: ['**/node_modules/**', '**/dist/**', 'e2e/**'] },
})
