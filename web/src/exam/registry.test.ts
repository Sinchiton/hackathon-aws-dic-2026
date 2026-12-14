import { describe, expect, it } from 'vitest'
import { isImplementedModality, rendererForModality } from './registry'

describe('exam renderer registry', () => {
  it('selects ECG and leaves future modalities explicit', () => {
    expect(rendererForModality('ECG')).toBe('ecg')
    expect(isImplementedModality('ECG')).toBe(true)
    expect(rendererForModality('imagen')).toBe('future')
    expect(rendererForModality('tabla')).toBe('future')
    expect(rendererForModality('texto')).toBe('future')
    expect(rendererForModality('desconocida')).toBeUndefined()
  })
})
