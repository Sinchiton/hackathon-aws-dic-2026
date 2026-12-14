import { useEffect, useMemo, useRef, useState } from 'react'
import type { EvidenceItem, Locator, Observation } from '../types'
import { clampRange, downsampleVisible, panRange, sampleToTime, timeToSample, zoomRange, type SampleRange } from './viewport'

const VIEW_WIDTH = 1000
const VIEW_HEIGHT = 360
const PLOT_LEFT = 48
const PLOT_RIGHT = 980
const PLOT_TOP = 22
const PLOT_BOTTOM = 318

function signalRange(locator: Locator | undefined, samplingHz: number, length: number): SampleRange | undefined {
  if (locator?.kind === 'signal') return { start: locator.start_sample, end: locator.end_sample }
  if (locator?.kind === 'time_window') return {
    start: timeToSample(locator.start, samplingHz, length), end: timeToSample(locator.end, samplingHz, length),
  }
  return undefined
}

function scaleY(value: number, min: number, max: number) {
  const span = max - min || 1
  return PLOT_BOTTOM - ((value - min) / span) * (PLOT_BOTTOM - PLOT_TOP)
}

function locatorX(locator: Locator, range: SampleRange, samplingHz: number, length: number) {
  if (locator.kind === 'signal') return [locator.start_sample, locator.end_sample]
  if (locator.kind === 'time_window') return [
    timeToSample(locator.start, samplingHz, length), timeToSample(locator.end, samplingHz, length),
  ]
  return undefined
}

