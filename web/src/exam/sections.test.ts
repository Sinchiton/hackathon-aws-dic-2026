import { describe, expect, it } from 'vitest'
import type { EvidenceItem, Observation } from '../types'
import { deriveSections, overlappingEvidence } from './sections'

const locator = (start: number, end: number) => ({
  kind: 'signal' as const, channel: 'lead-I', start_sample: start, end_sample: end, sampling_hz: 250,
})

const observation = (id: string, start: number, end: number): Observation => ({
  id, code: 'rr_interval', value: end - start, unit: 'samples', quality: 'good', locator: locator(start, end),
})

const evidence = (id: string, observationId: string, direction: EvidenceItem['direction']): EvidenceItem => ({
  id, observation_id: observationId, claim: id, direction, method: 'test@v1', source_ids: [], limitations: [],
})

describe('derivación de secciones ECG', () => {
  it('calcula métricas RR locales aunque las evidencias sean globales', () => {
    const observations: Observation[] = [
      { id: 'obs-rr-0', code: 'rr_interval', value: 0.79, unit: 's', quality: 'good', locator: locator(175, 412) },
      { id: 'obs-rr-1', code: 'rr_interval', value: 0.70, unit: 's', quality: 'good', locator: locator(500, 737) },
      { id: 'obs-rr-2', code: 'rr_interval', value: 0.61, unit: 's', quality: 'good', locator: locator(850, 1057) },
      { id: 'obs-mean', code: 'mean_rr_seconds', value: 0.70, unit: 's', quality: 'good', locator: locator(0, 5259) },
      { id: 'obs-sdnn', code: 'sdnn_seconds', value: 0.04, unit: 's', quality: 'good', locator: locator(0, 5259) },
    ]
    const globalEvidence: EvidenceItem[] = [
      { id: 'ev-quality', locator: locator(0, 5259), claim: 'calidad global', direction: 'uncertain', method: 'test@v1', source_ids: [], limitations: [] },
      { id: 'ev-feature', locator: locator(175, 5187), claim: 'feature global', direction: 'support', method: 'test@v1', source_ids: [], limitations: [] },
    ]
    const result = deriveSections(observations, globalEvidence, { signalLength: 5260, samplingHz: 250 })
    expect(result.map(section => section.rrSeconds)).toEqual([0.79, 0.7, 0.61])
    expect(result[0].meanRrSeconds).toBeCloseTo(0.7)
    expect(result[0].deviationSeconds).toBeCloseTo(0.09)
    expect(result[0].rhythmClass).toBe('longer')
    expect(result[2].rhythmClass).toBe('shorter')
    expect(overlappingEvidence(result[0], globalEvidence)).toHaveLength(2)
    expect(overlappingEvidence(result[2], globalEvidence).map(item => item.id)).toEqual(['ev-quality', 'ev-feature'])
  })

  it('calcula promedio y SDNN desde RR cuando faltan agregados', () => {
    const result = deriveSections([
      { ...observation('rr-1', 0, 10), value: 0.6, unit: 's' },
      { ...observation('rr-2', 20, 30), value: 0.8, unit: 's' },
    ], [], { signalLength: 100, samplingHz: 100 })
    expect(result[0].meanRrSeconds).toBeCloseTo(0.7)
    expect(result[0].deviationSeconds).toBeCloseTo(-0.1)
    expect(result[0].zScore).toBeCloseTo(-0.7071, 3)
    expect(result[0].rhythmClass).toBe('typical')
  })

  it('marca sin medición cuando no hay RR', () => {
    const result = deriveSections([], [], { signalLength: 100, samplingHz: 100 })
    expect(result[0].rhythmClass).toBe('unknown')
    expect(result[0].rrSeconds).toBeUndefined()
    expect(result[0].meanRrSeconds).toBeUndefined()
    expect(result[0].zScore).toBeUndefined()
  })

  it('deriva un tramo por observación RR y conserva el rango', () => {
    const result = deriveSections([observation('rr-1', 20, 80)], [], { signalLength: 200, samplingHz: 250 })
    expect(result).toHaveLength(1)
    expect(result[0].range).toEqual({ start: 20, end: 80 })
    expect(result[0].durationSeconds).toBeCloseTo(0.24)
  })

  it('usa ventanas de aproximadamente dos segundos cuando no hay RR', () => {
    const result = deriveSections([], [], { signalLength: 1000, samplingHz: 250 })
    expect(result.map(section => section.label)).toEqual(['Tramo 1', 'Tramo 2'])
    expect(result[0].range).toEqual({ start: 0, end: 499 })
    expect(result[1].range).toEqual({ start: 500, end: 999 })
  })

  it('asocia evidencia por observation_id y expone su dirección', () => {
    const item = evidence('ev-1', 'rr-1', 'against')
    const result = deriveSections([observation('rr-1', 10, 70)], [item], { signalLength: 100, samplingHz: 100 })
    expect(result[0].evidence).toBe(item)
    expect(result[0].direction).toBe('against')
  })

  it('conserva tramos RR solapados como secciones independientes', () => {
    const result = deriveSections([
      observation('rr-2', 40, 100),
      observation('rr-1', 0, 60),
    ], [], { signalLength: 200, samplingHz: 100 })
    expect(result.map(section => section.id)).toEqual(['rr-1', 'rr-2'])
    expect(result.map(section => section.range)).toEqual([{ start: 0, end: 60 }, { start: 40, end: 100 }])
  })
})
