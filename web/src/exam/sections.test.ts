import { describe, expect, it } from 'vitest'
import type { EvidenceItem, Observation } from '../types'
import { deriveSections } from './sections'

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
