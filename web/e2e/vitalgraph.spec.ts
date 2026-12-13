import { expect, test } from '@playwright/test'
import path from 'node:path'

const auditCapture = (name: string) => path.resolve(process.cwd(), '../docs/audit', name)

test.describe('Flujo de VitalGraph con API', () => {
  test('muestra casos y estado de API', async ({ page }) => {
    await page.goto('/')
    const selector = page.locator('#case-select')
    await expect(selector).toHaveValue('case-irregular')
    await expect(selector.locator('option')).toHaveCount(3)
    await expect(page.getByText('API', { exact: true })).toBeVisible()
    await expect(page.getByText('Datos de ejemplo:', { exact: false })).toHaveCount(0)
  })

  test('muestra recomendación y ubica evidencia', async ({ page }) => {
    await page.goto('/')
    await expect(page.getByRole('heading', { name: 'Revisar' })).toBeVisible()
    const locate = page.getByRole('button', { name: /Ubicar evidencia/ }).first()
    await expect(locate).toBeVisible()
    await locate.click()
    await expect(page.locator('svg rect.selection')).toBeVisible()
    await page.getByText('Acerca del modelo y la fuente', { exact: true }).click()
    await expect(page.getByText('solo referencia, no la usa el modelo', { exact: false })).toBeVisible()
    await page.screenshot({ path: auditCapture('ui-case-irregular.png'), fullPage: true })
  })

  test('muestra abstención para señal ruidosa sin score', async ({ page }) => {
    await page.goto('/')
    await page.locator('#case-select').selectOption('case-noisy')
    await expect(page.getByRole('heading', { name: 'Readquirir la señal' })).toBeVisible()
    await expect(page.getByRole('alert')).toContainText('Calidad de señal insuficiente')
    await expect(page.locator('.score-value')).toHaveText('—')
    await page.screenshot({ path: auditCapture('ui-case-noisy.png'), fullPage: true })
  })
})

test('muestra datos de ejemplo cuando la API no está disponible', async ({ page }) => {
  await page.route('**/api/cases/**', route => route.abort())
  await page.goto('/')
  await expect(page.getByText('Datos de ejemplo:', { exact: false })).toBeVisible()
  await expect(page.getByText('API', { exact: true })).toHaveCount(0)
  await page.screenshot({ path: 'e2e/screenshots/api-down-example-data.png', fullPage: true })
})
