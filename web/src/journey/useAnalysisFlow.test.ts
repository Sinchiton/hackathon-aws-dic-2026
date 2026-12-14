import { describe, expect, it } from 'vitest'
import { isCurrentResponse, parseHash, transition } from './useAnalysisFlow'

describe('ruteo y máquina de estados del recorrido', () => {
  it('parsea las rutas públicas y rechaza IDs fuera de allowlist', () => {
    expect(parseHash('#/')).toEqual({ kind: 'home' })
    expect(parseHash('#/nuevo')).toEqual({ kind: 'intake' })
    expect(parseHash('#/caso/case-regular')).toEqual({ kind: 'case', caseId: 'case-regular' })
    expect(parseHash('#/caso/no-permitido')).toMatchObject({ kind: 'intake' })
  })

  it('aplica solo transiciones válidas', () => {
    expect(transition('intake', 'SELECT_CASE')).toBe('validating')
    expect(transition('validating', 'BEGIN_ANALYSIS')).toBe('analyzing')
    expect(transition('analyzing', 'CANCEL')).toBe('validating')
    expect(transition('analyzing', 'RESOLVE')).toBe('result')
    expect(transition('analyzing', 'FAIL')).toBe('error')
  })

  it('descarta respuestas abortadas, de otra petición o de otro caso', () => {
    const controller = new AbortController()
    expect(isCurrentResponse(2, 2, 'case-regular', 'case-regular', controller.signal)).toBe(true)
    expect(isCurrentResponse(1, 2, 'case-regular', 'case-regular', controller.signal)).toBe(false)
    expect(isCurrentResponse(2, 2, 'case-regular', 'case-noisy', controller.signal)).toBe(false)
    controller.abort()
    expect(isCurrentResponse(2, 2, 'case-regular', 'case-regular', controller.signal)).toBe(false)
  })
})
