import { describe, expect, it } from 'vitest'
import { FIXTURES } from '../fixtures'
import { evidenceChipLabel, sourceChipLabel } from './referenceLabels'

describe('etiquetas de referencias del chat', () => {
  const data = FIXTURES[0]
  it('no muestra ids internos en las evidencias', () => {
    for (const item of data.evidence) {
      const label = evidenceChipLabel(item, data)
      expect(label).not.toMatch(/\bev-|mean_rr_seconds|sdnn_seconds|RawScore/)
      expect(label.length).toBeGreaterThan(0)
    }
  })
  it('traduce una medición conocida y usa el título de la fuente', () => {
    const support = data.evidence.find(item => item.contribution?.feature === 'mean_rr_seconds')!
    expect(evidenceChipLabel(support, data)).toBe('Intervalo R-R promedio')
    expect(sourceChipLabel(data.sources[0].id, data)).toBe(data.sources[0].title.slice(0, 60))
    expect(sourceChipLabel('src-inexistente', data)).toBe('Fuente del análisis')
  })
})
