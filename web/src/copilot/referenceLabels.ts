import { humanizeText, isKnownMeasurement, measurementName } from '../clinicalLanguage'
import type { CaseData, EvidenceItem } from '../types'

const MAX_LABEL = 60
const clip = (text: string) => text.length > MAX_LABEL ? `${text.slice(0, MAX_LABEL - 1)}…` : text

/** Etiqueta legible de una evidencia para chips; nunca muestra el id interno. */
export function evidenceChipLabel(item: EvidenceItem, data: Pick<CaseData, 'observations'>): string {
  const feature = item.contribution?.feature
  if (feature && isKnownMeasurement(feature)) return measurementName(feature)
  const code = data.observations.find(observation => observation.id === item.observation_id)?.code
  if (code && isKnownMeasurement(code)) return measurementName(code)
  if (item.id === 'ev-quality') return humanizeText(item.id)
  return clip(humanizeText(item.claim))
}

export function sourceChipLabel(id: string, data: Pick<CaseData, 'sources'>): string {
  const title = data.sources.find(source => source.id === id)?.title
  return title ? clip(title) : 'Fuente del análisis'
}
