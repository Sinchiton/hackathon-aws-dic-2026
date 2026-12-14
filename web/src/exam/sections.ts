import type { Direction, EvidenceItem, Observation } from '../types'
import type { SampleRange } from './viewport'

export interface EcgSection {
  id: string
  label: string
  range: SampleRange
  observation?: Observation
  evidence?: EvidenceItem
  direction?: Direction
  durationSeconds: number
}

export interface SectionOptions {
  signalLength: number
  samplingHz: number
  fallbackSeconds?: number
}

function normalizeOptions(options: SectionOptions | number, samplingHz?: number): SectionOptions {
  if (typeof options === 'number') {
    return { signalLength: options, samplingHz: samplingHz ?? 1 }
  }
  return options
}

function validRange(observation: Observation, signalLength: number): SampleRange | undefined {
  if (observation.locator.kind !== 'signal') return undefined
  if (signalLength <= 0) return undefined
  if (!Number.isFinite(observation.locator.start_sample) || !Number.isFinite(observation.locator.end_sample)) return undefined
  if (observation.locator.end_sample < observation.locator.start_sample) return undefined
  const maximum = Math.max(0, signalLength - 1)
  const start = Math.min(maximum, Math.max(0, Math.floor(observation.locator.start_sample)))
  const end = Math.min(maximum, Math.max(start, Math.floor(observation.locator.end_sample)))
  return { start, end }
}

function durationFor(range: SampleRange, samplingHz: number) {
  return (range.end - range.start) / Math.max(1, samplingHz)
}

function fallbackSections(options: SectionOptions): EcgSection[] {
  const maximum = Math.max(0, options.signalLength - 1)
  if (options.signalLength <= 0) return []
  const windowSize = Math.max(1, Math.round((options.fallbackSeconds ?? 2) * Math.max(1, options.samplingHz)))
  const sections: EcgSection[] = []
  for (let start = 0, index = 1; start <= maximum; start += windowSize, index += 1) {
    const range = { start, end: Math.min(maximum, start + windowSize - 1) }
    sections.push({
      id: `fallback-${index}`,
      label: `Tramo ${index}`,
      range,
      durationSeconds: durationFor(range, options.samplingHz),
    })
  }
  return sections
}

export function deriveSections(
  observations: Observation[],
  evidence: EvidenceItem[],
  options: SectionOptions | number,
  samplingHz?: number,
): EcgSection[] {
  const resolved = normalizeOptions(options, samplingHz)
  const evidenceByObservation = new Map<string, EvidenceItem>()
  for (const item of evidence) {
    if (item.observation_id && !evidenceByObservation.has(item.observation_id)) {
      evidenceByObservation.set(item.observation_id, item)
    }
  }
  const rrSections = observations
    .map((observation, index) => ({ observation, index, range: observation.code === 'rr_interval' ? validRange(observation, resolved.signalLength) : undefined }))
    .filter((entry): entry is { observation: Observation; index: number; range: SampleRange } => Boolean(entry.range))
    .sort((left, right) => left.range.start - right.range.start || left.index - right.index)
    .map(({ observation, range }, index) => {
      const item = evidenceByObservation.get(observation.id)
      return {
        id: observation.id,
        label: `Tramo ${index + 1}`,
        range,
        observation,
        evidence: item,
        direction: item?.direction,
        durationSeconds: durationFor(range, resolved.samplingHz),
      }
    })
  return rrSections.length > 0 ? rrSections : fallbackSections(resolved)
}
