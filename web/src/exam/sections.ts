import type { Direction, EvidenceItem, Observation } from '../types'
import type { SampleRange } from './viewport'

export type RhythmClass = 'longer' | 'shorter' | 'typical' | 'unknown'

export interface SectionFocus {
  id: string
  label: string
  range: SampleRange
  rrSeconds?: number
  meanRrSeconds?: number
  deviationSeconds?: number
  zScore?: number
  rhythmClass: RhythmClass
}

export interface EcgSection extends SectionFocus {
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
  if (typeof options === 'number') return { signalLength: options, samplingHz: samplingHz ?? 1 }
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

function numericValue(observation: Observation | undefined) {
  if (!observation) return undefined
  const value = typeof observation.value === 'number' ? observation.value : Number(observation.value)
  return Number.isFinite(value) ? value : undefined
}

function valueInSeconds(observation: Observation | undefined, samplingHz: number) {
  const value = numericValue(observation)
  if (value === undefined) return undefined
  const unit = observation?.unit.toLowerCase() ?? ''
  if (unit.includes('sample') || unit.includes('muestra')) return value / Math.max(1, samplingHz)
  if (unit === 'ms' || unit.includes('millisecond') || unit.includes('milisegundo')) return value / 1000
  return value
}

function sampleStandardDeviation(values: number[]) {
  if (values.length < 2) return undefined
  const mean = values.reduce((sum, value) => sum + value, 0) / values.length
  const variance = values.reduce((sum, value) => sum + (value - mean) ** 2, 0) / (values.length - 1)
  return Math.sqrt(variance)
}

function classifyRhythm(zScore: number | undefined): RhythmClass {
  if (zScore === undefined || !Number.isFinite(zScore)) return 'unknown'
  if (zScore > 1) return 'longer'
  if (zScore < -1) return 'shorter'
  return 'typical'
}

export function overlappingEvidence(section: Pick<EcgSection, 'range'>, evidence: EvidenceItem[]) {
  return evidence.filter(item => {
    const locator = item.locator
    return locator?.kind === 'signal'
      && locator.end_sample >= locator.start_sample
      && locator.start_sample <= section.range.end
      && locator.end_sample >= section.range.start
  })
}

function fallbackSections(options: SectionOptions): EcgSection[] {
  const maximum = Math.max(0, options.signalLength - 1)
  if (options.signalLength <= 0) return []
  const windowSize = Math.max(1, Math.round((options.fallbackSeconds ?? 2) * Math.max(1, options.samplingHz)))
  const sections: EcgSection[] = []
  for (let start = 0, index = 1; start <= maximum; start += windowSize, index += 1) {
    const range = { start, end: Math.min(maximum, start + windowSize - 1) }
    sections.push({ id: `fallback-${index}`, label: `Tramo ${index}`, range, rhythmClass: 'unknown', durationSeconds: durationFor(range, options.samplingHz) })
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
    if (item.observation_id && !evidenceByObservation.has(item.observation_id)) evidenceByObservation.set(item.observation_id, item)
  }
  const rrObservations = observations.filter(observation => observation.code === 'rr_interval')
  const rrValues = rrObservations
    .map(observation => valueInSeconds(observation, resolved.samplingHz))
    .filter((value): value is number => value !== undefined)
  const aggregateMean = valueInSeconds(observations.find(observation => observation.code === 'mean_rr_seconds'), resolved.samplingHz)
  const aggregateSdnn = valueInSeconds(observations.find(observation => observation.code === 'sdnn_seconds'), resolved.samplingHz)
  const meanRrSeconds = aggregateMean ?? (rrValues.length > 0 ? rrValues.reduce((sum, value) => sum + value, 0) / rrValues.length : undefined)
  const sdnnSeconds = aggregateSdnn ?? sampleStandardDeviation(rrValues)
  const rrSections = observations
    .map((observation, index) => ({ observation, index, range: observation.code === 'rr_interval' ? validRange(observation, resolved.signalLength) : undefined }))
    .filter((entry): entry is { observation: Observation; index: number; range: SampleRange } => Boolean(entry.range))
    .sort((left, right) => left.range.start - right.range.start || left.index - right.index)
    .map(({ observation, range }, index) => {
      const item = evidenceByObservation.get(observation.id)
      const rrSeconds = valueInSeconds(observation, resolved.samplingHz)
      const deviationSeconds = rrSeconds !== undefined && meanRrSeconds !== undefined ? rrSeconds - meanRrSeconds : undefined
      const zScore = deviationSeconds !== undefined && sdnnSeconds !== undefined && sdnnSeconds > 0 ? deviationSeconds / sdnnSeconds : undefined
      return {
        id: observation.id,
        label: `Tramo ${index + 1}`,
        range,
        rrSeconds,
        meanRrSeconds,
        deviationSeconds,
        zScore,
        rhythmClass: classifyRhythm(zScore),
        observation,
        evidence: item,
        direction: item?.direction,
        durationSeconds: durationFor(range, resolved.samplingHz),
      }
    })
  return rrSections.length > 0 ? rrSections : fallbackSections(resolved)
}
