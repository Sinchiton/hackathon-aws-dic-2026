// Auditoría de desborde horizontal y responsive (CP UI-04). Uso, desde web/:
//   BASE=http://127.0.0.1:5173 PW_CHROMIUM=<ruta a chrome> SHOTS=<carpeta opcional> node e2e/responsive-audit.mjs
// Requiere `vite dev` y la API local (cargo lambda watch -P 9000). No hace build.
import { chromium } from '@playwright/test'
import { mkdirSync } from 'node:fs'

const BASE = process.env.BASE ?? 'http://127.0.0.1:5173'
const SHOTS = process.env.SHOTS
const ONLY = process.env.ONLY?.split(',')
const VPS = process.env.VPS?.split(',')
const VIEWPORTS = [[1920, 1080], [1536, 864], [1366, 768], [1024, 768], [768, 1024], [390, 844], [320, 700]]
// Zoom 125 % / 150 % del navegador equivale a un viewport CSS de 1/1.25 y 1/1.5 del ancho físico.
const ZOOMS = [['zoom125', 1366 / 1.25, 768 / 1.25], ['zoom150', 1366 / 1.5, 768 / 1.5]]
const CASES = ['case-af-clean-1', 'case-irregular', 'case-noisy', 'case-normal-1', 'case-af-false-negative']

const failures = []
let checks = 0

async function measure(page) {
  return page.evaluate(() => {
    const de = document.documentElement
    const limit = de.clientWidth + 1
    const clipped = el => { for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) { const o = getComputedStyle(p).overflowX; if (o === 'auto' || o === 'scroll' || o === 'hidden') return true } return false }
    const offenders = [...document.querySelectorAll('body *')]
      .filter(el => { const r = el.getBoundingClientRect(); return r.width > 0 && (r.right > limit || r.left < -1) && !clipped(el) && getComputedStyle(el).position !== 'fixed' })
      .slice(0, 5)
      .map(el => `${el.tagName.toLowerCase()}${typeof el.className === 'string' && el.className ? '.' + el.className.trim().split(/\s+/)[0] : ''}@${Math.round(el.getBoundingClientRect().right)}`)
    return { sw: de.scrollWidth, cw: de.clientWidth, offenders }
  })
}

async function check(page, label, vp) {
  checks += 1
  const m = await measure(page)
  const bad = m.sw > m.cw + 1
  if (bad) failures.push(`${vp} ${label}: scrollWidth ${m.sw} > clientWidth ${m.cw} · ${m.offenders.join(' ')}`)
  return bad
}

async function shot(page, name) {
  if (!SHOTS) return
  mkdirSync(SHOTS, { recursive: true })
  await page.screenshot({ path: `${SHOTS}/${name}.png`, fullPage: true })
}

async function openCase(page, id, wait = 1500) {
  if (page.url() === `${BASE}/#/caso/${id}`) await page.goto(`${BASE}/#/`)
  await page.goto(`${BASE}/#/caso/${id}`)
  await page.waitForSelector('.analysis-summary', { timeout: 15000 })
  await page.waitForTimeout(wait)
}

