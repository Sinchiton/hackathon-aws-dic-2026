import { useMemo, type PointerEvent } from 'react'
import type { Locator } from '../types'
import { downsampleVisible, sampleToTime, type SampleRange } from './viewport'
import {
  DETAIL_PLOT_BOTTOM, DETAIL_PLOT_LEFT, DETAIL_PLOT_RIGHT, DETAIL_PLOT_TOP, DETAIL_VIEW_WIDTH,
  type CursorReadout,
} from './useViewport'

const VIEW_HEIGHT = 400

function evenlySpaced(min: number, max: number, count: number) {
  return Array.from({ length: count }, (_, index) => min + (max - min) * index / Math.max(1, count - 1))
}

function scaleY(value: number, min: number, max: number) {
  const span = max - min || 1
  return DETAIL_PLOT_BOTTOM - ((value - min) / span) * (DETAIL_PLOT_BOTTOM - DETAIL_PLOT_TOP)
}

export interface EcgDetailProps {
  signal: number[]
  samplingHz: number
  range: SampleRange
  peakSamples: number[]
  intervals: Array<Extract<Locator, { kind: 'signal' }>>
  selectedWindow?: [number, number]
  showPeaks: boolean
  showIntervals: boolean
  showEvidence: boolean
  plotPixels: number
  chartRef: React.RefObject<HTMLDivElement>
  cursor?: CursorReadout
  svgRef: React.RefObject<SVGSVGElement>
  onPointerDown: (event: PointerEvent<SVGSVGElement>) => void
  onPointerMove: (event: PointerEvent<SVGSVGElement>) => void
  onPointerUp: () => void
  onPointerLeave: () => void
}

