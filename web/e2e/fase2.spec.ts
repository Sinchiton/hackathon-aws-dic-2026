import { expect, test, type Page } from '@playwright/test'
import { FIXTURES } from '../src/fixtures'

const health = (capabilities: Record<string, unknown> = {}) => ({ status: 'ok', capabilities })
const caseResponse = (id = 'case-irregular') => FIXTURES.find(item => item.id === id)

async function mockHealth(page: Page, capabilities: Record<string, unknown>) {
  await page.route('**/api/health', route => route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(health(capabilities)) }))
}

async function mockCase(page: Page, id = 'case-irregular', data = caseResponse(id)) {
  await page.route('**/api/cases/**', route => route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(data) }))
}

test.describe('Fase 2 · capacidades e intake', () => {
  test('modalidades futuras quedan atenuadas y la carga se apaga sin capability', async ({ page }) => {
    await mockHealth(page, {})
    await page.goto('/#/nuevo')
    await expect(page.getByRole('button', { name: /Laboratorio/ })).toBeDisabled()
    await expect(page.getByRole('button', { name: /Radiología/ })).toBeDisabled()
    await expect(page.getByRole('button', { name: /Documentos/ })).toBeDisabled()
    await expect(page.getByText('La carga no está habilitada en este despliegue')).toBeVisible()
  })

  test('valida un par antes de enviar y maneja un registro inválido', async ({ page }) => {
    await mockHealth(page, { upload: 'open' })
    await page.route('**/api/analyze', route => route.fulfill({ status: 422, contentType: 'application/json', body: JSON.stringify({ error: 'invalid_record' }) }))
    await page.goto('/#/nuevo')
    await page.locator('input[type=file]').setInputFiles([{ name: 'registro.txt', mimeType: 'text/plain', buffer: Buffer.from('no') }])
    await expect(page.getByText('Solo se aceptan archivos .hea y .mat.')).toBeVisible()
    await expect(page.getByRole('button', { name: 'Analizar examen' })).toBeDisabled()
    await page.locator('input[type=file]').setInputFiles([
      { name: 'registro.hea', mimeType: 'text/plain', buffer: Buffer.from('registro 1 300 900') },
      { name: 'registro.mat', mimeType: 'application/octet-stream', buffer: Buffer.from([1, 2, 3]) },
    ])
    await expect(page.getByText('Par listo: hay exactamente un .hea y un .mat.')).toBeVisible()
    await page.getByRole('button', { name: 'Analizar examen' }).click()
    await expect(page.getByText(/registro no es válido/)).toBeVisible()
  })

  test('envía el par válido a analyze y muestra el resultado real de la respuesta', async ({ page }) => {
    const data = caseResponse()
    await mockHealth(page, { upload: 'open' })
    await page.route('**/api/analyze', route => route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(data) }))
    await page.goto('/#/nuevo')
    await page.locator('input[type=file]').setInputFiles([
      { name: 'registro.hea', mimeType: 'text/plain', buffer: Buffer.from('registro 1 300 900') },
      { name: 'registro.mat', mimeType: 'application/octet-stream', buffer: Buffer.from([1, 2, 3]) },
    ])
    await page.getByRole('button', { name: 'Analizar examen' }).click()
    await expect(page.getByRole('heading', { name: /Patrón compatible/ })).toBeVisible()
  })
})

test.describe('Fase 2 · inspector y cero peticiones locales', () => {
  test('Copiloto sin chat no ofrece formulario y lo ofrece solo cuando health lo declara', async ({ page }) => {
    await mockHealth(page, { chat: false })
    await mockCase(page)
    await page.goto('/#/caso/case-irregular')
    await page.getByRole('tab', { name: 'Copiloto' }).click()
    await expect(page.getByText('El copiloto no está habilitado en este despliegue.')).toBeVisible()
    await expect(page.getByRole('textbox', { name: 'Tu pregunta' })).toHaveCount(0)

    await page.unroute('**/api/health')
    await page.route('**/api/health', route => route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(health({ chat: true })) }))
    await page.reload()
    await page.getByRole('tab', { name: 'Copiloto' }).click()
    await expect(page.getByRole('textbox', { name: 'Tu pregunta' })).toBeVisible()
  })

  test('mover la lente, hacer zoom y cambiar pestañas no genera requests de API', async ({ page }) => {
    const requests: string[] = []
    await page.route('**/api/health', route => route.fulfill({ json: {
      ...health({ chat: false }),
      model_provenance: { provider: 'amazon_sagemaker', training_job_arn: 'arn:aws:sagemaker:us-east-2:000000000000:training-job/fixture', artifact_sha256: '0'.repeat(64) },
    } }))
    await mockCase(page)
    page.on('request', request => requests.push(request.url()))
    await page.goto('/#/caso/case-irregular')
    await expect(page.getByRole('heading', { name: /Patrón compatible/ })).toBeVisible()
    await page.locator('details.model-card summary').click()
    await expect(page.getByText('Entrenado en Amazon SageMaker')).toBeVisible()
    await page.locator('details.model-card summary').click()
    expect(requests.filter(url => url.endsWith('/api/health'))).toHaveLength(1)
    const apiBefore = requests.filter(url => url.includes('/api/')).length
    await page.getByRole('slider', { name: 'Ventana de foco del detalle' }).press('ArrowRight')
    await page.getByRole('button', { name: 'Acercar' }).click()
    await page.getByRole('tab', { name: 'Literatura' }).click()
    expect(requests.filter(url => url.includes('/api/')).length).toBe(apiBefore)
  })
})
