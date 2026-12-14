import { describe, expect, it } from 'vitest'
import {
  clampRange, downsampleVisible, envelope, panRange, resizeRange, sampleToTime, timeToSample, zoomRange,
} from './viewport'

describe('ECG viewport math', () => {
  it('converts samples and time with safe bounds', () => {
    expect(sampleToTime(250, 250)).toBe(1)
    expect(timeToSample(-1, 250, 500)).toBe(0)
    expect(timeToSample(9, 250, 500)).toBe(499)
  })

  it('keeps zoom and pan inside the signal', () => {
    expect(zoomRange({ start: 0, end: 999 }, 2, 500, 1000)).toEqual({ start: 250, end: 750 })
    expect(panRange({ start: 250, end: 750 }, -1000, 1000)).toEqual({ start: 0, end: 500 })
    expect(panRange({ start: 250, end: 750 }, 1000, 1000)).toEqual({ start: 499, end: 999 })
    expect(clampRange({ start: -20, end: 2000 }, 1000)).toEqual({ start: 0, end: 999 })
  })

  it('preserves min and max extremes in every visible bucket', () => {
    const signal = [0, 4, 1, -5, 2, 3, 9, 1, -2, 6]
    const points = downsampleVisible(signal, { start: 0, end: signal.length - 1 }, 3)
    expect(points.map(point => point.value)).toEqual(expect.arrayContaining([4, -5, 9]))
    expect(points.length).toBeLessThanOrEqual(6)
  })

  it('builds a deterministic envelope from original samples', () => {
    expect(envelope([0, 4, 9, 1, -5, 2, 3], 2)).toEqual([
      { min: 0, max: 9 }, { min: -5, max: 3 },
    ])
    expect(envelope([0, 0, 8, 0], 4)).toContainEqual({ min: 8, max: 8 })
    expect(envelope([], 4)).toEqual([])
  })

  it('resizes both edges while preserving bounds and minimum width', () => {
    expect(resizeRange({ start: 20, end: 80 }, 'start', 4, 100, 10)).toEqual({ start: 4, end: 80 })
    expect(resizeRange({ start: 20, end: 80 }, 'start', 79, 100, 10)).toEqual({ start: 70, end: 80 })
    expect(resizeRange({ start: 20, end: 80 }, 'end', 96, 100, 10)).toEqual({ start: 20, end: 96 })
    expect(resizeRange({ start: 20, end: 80 }, 'end', 21, 100, 10)).toEqual({ start: 20, end: 30 })
    expect(resizeRange({ start: 0, end: 99 }, 'start', -10, 100, 10)).toEqual({ start: 0, end: 99 })
    expect(resizeRange({ start: 0, end: 99 }, 'end', 140, 100, 10)).toEqual({ start: 0, end: 99 })
    expect(resizeRange({ start: 0, end: 0 }, 'end', 1, 0, 1)).toEqual({ start: 0, end: 0 })
  })
})