export function EcgViewer({
  signal,
  samplingHz,
  observations,
  selected,
  lead,
}: {
  signal: number[]
  samplingHz: number
  observations: Observation[]
  selected?: EvidenceItem
  lead: string
}) {
  const [range, setRange] = useState<SampleRange>(() => ({ start: 0, end: Math.max(0, signal.length - 1) }))
  const [showPeaks, setShowPeaks] = useState(true)
  const [showIntervals, setShowIntervals] = useState(true)
  const [showEvidence, setShowEvidence] = useState(true)
  const [cursor, setCursor] = useState<{ x: number; sample: number; value: number }>()
  const [plotPixels, setPlotPixels] = useState(860)
  const chartRef = useRef<HTMLDivElement>(null)
  const drag = useRef<{ x: number; range: SampleRange }>()
  const svgRef = useRef<SVGSVGElement>(null)
  const rangeRef = useRef(range)
  rangeRef.current = range

  useEffect(() => {
    if (!chartRef.current) return
    const updateWidth = () => setPlotPixels(Math.max(1, chartRef.current?.clientWidth ?? 860))
    updateWidth()
    const observer = new ResizeObserver(updateWidth)
    observer.observe(chartRef.current)
    return () => observer.disconnect()
  }, [])

  useEffect(() => {
    setRange({ start: 0, end: Math.max(0, signal.length - 1) })
  }, [signal])

  // React registra onWheel como pasivo: el zoom con la rueda necesita un listener nativo no pasivo.
  useEffect(() => {
    const element = svgRef.current
    if (!element) return
    const onWheel = (event: WheelEvent) => {
      event.preventDefault()
      const rect = element.getBoundingClientRect()
      const svgX = (event.clientX - rect.left) / rect.width * VIEW_WIDTH
      const ratio = (svgX - PLOT_LEFT) / (PLOT_RIGHT - PLOT_LEFT)
      const current = rangeRef.current
      const anchor = current.start + Math.min(1, Math.max(0, ratio)) * (current.end - current.start)
      setRange(previous => zoomRange(previous, event.deltaY < 0 ? 1.5 : 0.67, anchor, signal.length))
    }
    element.addEventListener('wheel', onWheel, { passive: false })
    return () => element.removeEventListener('wheel', onWheel)
  }, [signal.length])

  useEffect(() => {
    const located = signalRange(selected?.locator, samplingHz, signal.length)
    if (!located) return
    const margin = Math.max(1, (located.end - located.start) * 0.2)
    setRange(clampRange({ start: located.start - margin, end: located.end + margin }, signal.length))
  }, [selected, samplingHz, signal.length])

  const peakSamples = useMemo(() => observations
    .filter(observation => observation.code === 'r_peak')
    .map(observation => Number(observation.value))
    .filter(sample => Number.isFinite(sample)), [observations])
  const intervals = useMemo(() => observations
    .filter(observation => observation.code === 'rr_interval' && observation.locator.kind === 'signal')
    .map(observation => observation.locator).filter((locator): locator is Extract<Locator, { kind: 'signal' }> => locator.kind === 'signal'), [observations])
  const points = useMemo(() => downsampleVisible(signal, range, Math.floor(plotPixels * 0.9), peakSamples), [signal, range, peakSamples, plotPixels])
  const visibleValues = points.map(point => point.value)
  const min = visibleValues.length ? Math.min(...visibleValues) : 0
  const max = visibleValues.length ? Math.max(...visibleValues) : 1
  const x = (sample: number) => PLOT_LEFT + ((sample - range.start) / Math.max(1, range.end - range.start)) * (PLOT_RIGHT - PLOT_LEFT)
  const y = (value: number) => scaleY(value, min, max)
  const polyline = points.map(point => `${x(point.sampleIndex)},${y(point.value)}`).join(' ')
  const duration = signal.length / Math.max(1, samplingHz)
  const selectedWindow = selected?.locator ? locatorX(selected.locator, range, samplingHz, signal.length) : undefined
  const setZoom = (factor: number) => setRange(current => zoomRange(current, factor, (current.start + current.end) / 2, signal.length))
  const eventSample = (event: React.PointerEvent<SVGSVGElement>) => {
    const rect = event.currentTarget.getBoundingClientRect()
    const svgX = (event.clientX - rect.left) / rect.width * VIEW_WIDTH
    const ratio = (svgX - PLOT_LEFT) / (PLOT_RIGHT - PLOT_LEFT)
    return Math.min(range.end, Math.max(range.start, range.start + ratio * (range.end - range.start)))
  }
  const updateCursor = (event: React.PointerEvent<SVGSVGElement>) => {
    const sample = eventSample(event)
    const index = Math.round(sample)
    setCursor({ x: x(sample), sample, value: signal[index] ?? 0 })
  }
  const handleKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    if (event.key === '+' || event.key === '=') { event.preventDefault(); setZoom(1.5) }
    if (event.key === '-') { event.preventDefault(); setZoom(0.67) }
    if (event.key === '0') { event.preventDefault(); setRange({ start: 0, end: Math.max(0, signal.length - 1) }) }
    if (event.key === 'ArrowLeft') { event.preventDefault(); setRange(current => panRange(current, -(current.end - current.start) * 0.2, signal.length)) }
    if (event.key === 'ArrowRight') { event.preventDefault(); setRange(current => panRange(current, (current.end - current.start) * 0.2, signal.length)) }
  }
  const handlePointerDown = (event: React.PointerEvent<SVGSVGElement>) => {
    event.currentTarget.setPointerCapture(event.pointerId)
    drag.current = { x: event.clientX, range }
  }
  const handlePointerMove = (event: React.PointerEvent<SVGSVGElement>) => {
    updateCursor(event)
    if (!drag.current) return
    const rect = event.currentTarget.getBoundingClientRect()
    const delta = (drag.current.x - event.clientX) / rect.width * (range.end - range.start)
    setRange(panRange(drag.current.range, delta, signal.length))
  }
  const stopDrag = () => { drag.current = undefined }

  return <section className="section-panel ecg-viewer" aria-labelledby="ecg-title" onKeyDown={handleKeyDown} tabIndex={0}>
    <div className="section-heading">
      <div><h2 id="ecg-title">Visor ECG</h2><p>{lead} · señal en mV</p></div>
      <span className="quality"><i className="quality-dot" />{samplingHz} Hz</span>
    </div>
    <div className="viewer-toolbar">
      <div className="viewer-controls" aria-label="Controles del visor">
        <button className="viewer-control" type="button" aria-label="Alejar" onClick={() => setZoom(0.67)}>-</button>
        <button className="viewer-control" type="button" aria-label="Acercar" onClick={() => setZoom(1.5)}>+</button>
        <button className="viewer-control" type="button" onClick={() => setRange({ start: 0, end: Math.max(0, signal.length - 1) })}>Restablecer</button>
        <button className="viewer-control" type="button" aria-label="Desplazar a la izquierda" onClick={() => setRange(current => panRange(current, -(current.end - current.start) * 0.2, signal.length))}>←</button>
        <button className="viewer-control" type="button" aria-label="Desplazar a la derecha" onClick={() => setRange(current => panRange(current, (current.end - current.start) * 0.2, signal.length))}>→</button>
      </div>
      <div className="layer-controls" aria-label="Capas del visor">
        <label className="layer-toggle"><input type="checkbox" checked={showPeaks} onChange={event => setShowPeaks(event.target.checked)} />Picos R</label>
        <label className="layer-toggle"><input type="checkbox" checked={showIntervals} onChange={event => setShowIntervals(event.target.checked)} />Intervalos RR</label>
        <label className="layer-toggle"><input type="checkbox" checked={showEvidence} onChange={event => setShowEvidence(event.target.checked)} />Ventana de evidencia</label>
      </div>
    </div>
    <div className="chart-wrap" ref={chartRef}>
      <svg ref={svgRef} viewBox={`0 0 ${VIEW_WIDTH} ${VIEW_HEIGHT}`} role="img" aria-label={`Trazado ECG de ${duration.toFixed(2)} segundos a ${samplingHz} Hz`} onPointerDown={handlePointerDown} onPointerMove={handlePointerMove} onPointerUp={stopDrag} onPointerCancel={stopDrag} onPointerLeave={() => { stopDrag(); setCursor(undefined) }}>
        <defs><clipPath id="plot-clip"><rect x={PLOT_LEFT} y={PLOT_TOP} width={PLOT_RIGHT - PLOT_LEFT} height={PLOT_BOTTOM - PLOT_TOP} /></clipPath></defs>
        {[PLOT_TOP, 96, 170, 244, PLOT_BOTTOM].map(value => <line className="grid-line" key={`h-${value}`} x1={PLOT_LEFT} x2={PLOT_RIGHT} y1={value} y2={value} />)}
        {[PLOT_LEFT, 280, 512, 746, PLOT_RIGHT].map(value => <line className="grid-line" key={`v-${value}`} x1={value} x2={value} y1={PLOT_TOP} y2={PLOT_BOTTOM} />)}
        <g clipPath="url(#plot-clip)">
        {showEvidence && selectedWindow && <rect className="evidence-window selection" x={x(selectedWindow[0])} width={Math.max(2, x(selectedWindow[1]) - x(selectedWindow[0]))} y={PLOT_TOP} height={PLOT_BOTTOM - PLOT_TOP} />}
        {showIntervals && intervals.map((locator, index) => <line className="rr-window" key={`${locator.start_sample}-${index}`} x1={x(locator.start_sample)} x2={x(locator.end_sample)} y1={PLOT_TOP} y2={PLOT_BOTTOM} />)}
        <polyline className="trace" points={polyline} />
        {showPeaks && peakSamples.map(sample => <circle className="r-peak" key={sample} cx={x(sample)} cy={y(signal[Math.round(sample)] ?? min)} r="4" />)}
        </g>
        {cursor && <><line className="crosshair" x1={cursor.x} x2={cursor.x} y1={PLOT_TOP} y2={PLOT_BOTTOM} /><line className="crosshair" x1={PLOT_LEFT} x2={PLOT_RIGHT} y1={y(cursor.value)} y2={y(cursor.value)} /></>}
        <line className="axis-line" x1={PLOT_LEFT} x2={PLOT_RIGHT} y1={PLOT_BOTTOM} y2={PLOT_BOTTOM} />
        <text className="axis-label" x="4" y={PLOT_TOP + 4}>{max.toFixed(2)} mV</text>
        <text className="axis-label" x="4" y={PLOT_BOTTOM}>{min.toFixed(2)} mV</text>
        <text className="axis-label" x={PLOT_LEFT} y="344">{sampleToTime(range.start, samplingHz).toFixed(2)} s</text>
        <text className="axis-label" x={PLOT_RIGHT - 42} y="344">{sampleToTime(range.end, samplingHz).toFixed(2)} s</text>
      </svg>
      {cursor && <div className="cursor-readout" aria-live="polite">t {sampleToTime(cursor.sample, samplingHz).toFixed(3)} s · {cursor.value.toFixed(3)} mV</div>}
    </div>
    <div className="signal-foot"><span>{duration.toFixed(2)} s · {samplingHz} Hz · {peakSamples.length} picos R</span><span>Teclas: + − 0 · flechas · arrastre</span></div>
    <p className="summary-note">{selectedWindow && showEvidence ? 'Intervalo usado en la medición' : 'Seleccione una evidencia para ubicar su intervalo.'}</p>
  </section>
}
