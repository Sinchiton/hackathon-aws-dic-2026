import { useMemo } from 'react'
import type { EvidenceItem, Locator } from './types'

export interface ChartPoint {
  sampleIndex: number
  value: number
}

export function downsampleSignal(
  signal: number[],
  targetPoints: number,
  markers: Array<Pick<Extract<Locator, { kind: 'signal' }>, 'start_sample' | 'end_sample'>> = [],
): ChartPoint[] {
  if (signal.length === 0) return []
  const bucketCount = Math.max(1, Math.min(Math.floor(targetPoints), signal.length))
  const points: ChartPoint[] = []
  for (let bucket = 0; bucket < bucketCount; bucket += 1) {
    const start = Math.floor(bucket * signal.length / bucketCount)
    const end = Math.max(start + 1, Math.floor((bucket + 1) * signal.length / bucketCount))
    let minIndex = start
    let maxIndex = start
    for (let index = start + 1; index < end; index += 1) {
      if (signal[index] < signal[minIndex]) minIndex = index
      if (signal[index] > signal[maxIndex]) maxIndex = index
    }
    points.push({ sampleIndex: minIndex, value: signal[minIndex] })
    if (maxIndex !== minIndex) points.push({ sampleIndex: maxIndex, value: signal[maxIndex] })
  }
  const markerIndices = markers.flatMap(({ start_sample, end_sample }) => [start_sample, end_sample])
  for (const sampleIndex of markerIndices) {
    if (sampleIndex >= 0 && sampleIndex < signal.length) {
      points.push({ sampleIndex, value: signal[sampleIndex] })
    }
  }
  return points.sort((left, right) => left.sampleIndex - right.sampleIndex)
}

interface SignalChartProps {
  signal: number[]
  selected?: EvidenceItem
  samplingHz: number
}

const chartWidth = 860
const chartLeft = 30
const chartHeight = 150

export function SignalChart({ signal, selected, samplingHz }: SignalChartProps) {
  const marker = selected?.locator?.kind === 'signal' ? selected.locator : undefined
  const points = useMemo(
    () => downsampleSignal(signal, chartWidth, marker ? [marker] : []),
    [signal, marker],
  )
  const x = (sample: number) => chartLeft + sample * chartWidth / Math.max(signal.length - 1, 1)
  const polyline = points.map(point => `${x(point.sampleIndex)},${105 - point.value * 70}`).join(' ')
  const duration = signal.length / samplingHz

  return <div className="chart-wrap">
    <svg viewBox="0 0 910 150" role="img" aria-label={`ECG trace with locator markers at ${samplingHz} Hz`}>
      <g className="grid">
        {[25, 55, 85, 115].map(y => <line key={y} x1="30" x2="890" y1={y} y2={y} />)}
        {[30, 270, 510, 750].map(value => <line key={value} x1={value} x2={value} y1="12" y2="136" />)}
      </g>
      {marker && <rect className="selection" x={x(marker.start_sample)}
        width={Math.max(2, x(marker.end_sample) - x(marker.start_sample))} y="12" height="124" rx="4" />}
      <polyline className="trace" points={polyline} />
      <line className="axis" x1="30" x2="890" y1="136" y2="136" />
    </svg>
    <div className="axis-labels">
      <span>0.00 s</span>
      <span>{duration.toFixed(2)} s · {samplingHz} Hz</span>
      <span>{((signal.length - 1) / samplingHz).toFixed(2)} s</span>
    </div>
  </div>
}
