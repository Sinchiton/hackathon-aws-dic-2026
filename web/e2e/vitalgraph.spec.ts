import { expect, test } from '@playwright/test'
import path from 'node:path'

const auditCapture = (name: string) => path.resolve(process.cwd(), '../docs/audit', name)
const caseRequests = (requests: string[]) => requests.filter(url => url.includes('/api/cases/'))

test.describe('VitalGraph Studio', () => {
  test('recorre los tres casos y conserva una petición por cambio de caso', async ({ page }) => {
    const requests: string[] = []
    page.on('request', request => requests.push(request.url()))
    await page.goto('/')
    await expect(page.getByText('API', { exact: true })).toBeVisible()
    await expect(page.locator('#case-select')).toHaveValue('case-irregular')
    await expect(page.locator('#case-select option')).toHaveCount(3)
    await expect(page.getByRole('heading', { name: 'Patrón compatible con FA señalado' })).toBeVisible()
    const initial = caseRequests(requests).length

    await page.locator('#case-select').selectOption('case-regular')
    await expect(page.getByRole('heading', { name: 'Patrón no señalado por el modelo' })).toBeVisible()
    expect(caseRequests(requests).length).toBe(initial + 1)

    await page.locator('#case-select').selectOption('case-noisy')
    await expect(page.getByRole('heading', { name: 'Calidad de señal insuficiente: sin conclusión' })).toBeVisible()
    expect(caseRequests(requests).length).toBe(initial + 2)
  })

  test('ubica evidencia, hace zoom/reset y no agrega peticiones locales', async ({ page }) => {
    const requests: string[] = []
    page.on('request', request => requests.push(request.url()))
    await page.goto('/')
    await expect(page.getByRole('heading', { name: 'Patrón compatible con FA señalado' })).toBeVisible()
    const beforeLocal = caseRequests(requests).length

    await page.getByRole('button', { name: /Ubicar evidencia/ }).first().click()
    const selection = page.locator('svg rect.selection')
    await expect(selection).toBeVisible()
    const selectionX = Number(await selection.getAttribute('x'))
    expect(selectionX).toBeGreaterThan(48)
    await page.getByRole('button', { name: 'Acercar' }).click()
    await page.keyboard.press('+')
    await page.keyboard.press('ArrowRight')
    await page.getByLabel('Picos R').uncheck()
    await page.getByRole('button', { name: 'Restablecer' }).click()
    expect(caseRequests(requests).length).toBe(beforeLocal)
  })

  test('inspecciona nombres, fuentes y ficha sin peticiones adicionales', async ({ page }) => {
    const requests: string[] = []
    page.on('request', request => requests.push(request.url()))
    await page.goto('/')
    await expect(page.getByRole('heading', { name: 'Patrón compatible con FA señalado' })).toBeVisible()
    await expect(page.getByRole('heading', { name: 'Intervalo medio entre latidos' })).toBeVisible()
    await expect(page.locator('.evidence-item').first().locator('.measurement')).toContainText('s')
    const beforePanels = caseRequests(requests).length

    const sources = page.locator('details.sources-panel')
    if (!(await sources.evaluate(element => (element as HTMLDetailsElement).open))) await sources.locator('summary').press('Enter')
    await expect(sources.getByRole('link', { name: /https:\/\/doi\.org\// })).toHaveCount(3)
    await sources.locator('summary').press('Enter')
    await expect(page.locator('details.model-card')).not.toHaveAttribute('open', '')
    await page.locator('details.model-card summary').press('Enter')
    await expect(page.locator('details.model-card')).toHaveAttribute('open', '')
    await page.locator('details.model-card summary').press('Enter')
    await page.getByRole('button', { name: /Ubicar evidencia/ }).first().press('Enter')
    expect(caseRequests(requests).length).toBe(beforePanels)
  })

  test('abstención no muestra puntaje', async ({ page }) => {
    await page.goto('/')
    await page.locator('#case-select').selectOption('case-noisy')
    await expect(page.getByRole('heading', { name: 'Calidad de señal insuficiente: sin conclusión' })).toBeVisible()
    await expect(page.getByRole('alert')).toHaveCount(0)
    await expect(page.getByText('puntaje del modelo (no calibrado)', { exact: true })).toHaveCount(0)
    await expect(page.locator('.summary-action')).toContainText('Readquirir la señal')
  })
})

test.describe('Capturas responsive', () => {
  for (const viewport of [{ width: 1366, height: 768 }, { width: 390, height: 844 }]) {
    test(`case-irregular ${viewport.width}px`, async ({ page }) => {
      await page.setViewportSize(viewport)
      await page.goto('/')
      await expect(page.getByText('API', { exact: true })).toBeVisible()
      await expect(page.getByRole('heading', { name: 'Patrón compatible con FA señalado' })).toBeVisible()
      const noOverflow = await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth)
      expect(noOverflow).toBe(true)
      await page.screenshot({ path: auditCapture(`ui-studio-b-${viewport.width}.png`), fullPage: true })
    })
  }
})

test('muestra el fallback permanente cuando la API cae', async ({ page }) => {
  await page.route('**/api/cases/**', route => route.abort())
  await page.goto('/')
  await expect(page.getByText('Datos de ejemplo: la API no respondió', { exact: true })).toBeVisible()
  await expect(page.getByText('Servicio no disponible: datos de ejemplo', { exact: true })).toBeVisible()
  await expect(page.getByText('API', { exact: true })).toHaveCount(0)
})
