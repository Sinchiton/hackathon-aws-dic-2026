import { useMemo, type PointerEvent } from 'react'
import type { Locator } from '../types'
import { downsampleVisible, sampleToTime, type SampleRange } from './viewport'
import {
  DETAIL_PLOT_BOTTOM, DETAIL_PLOT_LEFT, DETAIL_PLOT_RIGHT, DETAIL_PLOT_TOP, DETAIL_VIEW_WIDTH,
  type CursorReadout,
} from './useViewport'

const VIEW_HEIGHT = 360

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
      <defs><clipPath id="plot-clip"><rect x={DETAIL_PLOT_LEFT} y={DETAIL_PLOT_TOP} width={DETAIL_PLOT_RIGHT - DETAIL_PLOT_LEFT} height={DETAIL_PLOT_BOTTOM - DETAIL_PLOT_TOP} /></clipPath></defs>
      {[DETAIL_PLOT_TOP, 96, 170, 244, DETAIL_PLOT_BOTTOM].map(value => <line className="grid-line" key={`h-${value}`} x1={DETAIL_PLOT_LEFT} x2={DETAIL_PLOT_RIGHT} y1={value} y2={value} />)}
      {[DETAIL_PLOT_LEFT, 280, 512, 746, DETAIL_PLOT_RIGHT].map(value => <line className="grid-line" key={`v-${value}`} x1={value} x2={value} y1={DETAIL_PLOT_TOP} y2={DETAIL_PLOT_BOTTOM} />)}
      <g clipPath="url(#plot-clip)">
        {showEvidence && selectedWindow && <rect className="evidence-window selection" x={selectedX} width={selectedWidth} y={DETAIL_PLOT_TOP} height={DETAIL_PLOT_BOTTOM - DETAIL_PLOT_TOP} />}
        {showIntervals && intervals.map((locator, index) => <line className="rr-window" key={`${locator.start_sample}-${index}`} x1={x(locator.start_sample)} x2={x(locator.end_sample)} y1={DETAIL_PLOT_TOP} y2={DETAIL_PLOT_BOTTOM} />)}
        <polyline className="trace" points={polyline} />
        {showPeaks && peakSamples.map(sample => <circle className="r-peak" key={sample} cx={x(sample)} cy={y(signal[Math.round(sample)] ?? min)} r="4" />)}
      </g>
      {cursor && <><line className="crosshair" x1={cursor.x} x2={cursor.x} y1={DETAIL_PLOT_TOP} y2={DETAIL_PLOT_BOTTOM} /><line className="crosshair" x1={DETAIL_PLOT_LEFT} x2={DETAIL_PLOT_RIGHT} y1={y(cursor.value)} y2={y(cursor.value)} /></>}
      <line className="axis-line" x1={DETAIL_PLOT_LEFT} x2={DETAIL_PLOT_RIGHT} y1={DETAIL_PLOT_BOTTOM} y2={DETAIL_PLOT_BOTTOM} />
      <text className="axis-label" x="4" y={DETAIL_PLOT_TOP + 4}>{max.toFixed(2)} mV</text>
      <text className="axis-label" x="4" y={DETAIL_PLOT_BOTTOM}>{min.toFixed(2)} mV</text>
      <text className="axis-label" x={DETAIL_PLOT_LEFT} y="344">{sampleToTime(range.start, samplingHz).toFixed(2)} s</text>
      <text className="axis-label" x={DETAIL_PLOT_RIGHT - 42} y="344">{sampleToTime(range.end, samplingHz).toFixed(2)} s</text>
    </svg>
    {cursor && <div className="cursor-readout" aria-live="polite">t {sampleToTime(cursor.sample, samplingHz).toFixed(3)} s · {cursor.value.toFixed(3)} mV</div>}
  </div>
}
