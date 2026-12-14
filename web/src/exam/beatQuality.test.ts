import { describe, expect, it } from 'vitest'
import { beatQuality } from './beatQuality'

describe('calidad de latidos detectados', () => {
  it('marca A03081 por densidad baja y concentración final', () => {
    const quality = beatQuality([5118, 5303, 5462], 5634, 300)
    expect(quality.density).toBeCloseTo(0.1597, 3)
    expect(quality.lastPeakShare).toBe(1)
    expect(quality.warn).toBe(true)
    expect(quality.reasons).toHaveLength(2)
  })

  it('no avisa en un registro regular con unos veinte picos distribuidos', () => {
    const quality = beatQuality(Array.from({ length: 20 }, (_, index) => index * 300 + 100), 6000, 300)
    expect(quality.density).toBe(1)
    expect(quality.lastPeakShare).toBeLessThan(1)
    expect(quality.warn).toBe(false)
    expect(quality.reasons).toEqual([])
  })

  it('expone con honestidad cero, un pico y señal vacía', () => {
    expect(beatQuality([], 3000, 300)).toMatchObject({ density: 0, lastPeakShare: 0, warn: true })
    expect(beatQuality([2], 10, 1).warn).toBe(true)
    expect(beatQuality([], 0, 300)).toMatchObject({ density: 0, lastPeakShare: 0, warn: true })
  })
})
