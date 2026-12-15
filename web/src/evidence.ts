import { MEASUREMENT_NAMES, UNKNOWN_MEASUREMENT } from './clinicalLanguage'
import type { Direction, EvidenceItem, Observation, Source }
  from './types'

export interface FeatureDefinition {
  name: string
  unit: string
  definition: string
}

export const FEATURE_DEFINITIONS: Record<string, FeatureDefinition> = {
  mean_rr_seconds: {
    name: MEASUREMENT_NAMES.mean_rr_seconds, unit: 's',
    definition: 'Resume la media de los intervalos RR medidos en el tramo.',
  },
  sdnn_seconds: {
    name: MEASUREMENT_NAMES.sdnn_seconds, unit: 's',
    definition: 'Resume la desviación estándar muestral de los intervalos RR.',
  },
  rmssd_seconds: {
    name: MEASUREMENT_NAMES.rmssd_seconds, unit: 's',
    definition: 'Resume la raíz de la media de las diferencias sucesivas al cuadrado.',
  },
  coefficient_of_variation: {
    name: MEASUREMENT_NAMES.coefficient_of_variation, unit: 'razón (sin unidad)',
    definition: 'Relaciona la desviación estándar de los RR con su media.',
  },
  pnn50: {
    name: MEASUREMENT_NAMES.pnn50, unit: 'fracción (0–1)',
    definition: 'Es la fracción de diferencias sucesivas de RR mayores que 0,05 s.',
  },
  mean_frequency_hz: {
    name: MEASUREMENT_NAMES.mean_frequency_hz, unit: 'Hz',
    definition: 'Resume la frecuencia media de latidos medida en el tramo.',
  },
  mean_rr_samples: {
    name: MEASUREMENT_NAMES.mean_rr_samples, unit: 'muestras',
    definition: 'Resume la media de los intervalos RR expresada en muestras.',
  },
}

export const directionLabels: Record<Direction, string> = {
  support: 'a favor', against: 'en contra', uncertain: 'incierta',
}

export const directionTitles: Record<Direction, string> = {
  support: 'A favor', against: 'En contra', uncertain: 'Incierta',
}

export function groupEvidence(items: EvidenceItem[], direction: Direction) {
  return items.filter(item => item.direction === direction)
}

export function featureDefinition(feature: string): FeatureDefinition {
  return FEATURE_DEFINITIONS[feature] ?? {
    name: UNKNOWN_MEASUREMENT, unit: '', definition: '',
  }
}

export function formatEsAr(value: number | string): string {
  if (typeof value === 'string') return value
  if (!Number.isFinite(value)) return '—'
  const absolute = Math.abs(value)
  const fractionDigits = absolute > 0 && absolute < 0.1 ? 3 : 2
  return new Intl.NumberFormat('es-AR', {
    minimumFractionDigits: fractionDigits, maximumFractionDigits: fractionDigits,
  }).format(value)
}

export function pnn50Percentage(value: number): string {
  return `${formatEsAr(value * 100)} %`
}

export function observationFor(item: EvidenceItem, observations: Observation[]) {
  return item.observation_id ? observations.find(observation => observation.id === item.observation_id) : undefined
}

export function sourceFor(id: string, sources: Source[]) {
  return sources.find(source => source.id === id)
}

export function sourceStatus(source: Source) {
  return source.review_status === 'DOI_VERIFICADO'
    ? { label: 'DOI verificado', note: 'identidad comprobada; contenido y sección no revisados' }
    : { label: 'Pendiente', note: '' }
}

export type SourceCategory = 'Dataset' | 'Guía clínica' | 'Fuente'

export function sourceCategory(source: Pick<Source, 'id' | 'url'>): SourceCategory {
  const identifier = `${source.id} ${source.url}`.toLowerCase()
  if (identifier.includes('physionet') || identifier.includes('d3hm-sf11')) return 'Dataset'
  if (identifier.includes('acc') || identifier.includes('aha') || identifier.includes('esc') || identifier.includes('ehae176')) return 'Guía clínica'
  return 'Fuente'
}

export function modelClassLabel(target: string): string {
  const normalized = target.trim().toUpperCase().replace(/[-_ ]/g, '')
  return ['A', 'AF', 'FA', 'ATRIALFIBRILLATION'].includes(normalized) ? 'FA (A)' : target
}

export function locatorIsInterval(item: EvidenceItem): boolean {
  const locator = item.locator
  if (!locator) return false
  if (locator.kind === 'signal') return locator.end_sample > locator.start_sample
  return locator.kind === 'time_window' && locator.end > locator.start
}
