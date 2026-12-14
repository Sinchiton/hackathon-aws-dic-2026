import { expect, test } from '@playwright/test'
import fs from 'node:fs'
import path from 'node:path'

const sample = (record: string, extension: 'hea' | 'mat') =>
  ({ name: `${record}.${extension}`, mimeType: 'application/octet-stream', buffer: fs.readFileSync(path.resolve(process.cwd(), 'public/samples', `${record}.${extension}`)) })

// Sin mocks: UI -> /api/analyze real (modo catálogo por defecto) -> resultado.
test.describe('Subida real contra la API (modo catálogo)', () => {
  test('un par FA del catálogo se analiza y se marca', async ({ page }) => {
    await page.goto('/#/nuevo')
    await page.locator('input[type=file]').setInputFiles([sample('A07042', 'hea'), sample('A07042', 'mat')])
    await page.getByRole('button', { name: 'Analizar examen' }).click()
    await expect(page.getByRole('heading', { name: 'Patrón compatible con FA señalado' })).toBeVisible()
    await expect(page.locator('#case-select')).toHaveValue(/upload-/)
  })

  test('A03081 sube y la compuerta de integridad se abstiene', async ({ page }) => {
    await page.goto('/#/nuevo')
    await page.locator('input[type=file]').setInputFiles([sample('A03081', 'hea'), sample('A03081', 'mat')])
    await page.getByRole('button', { name: 'Analizar examen' }).click()
    await expect(page.getByRole('heading', { name: 'Calidad de señal insuficiente: sin conclusión' })).toBeVisible()
  })

  test('un par alterado no está en el catálogo y se rechaza con mensaje claro', async ({ page }) => {
    const mat = sample('A07042', 'mat')
    mat.buffer = Buffer.from(mat.buffer)
    mat.buffer[mat.buffer.length - 1] ^= 0xff
    await page.goto('/#/nuevo')
    await page.locator('input[type=file]').setInputFiles([sample('A07042', 'hea'), mat])
    await page.getByRole('button', { name: 'Analizar examen' }).click()
    await expect(page.getByText(/no está en el catálogo público/)).toBeVisible()
  })
})
