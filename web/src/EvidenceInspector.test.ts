import { describe, expect, it } from 'vitest'
import { parseLocator } from './api/contracts'
import { FIXTURES } from './fixtures'
import {
  FEATURE_DEFINITIONS, featureDefinition, formatEsAr, groupEvidence,
  pnn50Percentage, sourceCategory, sourceStatus,
} from './evidence'

describe('evidence presentation contract', () => {
  it('maps every supported feature to its screen name and unit', () => {
    expect(Object.keys(FEATURE_DEFINITIONS)).toEqual([
      'mean_rr_seconds', 'sdnn_seconds', 'rmssd_seconds', 'coefficient_of_variation',
      'pnn50', 'mean_frequency_hz', 'mean_rr_samples',
    ])
    expect(featureDefinition('mean_rr_seconds')).toMatchObject({ name: 'Intervalo R-R promedio', unit: 's' })
    expect(featureDefinition('sdnn_seconds')).toMatchObject({ name: 'Desviación estándar de los intervalos detectados', unit: 's' })
    expect(featureDefinition('pnn50')).toMatchObject({ unit: 'fracción (0–1)' })
  })

  it('formats numbers for es-AR and keeps pnn50 as a fraction', () => {
    expect(formatEsAr(0.38)).toBe('0,38')
    expect(formatEsAr(0.012)).toBe('0,012')
    expect(pnn50Percentage(0.38)).toBe('38,00 %')
  })

  it('labels verified and pending sources without inventing content', () => {
    const verified = FIXTURES[0].sources[0]
    const pending = { ...verified, review_status: 'PENDIENTE' }
    expect(sourceStatus(verified)).toEqual({ label: 'DOI verificado', note: 'identidad comprobada; contenido y sección no revisados' })
    expect(sourceStatus(pending)).toEqual({ label: 'Pendiente', note: '' })
  })

  it('classifies the catalog source by its declared id or URL', () => {
    expect(sourceCategory(FIXTURES[0].sources[0])).toBe('Dataset')
    expect(sourceCategory(FIXTURES[0].sources[1])).toBe('Guía clínica')
    expect(sourceCategory(FIXTURES[0].sources[2])).toBe('Guía clínica')
  })

  it('groups evidence by its declared direction', () => {
    const items = FIXTURES[0].evidence
    expect(groupEvidence(items, 'support')).toHaveLength(0)
    expect(groupEvidence(items, 'against').map(item => item.id)).toEqual(['ev-support'])
    expect(groupEvidence(items, 'uncertain').map(item => item.id)).toEqual(['ev-uncertain'])
  })
})

describe('core contract parsing', () => {
  it('parses the tagged signal locator used by the ECG viewer', () => {
    expect(parseLocator({ kind: 'signal', channel: 'lead-I', start_sample: 10, end_sample: 42, sampling_hz: 250 })).toEqual({ kind: 'signal', channel: 'lead-I', start_sample: 10, end_sample: 42, sampling_hz: 250 })
  })

  it('rejects an untagged locator', () => {
    expect(() => parseLocator({ start_sample: 1, end_sample: 2 })).toThrow('kind')
  })
})
