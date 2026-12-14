import { expect, test } from '@playwright/test'
import path from 'node:path'

const auditCapture = (name: string) => path.resolve(process.cwd(), '../docs/audit', name)
const caseRequests = (requests: string[]) => requests.filter(url => url.includes('/api/cases/'))
const openCase = (id = 'case-irregular') => `/#/caso/${id}`

test.describe('VitalGraph Studio', () => {
  test('recorre los tres casos y conserva una petición por cambio de caso', async ({ page }) => {
    const requests: string[] = []
    page.on('request', request => requests.push(request.url()))
    await page.goto(openCase())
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
    await page.goto(openCase())
    await expect(page.getByRole('heading', { name: 'Patrón compatible con FA señalado' })).toBeVisible()
    const beforeLocal = caseRequests(requests).length
    await page.getByRole('button', { name: /Ubicar evidencia/ }).first().click()
    const selection = page.locator('svg rect.selection')
    await expect(selection).toBeVisible()
    expect(Number(await selection.getAttribute('x'))).toBeGreaterThan(48)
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
    await page.goto(openCase())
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
    await page.goto(openCase())
    await page.locator('#case-select').selectOption('case-noisy')
    await expect(page.getByRole('heading', { name: 'Calidad de señal insuficiente: sin conclusión' })).toBeVisible()
    await expect(page.getByRole('alert')).toHaveCount(0)
    await expect(page.getByText('puntaje del modelo (no calibrado)', { exact: true })).toHaveCount(0)
    await expect(page.locator('.summary-action')).toContainText('Readquirir la señal')
  })
})

test.describe('Recorrido', () => {
  test('home → nuevo análisis → caso → validación → resultado', async ({ page }) => {
    await page.goto('/')
    await expect(page.getByRole('heading', { name: 'Del trazado a una revisión auditable.' })).toBeVisible()
    await page.getByRole('button', { name: 'Nuevo análisis', exact: true }).first().click()
    await page.getByRole('button', { name: 'Ritmo regular' }).click()
    await expect(page.getByRole('heading', { name: 'Validar examen' })).toBeVisible()
    await expect(page.getByText('case-regular', { exact: true })).toBeVisible()
    await page.getByRole('button', { name: 'Analizar examen' }).click()
    await expect(page.getByRole('heading', { name: 'Patrón no señalado por el modelo' })).toBeVisible()
  })

  test('una respuesta obsoleta no reemplaza al caso activo', async ({ page }) => {
    await page.route('**/api/cases/**', async route => {
      if (route.request().url().includes('case-irregular')) await new Promise(resolve => setTimeout(resolve, 700))
      await route.continue()
    })
    await page.goto(openCase('case-irregular'))
    await expect(page.getByRole('heading', { name: 'Analizando examen' })).toBeVisible()
    await page.evaluate(() => { window.location.hash = '#/caso/case-regular' })
    await expect(page.getByRole('heading', { name: 'Patrón no señalado por el modelo' })).toBeVisible()
    await page.waitForTimeout(800)
    await expect(page.locator('#case-select')).toHaveValue('case-regular')
    await expect(page.getByRole('heading', { name: 'Patrón no señalado por el modelo' })).toBeVisible()
  })

  test('caída de API ofrece reintento y fixture rotulada', async ({ page }) => {
    await page.route('**/api/cases/**', route => route.abort())
    await page.goto(openCase('case-regular'))
    await expect(page.getByRole('heading', { name: 'No se pudo completar el análisis' })).toBeVisible()
    await expect(page.getByRole('alert')).toContainText(/fetch|failed|network|abort/i)
    await expect(page.getByRole('button', { name: 'Reintentar' })).toBeVisible()
    await page.getByRole('button', { name: 'Ver datos de ejemplo' }).click()
    await expect(page.getByText('Datos de ejemplo: la API no respondió', { exact: true })).toBeVisible()
    await expect(page.getByRole('heading', { name: 'Servicio no disponible: datos de ejemplo' })).toBeVisible()
  })

  test('cancelar espera vuelve a validación', async ({ page }) => {
    await page.route('**/api/cases/**', async route => {
      await new Promise(resolve => setTimeout(resolve, 1_500))
      await route.continue()
    })
    await page.goto(openCase('case-regular'))
    await expect(page.getByRole('heading', { name: 'Analizando examen' })).toBeVisible()
    await page.getByRole('button', { name: 'Cancelar espera' }).click()
    await expect(page.getByRole('heading', { name: 'Validar examen' })).toBeVisible()
  })

  test('atrás y adelante conservan las rutas del recorrido', async ({ page }) => {
    await page.goto('/')
    await page.getByRole('button', { name: 'Nuevo análisis', exact: true }).first().click()
    await expect(page).toHaveURL(/#\/nuevo$/)
    await page.goBack()
    await expect(page).not.toHaveURL(/#\/nuevo$/)
    await expect(page.getByRole('heading', { name: 'Del trazado a una revisión auditable.' })).toBeVisible()
    await page.goForward()
    await expect(page).toHaveURL(/#\/nuevo$/)
    await expect(page.getByRole('heading', { name: 'Nuevo análisis' })).toBeVisible()
  })

  test('teclado recorre el inicio y respeta reduced motion', async ({ page }) => {
    await page.emulateMedia({ reducedMotion: 'reduce' })
    await page.goto('/')
    await page.locator('.home-page .primary').focus()
    await page.keyboard.press('Enter')
    await expect(page.getByRole('heading', { name: 'Nuevo análisis' })).toBeVisible()
    await page.locator('.case-option').first().focus()
    await page.keyboard.press('Enter')
    await expect(page.getByRole('heading', { name: 'Validar examen' })).toBeVisible()
    const transition = await page.locator('.journey-button').first().evaluate(element => getComputedStyle(element).transitionDuration)
    expect(transition).toBe('0s')
  })
})

test.describe('Capturas responsive', () => {
  test('home 1366px', async ({ page }) => {
    await page.setViewportSize({ width: 1366, height: 768 })
    await page.goto('/')
    await expect(page.getByRole('heading', { name: 'Del trazado a una revisión auditable.' })).toBeVisible()
    await page.screenshot({ path: auditCapture('ui-focus-home-1366.png'), fullPage: true })
  })

  test('intake 1366px', async ({ page }) => {
    await page.setViewportSize({ width: 1366, height: 768 })
    await page.goto('/#/nuevo')
    await expect(page.getByRole('heading', { name: 'Nuevo análisis' })).toBeVisible()
    await page.screenshot({ path: auditCapture('ui-focus-intake-1366.png'), fullPage: true })
  })

  test('result 1366px', async ({ page }) => {
    await page.setViewportSize({ width: 1366, height: 768 })
    await page.goto(openCase())
    await expect(page.getByRole('heading', { name: 'Patrón compatible con FA señalado' })).toBeVisible()
    await page.screenshot({ path: auditCapture('ui-focus-result-1366.png'), fullPage: true })
  })

  test('home 390px no desborda', async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 })
    await page.goto('/')
    await expect(page.getByRole('heading', { name: 'Del trazado a una revisión auditable.' })).toBeVisible()
    const noOverflow = await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth)
    expect(noOverflow).toBe(true)
    await page.screenshot({ path: auditCapture('ui-focus-home-390.png'), fullPage: true })
  })
})

test('muestra el fallback permanente cuando la API cae', async ({ page }) => {
  await page.route('**/api/cases/**', route => route.abort())
  await page.goto(openCase())
  await expect(page.getByRole('heading', { name: 'No se pudo completar el análisis' })).toBeVisible()
})
