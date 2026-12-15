import { expect, test } from '@playwright/test'
import path from 'node:path'

const auditCapture = (name: string) => path.resolve(process.cwd(), '../docs/audit', name)
const caseRequests = (requests: string[]) => requests.filter(url => url.includes('/api/cases/'))
const openCase = (id = 'case-af-clean-1') => `/#/caso/${id}`

test.describe('VitalGraph Studio', () => {
  test('recorre los casos y conserva una petición por cambio de caso', async ({ page }) => {
    const requests: string[] = []
    page.on('request', request => requests.push(request.url()))
    await page.goto(openCase())
    await expect(page.getByText('API', { exact: true })).toBeVisible()
    await expect(page.locator('#case-select')).toHaveValue('case-af-clean-1')
    await expect(page.locator('#case-select option')).toHaveCount(10)
    await expect(page.getByRole('heading', { name: 'Patrón compatible con fibrilación auricular señalado' })).toBeVisible()
    const initial = caseRequests(requests).length

    await page.locator('#case-select').selectOption('case-regular')
    await expect(page.getByRole('heading', { name: 'Patrón de fibrilación auricular no detectado por el modelo' })).toBeVisible()
    expect(caseRequests(requests).length).toBe(initial + 1)

    await page.locator('#case-select').selectOption('case-noisy')
    await expect(page.getByRole('heading', { name: 'Examen no concluyente' })).toBeVisible()
    expect(caseRequests(requests).length).toBe(initial + 2)

    await page.locator('#case-select').selectOption('case-irregular')
    await expect(page.getByRole('heading', { name: 'Examen no concluyente' })).toBeVisible()
    expect(caseRequests(requests).length).toBe(initial + 3)
  })

  test('ubica evidencia, hace zoom/reset y no agrega peticiones locales', async ({ page }) => {
    const requests: string[] = []
    page.on('request', request => requests.push(request.url()))
    await page.goto(openCase())
    await expect(page.getByRole('heading', { name: 'Patrón compatible con fibrilación auricular señalado' })).toBeVisible()
    const beforeLocal = caseRequests(requests).length
    await page.locator('.evidence-row').nth(1).click()
    await page.getByRole('button', { name: 'Ubicar', exact: true }).first().click()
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
    await expect(page.getByRole('heading', { name: 'Patrón compatible con fibrilación auricular señalado' })).toBeVisible()
    await expect(page.locator('.evidence-row strong', { hasText: 'Intervalo R-R promedio' })).toBeVisible()
    await expect(page.locator('.evidence-item').nth(1).locator('.measurement')).toContainText(' s')
    const beforePanels = caseRequests(requests).length
    const findingsTab = page.getByRole('tab', { name: 'Hallazgos' })
    const literatureTab = page.getByRole('tab', { name: 'Literatura' })
    await findingsTab.focus()
    await page.keyboard.press('ArrowRight')
    await expect(literatureTab).toHaveAttribute('aria-selected', 'true')
    const sources = page.locator('.sources-panel')
    await expect(sources.getByRole('link', { name: /https:\/\/doi\.org\// })).toHaveCount(3)
    await literatureTab.press('ArrowLeft')
    await expect(findingsTab).toHaveAttribute('aria-selected', 'true')
    await page.locator('.evidence-row').nth(1).click()
    await page.getByRole('button', { name: '[1]' }).first().click()
    await expect(literatureTab).toHaveAttribute('aria-selected', 'true')
    await expect(page.locator('.source-entry.highlighted')).toBeVisible()
    await literatureTab.press('ArrowLeft')
    await expect(findingsTab).toHaveAttribute('aria-selected', 'true')
    await expect(page.locator('details.model-card')).not.toHaveAttribute('open', '')
    await page.locator('details.model-card summary').press('Enter')
    await expect(page.locator('details.model-card')).toHaveAttribute('open', '')
    await page.locator('details.model-card summary').press('Enter')
    await page.locator('.evidence-row').nth(2).click()
    await page.getByRole('button', { name: 'Ubicar', exact: true }).first().press('Enter')
    expect(caseRequests(requests).length).toBe(beforePanels)
  })

  test('abstención no muestra puntaje', async ({ page }) => {
    await page.goto(openCase())
    await page.locator('#case-select').selectOption('case-noisy')
    await expect(page.getByRole('heading', { name: 'Examen no concluyente' })).toBeVisible()
    await expect(page.getByRole('alert')).toHaveCount(0)
    await expect(page.getByText('puntaje del modelo (no calibrado)', { exact: true })).toHaveCount(0)
    await expect(page.locator('.summary-action')).toContainText('Revisar el trazado original')
  })

  test('las pestañas usan teclado y el zoom no genera peticiones locales', async ({ page }) => {
    const requests: string[] = []
    page.on('request', request => requests.push(request.url()))
    await page.goto(openCase())
    await expect(page.getByRole('heading', { name: 'Patrón compatible con fibrilación auricular señalado' })).toBeVisible()
    const before = caseRequests(requests).length
    const findings = page.getByRole('tab', { name: 'Hallazgos' })
    await findings.focus()
    await page.keyboard.press('End')
    await expect(page.getByRole('tab', { name: 'Copiloto' })).toBeFocused()
    await page.keyboard.press('Home')
    await expect(findings).toBeFocused()
    await page.getByRole('button', { name: 'Acercar' }).click()
    expect(caseRequests(requests).length).toBe(before)
  })

  test('el workspace mantiene los controles a la vista y acota el scroll del inspector en escritorio', async ({ page }) => {
    for (const viewport of [{ width: 1366, height: 768 }, { width: 1920, height: 1080 }]) {
      await page.setViewportSize(viewport)
      await page.goto(openCase())
      await expect(page.getByRole('heading', { name: 'Patrón compatible con fibrilación auricular señalado' })).toBeVisible()
      await expect(page.locator('.viewer-toolbar').first()).toBeInViewport()
      await expect(page.locator('.technical-summary')).not.toHaveAttribute('open', '')
      const internalScrollers = await page.locator('.workspace *').evaluateAll(elements => elements
        .filter(element => {
          const style = getComputedStyle(element)
          return !element.closest('.ecg-viewer') && !element.classList.contains('inspector-column') &&
            ['auto', 'scroll'].includes(style.overflowY) && element.scrollHeight > element.clientHeight
        })
        .map(element => element.className))
      expect(internalScrollers).toEqual([])
      const inspectorHeight = await page.locator('.inspector-column').evaluate(element => element.getBoundingClientRect().height)
      expect(inspectorHeight).toBeLessThan(viewport.height)
    }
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
    await expect(page.getByRole('heading', { name: 'Patrón de fibrilación auricular no detectado por el modelo' })).toBeVisible()
  })

  test('una respuesta obsoleta no reemplaza al caso activo', async ({ page }) => {
    await page.route('**/api/cases/**', async route => {
      if (route.request().url().includes('case-irregular')) await new Promise(resolve => setTimeout(resolve, 700))
      await route.continue()
    })
    await page.goto(openCase('case-irregular'))
    await expect(page.getByRole('heading', { name: 'Analizando examen' })).toBeVisible()
    await page.evaluate(() => { window.location.hash = '#/caso/case-regular' })
    await expect(page.getByRole('heading', { name: 'Patrón de fibrilación auricular no detectado por el modelo' })).toBeVisible()
    await page.waitForTimeout(800)
    await expect(page.locator('#case-select')).toHaveValue('case-regular')
    await expect(page.getByRole('heading', { name: 'Patrón de fibrilación auricular no detectado por el modelo' })).toBeVisible()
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
    await page.getByRole('button', { name: 'Analizar Ritmo regular', exact: true }).focus()
    await page.keyboard.press('Enter')
    await expect(page.getByRole('heading', { name: 'Validar examen' })).toBeVisible()
    const transition = await page.locator('.journey-button').first().evaluate(element => getComputedStyle(element).transitionDuration)
    expect(transition.split(',').every(duration => parseFloat(duration) <= 0.00001)).toBe(true)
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
    await expect(page.getByRole('heading', { name: 'Patrón compatible con fibrilación auricular señalado' })).toBeVisible()
    await page.screenshot({ path: auditCapture('ui-focus-result-1366.png'), fullPage: true })
  })

  test('workspace 1366px', async ({ page }) => {
    await page.setViewportSize({ width: 1366, height: 768 })
    await page.goto(openCase())
    await expect(page.getByRole('heading', { name: 'Patrón compatible con fibrilación auricular señalado' })).toBeVisible()
    await page.screenshot({ path: auditCapture('ui-focus-workspace-1366.png'), fullPage: true })
  })

  test('workspace 1920px', async ({ page }) => {
    await page.setViewportSize({ width: 1920, height: 1080 })
    await page.goto(openCase())
    await expect(page.getByRole('heading', { name: 'Patrón compatible con fibrilación auricular señalado' })).toBeVisible()
    await page.screenshot({ path: auditCapture('ui-focus-workspace-1920.png'), fullPage: true })
  })

  test('workspace 390px no desborda', async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 })
    await page.goto(openCase())
    await expect(page.getByRole('heading', { name: 'Patrón compatible con fibrilación auricular señalado' })).toBeVisible()
    const noOverflow = await page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth)
    expect(noOverflow).toBe(true)
    await page.screenshot({ path: auditCapture('ui-focus-workspace-390.png'), fullPage: true })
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
