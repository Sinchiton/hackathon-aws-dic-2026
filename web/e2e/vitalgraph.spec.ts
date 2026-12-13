import { expect, test } from '@playwright/test'

test.describe('VitalGraph real API flow', () => {
  test('lists API cases without the example-data notice', async ({ page }) => {
    await page.goto('/')

    const selector = page.locator('#case-select')
    await expect(selector).toHaveValue('case-irregular')
    await expect(selector.locator('option')).toHaveCount(3)
    await expect(selector.locator('option').nth(0)).toHaveAttribute('value', 'case-irregular')
    await expect(selector.locator('option').nth(1)).toHaveAttribute('value', 'case-regular')
    await expect(selector.locator('option').nth(2)).toHaveAttribute('value', 'case-noisy')
    await expect(page.getByText('Datos de ejemplo:', { exact: false })).toHaveCount(0)
    await expect(page.getByText('API connected')).toBeVisible()
  })

  test('shows irregular recommendation and locates clicked evidence', async ({ page }) => {
    await page.goto('/')

    await expect(page.getByRole('heading', { name: 'REVIEW' })).toBeVisible()
    await expect(page.getByRole('button', { name: /Locate evidence/ }).first()).toBeVisible()
    await page.getByRole('button', { name: /Locate evidence/ }).first().click()
    await expect(page.locator('svg rect.selection')).toBeVisible()
    await expect(page.getByText('Open Data Commons Attribution License', { exact: false })).toBeVisible()
    await expect(page.getByText('solo referencia, no la usa el modelo', { exact: false })).toBeVisible()
    await page.screenshot({ path: 'e2e/screenshots/case-irregular.png', fullPage: true })
  })

  test('shows abstention and reacquisition for the noisy case without a score', async ({ page }) => {
    await page.goto('/')
    await page.locator('#case-select').selectOption('case-noisy')

    await expect(page.getByRole('heading', { name: 'REACQUIRE_FOR_REVIEW' })).toBeVisible()
    await expect(page.getByRole('alert')).toContainText('Abstention active')
    await expect(page.getByRole('alert')).toContainText('Signal quality')
    await expect(page.locator('.score-value')).toHaveText('—')
    await page.screenshot({ path: 'e2e/screenshots/case-noisy.png', fullPage: true })
  })
})

test('shows example data when the API is unavailable', async ({ page }) => {
  await page.route('**/cases/**', route => route.abort())
  await page.goto('/')

  await expect(page.getByText('Datos de ejemplo:', { exact: false })).toBeVisible()
  await expect(page.getByText('API connected')).toHaveCount(0)
  await page.screenshot({ path: 'e2e/screenshots/api-down-example-data.png', fullPage: true })
})
