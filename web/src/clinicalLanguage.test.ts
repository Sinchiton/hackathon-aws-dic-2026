import { describe, expect, it } from 'vitest'
import { ABSTENTION_COPY, RESULT_COPY, UNKNOWN_MEASUREMENT, abstentionCopy, humanizeText, measurementName } from './clinicalLanguage'

describe('clinicalLanguage', () => {
  it('traduce mediciones conocidas y nunca muestra un código desconocido', () => {
    expect(measurementName('mean_rr_seconds')).toBe('Intervalo R-R promedio')
    expect(measurementName('nueva_medicion_x')).toBe(UNKNOWN_MEASUREMENT)
  })

  it('reemplaza códigos internos dentro de texto libre', () => {
    const text = humanizeText('La feature mean_rr_seconds y RawScore en ev-quality con insufficient_beats.')
    expect(text).not.toMatch(/mean_rr_seconds|RawScore|ev-quality|insufficient_beats/)
    expect(text).toContain('Intervalo R-R promedio')
  })

  it('no usa porcentajes ni probabilidad en el resultado principal', () => {
    for (const copy of Object.values(RESULT_COPY)) expect(Object.values(copy).join(' ')).not.toMatch(/%|probabilidad/i)
  })

  it('no afirma adquisición defectuosa ante pocos latidos y cubre todos los motivos', () => {
    expect(ABSTENTION_COPY.insufficient_beats.explanation).toMatch(/no implica que la adquisición/)
    expect(abstentionCopy('futuro').label).toBe('Motivo no descrito')
    expect(Object.keys(ABSTENTION_COPY)).toHaveLength(5)
  })
})