async function scenarios(page, vp) {
  const tag = vp
  const run = async (name, fn) => {
    if (ONLY && !ONLY.includes(name)) return
    try { await fn(name) } catch (error) { failures.push(`${tag} ${name}: EXCEPCIÓN ${String(error.message).split('\n')[0]}`) }
  }

  await run('home', async n => { await page.goto(`${BASE}/#/`); await page.waitForTimeout(500); await check(page, n, tag); await shot(page, `${n}-${tag}`) })
  await run('intake', async n => { await page.goto(`${BASE}/#/nuevo`); await page.waitForTimeout(600); await check(page, n, tag); await shot(page, `${n}-${tag}`) })
  await run('validating', async n => {
    await page.goto(`${BASE}/#/nuevo`); await page.waitForTimeout(500)
    await page.locator('.case-table button').first().click({ timeout: 3000 })
    await page.waitForSelector('#validation-title', { timeout: 8000 }); await page.waitForTimeout(300)
    await check(page, n, tag); await shot(page, `${n}-${tag}`)
  })
  await run('processing', async n => {
    await page.route('**/api/cases/**', async route => { await new Promise(r => setTimeout(r, 2500)); await route.continue() })
    try {
      await page.goto(`${BASE}/#/caso/case-af-clean-1`)
      await page.waitForSelector('#processing-title')
      await check(page, n, tag); await shot(page, `${n}-${tag}`)
    } finally { await page.unrouteAll({ behavior: 'wait' }) }
  })
  await run('error', async n => {
    await page.goto(`${BASE}/#/`)
    await page.route('**/api/cases/**', route => route.abort())
    await page.route('**/api/analyze', route => route.abort())
    try {
      await page.goto(`${BASE}/#/caso/case-af-clean-1`)
      await page.waitForSelector('#error-title')
      await check(page, n, tag); await shot(page, `${n}-${tag}`)
    } finally { await page.unrouteAll({ behavior: 'wait' }) }
  })

  for (const id of CASES) {
    await run(`result:${id}`, async n => {
      await openCase(page, id)
      await check(page, n, tag)
      if (id === 'case-af-clean-1' || id === 'case-irregular') await shot(page, `result-${id}-${tag}`)
      // Expandir todo (literatura, hallazgos, ficha del modelo) aunque no haya pestañas.
      for (const d of await page.locator('details:not([open]) > summary').all()) { await d.click({ timeout: 1500 }).catch(() => {}) }
      await page.waitForTimeout(200)
      await check(page, `${n} expandido`, tag)
      const tabs = page.getByRole('tab')
      const count = await tabs.count()
      for (let i = 0; i < count; i += 1) {
        await tabs.nth(i).click()
        await page.waitForTimeout(250)
        const name = (await tabs.nth(i).innerText()).trim()
        await check(page, `${n} tab:${name}`, tag)
        if (id === 'case-af-clean-1') await shot(page, `tab-${name}-${tag}`)
        // Literatura: expandir cualquier <details> abierto por el usuario.
        for (const d of await page.locator('details:not([open]) > summary').all()) { await d.click({ timeout: 1500 }).catch(() => {}); }
        await page.waitForTimeout(150)
        await check(page, `${n} tab:${name}+expandido`, tag)
      }
      const segments = page.locator('.section-strip-segment')
      const total = await segments.count()
      for (const i of [0, Math.floor(total / 2), total - 1]) {
        if (i < 0 || i >= total) continue
        await segments.nth(i).click({ force: true, timeout: 1500 }).catch(() => {})
        await page.waitForTimeout(250)
        await check(page, `${n} tramo:${i + 1}`, tag)
      }
    })
  }

  await run('cambio-de-caso', async n => {
    await openCase(page, 'case-af-clean-1')
    const select = page.locator('.case-selector select')
    if (await select.count()) { await select.selectOption({ index: 2 }); await page.waitForTimeout(1500); await check(page, n, tag) }
  })
}

const browser = await chromium.launch({ executablePath: process.env.PW_CHROMIUM })
const sizes = [...VIEWPORTS.map(([w, h]) => [`${w}x${h}`, w, h]), ...ZOOMS.map(([n, w, h]) => [`${n}(${Math.round(w)}x${Math.round(h)})`, Math.round(w), Math.round(h)])]
for (const [name, w, h] of sizes) {
  if (VPS && !VPS.some(v => name.startsWith(v))) continue
  const before = failures.length
  const context = await browser.newContext({ viewport: { width: w, height: h } })
  const page = await context.newPage()
  const consoleErrors = []
  page.on('pageerror', e => consoleErrors.push(e.message))
  await scenarios(page, name)
  if (consoleErrors.length) failures.push(`${name}: errores de página ${consoleErrors.slice(0, 2).join(' | ')}`)
  await context.close()
  console.log(`${name}: ${failures.length - before} fallos`)
  for (const f of failures.slice(before)) console.log('  FALLO', f)
}
await browser.close()
console.log(`\n${checks} comprobaciones de overflow, ${failures.length} fallos`)
for (const f of failures) console.log('FALLO', f)
process.exit(failures.length ? 1 : 0)
