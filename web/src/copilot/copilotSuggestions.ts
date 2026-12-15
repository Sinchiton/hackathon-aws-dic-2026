import type { EvidenceItem } from '../types'

const DEFAULT_SUGGESTIONS = [
  '¿Por qué se señaló el patrón?',
  '¿Qué factores contradicen la clasificación?',
  '¿Qué significa esta medición?',
  '¿Dónde está la evidencia?',
  '¿Qué literatura la contextualiza?',
  '¿Qué no puede concluir el sistema?',
] as const

const FOCUS_SUGGESTIONS = [
  '¿Cómo influye este tramo en el resultado?',
  '¿Qué limita esta medición?',
  '¿Qué otra evidencia puede contradecir este tramo?',
] as const

const SECTION_SUGGESTIONS = [
  '¿Es este intervalo RR más largo o más corto que el resto del registro?',
  '¿Cómo influye la variabilidad del registro en el resultado?',
  '¿Qué limita interpretar este tramo?',
] as const

export function copilotSuggestions(focus?: EvidenceItem, sectionContext?: string): readonly string[] {
  if (sectionContext) return SECTION_SUGGESTIONS
  return focus ? FOCUS_SUGGESTIONS : DEFAULT_SUGGESTIONS
}
