import { describe, expect, it } from 'vitest'
import { downsampleSignal } from './SignalChart'

describe('signal chart downsampling', () => {
  it('keeps bucket extrema and original locator indices', () => {
    const signal = [0, 4, 1, -5, 2, 3, 9, 1, -2, 6]
    const points = downsampleSignal(signal, 3, [{ start_sample: 4, end_sample: 8 }])
    expect(points.map(point => point.sampleIndex)).toContain(1)
    expect(points.map(point => point.sampleIndex)).toContain(3)
    expect(points.map(point => point.sampleIndex)).toEqual(expect.arrayContaining([4, 8]))
    expect(points.map(point => point.value)).toEqual(expect.arrayContaining([4, -5, 9]))
  })

  it('does not allocate more buckets than samples', () => {
    expect(downsampleSignal([1, 2], 100)).toHaveLength(2)
  })
})
