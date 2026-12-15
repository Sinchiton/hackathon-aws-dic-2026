import type { AbstainReason, RecommendationAction } from './types'

// Único lugar con la traducción de códigos internos a lenguaje médico en español neutro.
// Los códigos del backend no cambian; solo se muestran traducidos en la vista principal.

export const UNKNOWN_MEASUREMENT = 'Medición no descrita'
export const UNKNOWN_REASON = 'Motivo no descrito'

export const MEASUREMENT_NAMES: Record<string, string> = {
  mean_rr_seconds: 'Intervalo R-R promedio',
  sdnn_seconds: 'Desviación estándar de los intervalos detectados',
  rmssd_seconds: 'Variabilidad entre intervalos consecutivos',
  coefficient_of_variation: 'Variabilidad relativa de los intervalos',
  pnn50: 'Proporción de diferencias consecutivas superiores a 50 ms',
  mean_frequency_hz: 'Frecuencia media de latidos',
  mean_rr_samples: 'Intervalo R-R promedio (en muestras)',
}

const TERM_NAMES: Record<string, string> = {
  ...MEASUREMENT_NAMES,
  atrial_fibrillation: 'Fibrilación auricular',
  insufficient_beats: 'Detección insuficiente de latidos',
  'ev-quality': 'Evaluación de calidad de la señal',
  RawScore: 'Puntuación no calibrada del modelo',
  raw_score: 'Puntuación no calibrada del modelo',
  ROUTINE_REVIEW: 'Revisión habitual del trazado',
  REVIEW: 'Revisión del patrón señalado',
  REACQUIRE_FOR_REVIEW: 'Verificar la adquisición y considerar una nueva captura',
  INDETERMINATE: 'Resultado indeterminado',
}

/** Nombre clínico de una medición; un código desconocido nunca se muestra crudo. */
export function measurementName(code: string): string {
  return MEASUREMENT_NAMES[code] ?? UNKNOWN_MEASUREMENT
}

export function isKnownMeasurement(code: string): boolean {
  return code in MEASUREMENT_NAMES
}

const TERM_PATTERN = new RegExp(`(?<![\\w-])(${Object.keys(TERM_NAMES).sort((a, b) => b.length - a.length).join('|')})(?![\\w-])`, 'g')

/** Reemplaza códigos internos conocidos dentro de texto libre (narración, afirmaciones). */
export function humanizeText(text: string): string {
  return text.replace(TERM_PATTERN, term => TERM_NAMES[term] ?? term)
}

export interface ResultCopy {
  title: string
  explanation: string
  action: string
  limitation: string
}

export const RESULT_COPY: Record<RecommendationAction, ResultCopy> = {
  REVIEW: {
    title: 'Patrón compatible con fibrilación auricular señalado.',
    explanation: 'El modelo experimental ha identificado características asociadas con su clase objetivo.',
    action: 'Revisar las mediciones señaladas y contrastarlas con el trazado original.',
    limitation: 'Requiere confirmación profesional.',
  },
  ROUTINE_REVIEW: {
    title: 'Patrón de fibrilación auricular no detectado por el modelo.',
    explanation: 'El clasificador no ha señalado las características de su clase objetivo.',
    action: 'Continuar con la revisión habitual.',
    limitation: 'No descarta otras arritmias ni enfermedades.',
  },
  INDETERMINATE: {
    title: 'Resultado indeterminado.',
    explanation: 'Las mediciones no permiten señalar ni descartar el patrón.',
    action: 'Revisión profesional del trazado original.',
    limitation: 'No equivale a un diagnóstico.',
  },
  REACQUIRE_FOR_REVIEW: {
    title: 'Examen no concluyente.',
    explanation: 'Con las mediciones disponibles no se emite una conclusión.',
    action: 'Verificar la adquisición y considerar una nueva captura.',
    limitation: 'La señal no permite emitir una conclusión.',
  },
}

export interface AbstentionCopy { label: string; explanation: string; action: string }

export const ABSTENTION_COPY: Record<AbstainReason, AbstentionCopy> = {
  insufficient_beats: {
    label: 'Detección insuficiente de latidos',
    explanation: 'El detector no encontró suficientes latidos. Puede deberse al algoritmo de detección y no implica que la adquisición haya sido defectuosa.',
    action: 'Revisar el trazado original; si persiste, considerar una nueva captura.',
  },
  noise: {
    label: 'Calidad de señal limitada',
    explanation: 'La señal tiene ruido que impide medir con fiabilidad.',
    action: 'Verificar la adquisición y considerar una nueva captura.',
  },
  missing_variables: {
    label: 'Mediciones incompletas o incoherentes',
    explanation: 'Falta una medición necesaria para evaluar el registro.',
    action: 'Revisar el trazado original.',
  },
  out_of_domain: {
    label: 'Fuera del dominio evaluado',
    explanation: 'El registro está fuera de las condiciones para las que se evaluó el modelo.',
    action: 'Interpretar el trazado con criterio profesional.',
  },
  error: {
    label: 'Formato incompatible o error de procesamiento',
    explanation: 'No se pudo completar el análisis de este registro.',
    action: 'Comprobar el formato del registro e intentar de nuevo.',
  },
}

export function abstentionCopy(reason?: string): AbstentionCopy {
  const known = reason ? ABSTENTION_COPY[reason as AbstainReason] : undefined
  return known ?? { label: UNKNOWN_REASON, explanation: 'No se emite conclusión para este registro.', action: 'Revisar el trazado original.' }
}

export const SCORE_LABEL = 'Puntuación no calibrada del modelo'
export const SCORE_NOTE = 'No es una probabilidad ni un porcentaje: 0,29 no equivale a 29 %.'