export function EcgDetail({
  signal, samplingHz, range, peakSamples, intervals, selectedWindow, showPeaks, showIntervals,
  showEvidence, plotPixels, chartRef, cursor, svgRef, onPointerDown, onPointerMove, onPointerUp, onPointerLeave,
}: EcgDetailProps) {
  const points = useMemo(
    () => downsampleVisible(signal, range, Math.floor(plotPixels * 0.9), peakSamples),
    [peakSamples, plotPixels, range, signal],
  )
  const [min, max] = useMemo(() => {
    if (!points.length) return [0, 1]
    let nextMin = points[0].value
    let nextMax = points[0].value
    for (const point of points) {
      nextMin = Math.min(nextMin, point.value)
      nextMax = Math.max(nextMax, point.value)
    }
    return [nextMin, nextMax]
  }, [points])
  const x = (sample: number) => DETAIL_PLOT_LEFT + ((sample - range.start) / Math.max(1, range.end - range.start)) * (DETAIL_PLOT_RIGHT - DETAIL_PLOT_LEFT)
  const y = (value: number) => scaleY(value, min, max)
  const polyline = points.map(point => `${x(point.sampleIndex)},${y(point.value)}`).join(' ')
  const duration = signal.length / Math.max(1, samplingHz)
  const selectedX = selectedWindow ? x(selectedWindow[0]) : 0
  const selectedWidth = selectedWindow ? Math.max(2, x(selectedWindow[1]) - selectedX) : 0
  const xTicks = evenlySpaced(range.start, range.end, 6)
  const yTicks = evenlySpaced(min, max, 5)
  const tooltipX = cursor ? Math.min(DETAIL_PLOT_RIGHT - 160, Math.max(DETAIL_PLOT_LEFT + 4, cursor.x + 8)) : 0

  return <div className="chart-wrap detail-chart" ref={chartRef}>
    <svg
      ref={svgRef}
      viewBox={`0 0 ${DETAIL_VIEW_WIDTH} ${VIEW_HEIGHT}`}
      role="img"
      aria-label={`Trazado ECG de ${duration.toFixed(2)} segundos a ${samplingHz} Hz`}
      onPointerDown={onPointerDown}
      onPointerMove={onPointerMove}
      onPointerUp={onPointerUp}
      onPointerCancel={onPointerUp}
      onPointerLeave={onPointerLeave}
    >
      <defs>
        <clipPath id="plot-clip"><rect x={DETAIL_PLOT_LEFT} y={DETAIL_PLOT_TOP} width={DETAIL_PLOT_RIGHT - DETAIL_PLOT_LEFT} height={DETAIL_PLOT_BOTTOM - DETAIL_PLOT_TOP} /></clipPath>
        <pattern id="minor-grid" width="10" height="10" patternUnits="userSpaceOnUse">
          <path d="M 10 0 L 0 0 0 10" className="minor-grid-line" />
        </pattern>
        <pattern id="major-grid" width="50" height="50" patternUnits="userSpaceOnUse">
          <rect width="50" height="50" fill="url(#minor-grid)" />
          <path d="M 50 0 L 0 0 0 50" className="major-grid-line" />
        </pattern>
      </defs>
      <rect className="paper-grid" x={DETAIL_PLOT_LEFT} y={DETAIL_PLOT_TOP} width={DETAIL_PLOT_RIGHT - DETAIL_PLOT_LEFT} height={DETAIL_PLOT_BOTTOM - DETAIL_PLOT_TOP} fill="url(#major-grid)" />
      <g clipPath="url(#plot-clip)">
        {showEvidence && selectedWindow && <rect className="evidence-window selection" x={selectedX} width={selectedWidth} y={DETAIL_PLOT_TOP} height={DETAIL_PLOT_BOTTOM - DETAIL_PLOT_TOP} />}
        {showIntervals && intervals.map((locator, index) => <rect className="rr-band" key={`${locator.start_sample}-${index}`} x={x(locator.start_sample)} width={Math.max(1, x(locator.end_sample) - x(locator.start_sample) - 1)} y={DETAIL_PLOT_BOTTOM - 5} height={5} />)}
        <polyline className="trace" points={polyline} />
        {showPeaks && peakSamples.map(sample => {
          const peakY = y(signal[Math.round(sample)] ?? min)
          return <line className="r-peak" key={sample} x1={x(sample)} x2={x(sample)} y1={peakY - 4} y2={peakY + 4} />
        })}
      </g>
      {cursor && <>
        <line className="crosshair" x1={cursor.x} x2={cursor.x} y1={DETAIL_PLOT_TOP} y2={DETAIL_PLOT_BOTTOM} />
        <line className="crosshair" x1={DETAIL_PLOT_LEFT} x2={DETAIL_PLOT_RIGHT} y1={y(cursor.value)} y2={y(cursor.value)} />
        <g className="cursor-tooltip" transform={`translate(${tooltipX} ${DETAIL_PLOT_TOP + 6})`}>
          <rect width="152" height="22" rx="3" />
          <text x="8" y="15">{sampleToTime(cursor.sample, samplingHz).toFixed(3)} s · {cursor.value.toFixed(3)} mV</text>
        </g>
      </>}
      <line className="axis-line" x1={DETAIL_PLOT_LEFT} x2={DETAIL_PLOT_RIGHT} y1={DETAIL_PLOT_BOTTOM} y2={DETAIL_PLOT_BOTTOM} />
      <line className="axis-line" x1={DETAIL_PLOT_LEFT} x2={DETAIL_PLOT_LEFT} y1={DETAIL_PLOT_TOP} y2={DETAIL_PLOT_BOTTOM} />
      {yTicks.map(value => <g key={`y-${value}`}><line className="axis-tick" x1={DETAIL_PLOT_LEFT - 4} x2={DETAIL_PLOT_LEFT} y1={y(value)} y2={y(value)} /><text className="axis-label axis-label-y" x={DETAIL_PLOT_LEFT - 8} y={y(value) + 3}>{value.toFixed(2)}</text></g>)}
      {xTicks.map(sample => <g key={`x-${sample}`}><line className="axis-tick" x1={x(sample)} x2={x(sample)} y1={DETAIL_PLOT_BOTTOM} y2={DETAIL_PLOT_BOTTOM + 5} /><text className="axis-label axis-label-x" x={x(sample)} y={DETAIL_PLOT_BOTTOM + 20}>{sampleToTime(sample, samplingHz).toFixed(2)} s</text></g>)}
      <text className="axis-unit" x="8" y={DETAIL_PLOT_TOP - 8}>mV</text>
    </svg>
    {cursor && <div className="cursor-readout" aria-live="polite">t {sampleToTime(cursor.sample, samplingHz).toFixed(3)} s · {cursor.value.toFixed(3)} mV</div>}
  </div>
}
