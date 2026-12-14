import { describe, expect, it } from 'vitest'
import { normalizeCapabilities } from './client'

describe('capacidades del despliegue', () => {
  it('apaga chat y carga cuando health no declara capabilities', () => {
    expect(normalizeCapabilities({ status: 'ok' })).toEqual({ chat: false, upload: 'off' })
    expect(normalizeCapabilities(undefined)).toEqual({ chat: false, upload: 'off' })
  })

  it('conserva solo los valores de upload permitidos', () => {
    expect(normalizeCapabilities({ capabilities: { chat: true, upload: 'catalog' } })).toEqual({ chat: true, upload: 'catalog' })
    expect(normalizeCapabilities({ capabilities: { chat: true, upload: 'unknown' } })).toEqual({ chat: true, upload: 'off' })
  })
})
