export interface ChartPoint { sampleIndex: number; value: number }

export interface SampleRange { start: number; end: number }

export interface EnvelopeBucket { min: number; max: number }

export function clampRange(range: SampleRange, length: number): SampleRange {
  const max = Math.max(0, length - 1)
  const start = Math.min(Math.max(0, range.start), max)
  const end = Math.min(Math.max(start, range.end), max)
  return { start, end: Math.max(start + (length > 1 ? 1 : 0), end) > max ? max : end }
}

export function envelope(signal: number[], buckets: number): EnvelopeBucket[] {
  if (!signal.length || buckets <= 0) return []
  const bucketCount = Math.max(1, Math.min(Math.floor(buckets), signal.length))
  const result: EnvelopeBucket[] = []
  for (let bucket = 0; bucket < bucketCount; bucket += 1) {
    const start = Math.floor(bucket * signal.length / bucketCount)
    const end = Math.max(start + 1, Math.floor((bucket + 1) * signal.length / bucketCount))
    let min = signal[start]
    let max = signal[start]
    for (let index = start + 1; index < Math.min(signal.length, end); index += 1) {
      min = Math.min(min, signal[index])
      max = Math.max(max, signal[index])
    }
    result.push({ min, max })
  }
  return result
}

export function sampleToTime(sample: number, samplingHz: number) {
  return samplingHz > 0 ? sample / samplingHz : 0
}

export function timeToSample(time: number, samplingHz: number, length: number) {
  const max = Math.max(0, length - 1)
  return Math.min(max, Math.max(0, Math.round(time * samplingHz)))
}

export function zoomRange(range: SampleRange, factor: number, anchor: number, length: number): SampleRange {
  if (length <= 1) return { start: 0, end: 0 }
  const safeFactor = Math.min(8, Math.max(0.125, factor))
  const width = Math.max(1, range.end - range.start)
  const nextWidth = Math.min(Math.max(1, length - 1), Math.round(width / safeFactor))
  const ratio = width === 0 ? 0.5 : (anchor - range.start) / width
  const start = Math.round(anchor - nextWidth * ratio)
  return panRange({ start, end: start + nextWidth }, 0, length)
}

export function panRange(range: SampleRange, delta: number, length: number): SampleRange {
  if (length <= 1) return { start: 0, end: 0 }
  const width = range.end - range.start
  const maxStart = Math.max(0, length - 1 - width)
  const start = Math.min(maxStart, Math.max(0, range.start + delta))
  return { start, end: Math.min(length - 1, start + width) }
}

export function resizeRange(
  range: SampleRange,
  edge: 'start' | 'end',
  sample: number,
  length: number,
  minWidth: number,
): SampleRange {
  if (length <= 1) return { start: 0, end: 0 }
  const bounded = clampRange(range, length)
  const maximumWidth = length - 1
  const requiredWidth = Math.min(maximumWidth, Math.max(0, Math.round(minWidth)))
  let start = bounded.start
  let end = bounded.end
  if (end - start < requiredWidth) {
    end = Math.min(maximumWidth, start + requiredWidth)
    start = Math.max(0, end - requiredWidth)
  }
  const nextSample = Math.min(maximumWidth, Math.max(0, Math.round(sample)))
  if (edge === 'start') start = Math.min(nextSample, end - requiredWidth)
  else end = Math.max(nextSample, start + requiredWidth)
  return { start: Math.max(0, start), end: Math.min(maximumWidth, end) }
}

export function downsampleVisible(
  signal: number[],
  range: SampleRange,
  targetPoints: number,
  markers: number[] = [],
): ChartPoint[] {
  if (!signal.length) return []
  const start = Math.min(signal.length - 1, Math.max(0, Math.floor(range.start)))
  const end = Math.min(signal.length - 1, Math.max(start, Math.ceil(range.end)))
  const bucketCount = Math.max(1, Math.min(Math.floor(targetPoints), end - start + 1))
  const points: ChartPoint[] = []
  for (let bucket = 0; bucket < bucketCount; bucket += 1) {
    const bucketStart = start + Math.floor(bucket * (end - start + 1) / bucketCount)
    const bucketEnd = Math.max(bucketStart + 1, start + Math.floor((bucket + 1) * (end - start + 1) / bucketCount))
    const boundedEnd = Math.min(end + 1, bucketEnd)
    let minIndex = bucketStart
    let maxIndex = bucketStart
    for (let index = bucketStart + 1; index < boundedEnd; index += 1) {
      if (signal[index] < signal[minIndex]) minIndex = index
      if (signal[index] > signal[maxIndex]) maxIndex = index
    }
    points.push({ sampleIndex: minIndex, value: signal[minIndex] })
    if (maxIndex !== minIndex) points.push({ sampleIndex: maxIndex, value: signal[maxIndex] })
  }
  const seen = new Set(points.map(point => point.sampleIndex))
  const maxPoints = bucketCount * 2
  for (const sampleIndex of markers) {
    if (points.length >= maxPoints) break
    if (sampleIndex >= start && sampleIndex <= end && !seen.has(sampleIndex)) {
      points.push({ sampleIndex, value: signal[sampleIndex] })
      seen.add(sampleIndex)
    }
  }
  return points.sort((left, right) => left.sampleIndex - right.sampleIndex)
}
