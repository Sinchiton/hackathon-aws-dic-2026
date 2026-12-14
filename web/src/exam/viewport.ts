export interface ChartPoint { sampleIndex: number; value: number }

export interface SampleRange { start: number; end: number }

export function clampRange(range: SampleRange, length: number): SampleRange {
  const max = Math.max(0, length - 1)
  const start = Math.min(Math.max(0, range.start), max)
  const end = Math.min(Math.max(start, range.end), max)
  return { start, end: Math.max(start + (length > 1 ? 1 : 0), end) > max ? max : end }
}

export function sampleToTime(sample: number, samplingHz: number) {
  return samplingHz > 0 ? sample / samplingHz : 0
}

export function timeToSample(time: number, samplingHz: number, length: number) {
  const max = Math.max(0, length - 1)
  return Math.min(max, Math.max(0, Math.round(time * samplingHz)))
}

export function zoomRange(range: SampleRange, factor: number, anchor: number, length: number): SampleRange {
  const safeFactor = Math.min(8, Math.max(0.125, factor))
  const width = Math.max(1, range.end - range.start)
  const nextWidth = Math.min(Math.max(1, length - 1), Math.round(width / safeFactor))
  const ratio = width === 0 ? 0.5 : (anchor - range.start) / width
  const start = Math.round(anchor - nextWidth * ratio)
  return panRange({ start, end: start + nextWidth }, 0, length)
}

export function panRange(range: SampleRange, delta: number, length: number): SampleRange {
  const width = range.end - range.start
  const maxStart = Math.max(0, length - 1 - width)
  const start = Math.min(maxStart, Math.max(0, range.start + delta))
  return { start, end: Math.min(length - 1, start + width) }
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
