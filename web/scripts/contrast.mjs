import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

const tokenPath = fileURLToPath(new URL('../src/styles/tokens.css', import.meta.url))
const css = readFileSync(tokenPath, 'utf8')
const tokens = Object.fromEntries([...css.matchAll(/(--color-[\w-]+):\s*(#[0-9A-Fa-f]{6})/g)].map(match => [match[1], match[2]]))

function rgb(hex) {
  return [1, 3, 5].map(offset => Number.parseInt(hex.slice(offset, offset + 2), 16) / 255)
}

function linear(channel) {
  return channel <= 0.03928 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4
}

function luminance(hex) {
  const [r, g, b] = rgb(hex).map(linear)
  return 0.2126 * r + 0.7152 * g + 0.0722 * b
}

function ratio(foreground, background) {
  const light = Math.max(luminance(foreground), luminance(background))
  const dark = Math.min(luminance(foreground), luminance(background))
  return (light + 0.05) / (dark + 0.05)
}

const pairs = [
  ['texto', '--color-foreground', '--color-background', 4.5],
  ['texto', '--color-muted', '--color-background', 4.5],
  ['texto', '--color-foreground', '--color-surface', 4.5],
  ['texto', '--color-muted', '--color-surface', 4.5],
  ['texto', '--color-muted', '--color-surface-secondary', 4.5],
  ['texto', '--color-primary', '--color-surface', 4.5],
  ['texto', '--color-primary-strong', '--color-primary-soft', 4.5],
  ['texto', '--color-on-primary', '--color-primary', 4.5],
  ['texto', '--color-warning', '--color-warning-soft', 4.5],
  ['texto', '--color-warning', '--color-surface', 4.5],
  ['texto', '--color-error', '--color-surface', 4.5],
  ['texto', '--color-information', '--color-surface', 4.5],
  ['UI', '--color-primary', '--color-background', 3],
  ['UI', '--color-border', '--color-surface', 1.1],
]

let failed = false
console.log('tipo\tforeground\tbackground\trazón\tmínimo\testado')
for (const [kind, foreground, background, minimum] of pairs) {
  const value = ratio(tokens[foreground], tokens[background])
  const pass = value >= minimum
  failed ||= !pass
  console.log(`${kind}\t${foreground}\t${background}\t${value.toFixed(2)}:1\t${minimum}:1\t${pass ? 'OK' : 'FALLA'}`)
}

if (failed) process.exitCode = 1
