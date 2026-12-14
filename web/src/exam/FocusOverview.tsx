import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent } from 'react'
import { envelope, panRange, resizeRange, zoomRange, type SampleRange } from './viewport'

const VIEW_WIDTH = 1000
const VIEW_HEIGHT = 72
const PLOT_LEFT = 24
const PLOT_RIGHT = 976
const PLOT_TOP = 12
const PLOT_BOTTOM = 52
const MIN_FOCUS_WIDTH = 2

type DragMode = 'pan' | 'resize-start' | 'resize-end'
interface DragState { mode: DragMode; x: number; range: SampleRange }

function requestFrame(callback: FrameRequestCallback) {
  if (typeof window !== 'undefined' && window.requestAnimationFrame) return window.requestAnimationFrame(callback)
  return window.setTimeout(() => callback(performance.now()), 0)
}

export function FocusOverview({ signal, range, samplingHz, onRangeChange }: {
  signal: number[]
  range: SampleRange
  samplingHz: number
  onRangeChange: (range: SampleRange) => void
}) {
  const [overviewPixels, setOverviewPixels] = useState(900)
  const containerRef = useRef<HTMLDivElement>(null)
  const dragRef = useRef<DragState>()
  const rangeRef = useRef(range)
  const pendingRangeRef = useRef<SampleRange>()
  const frameRef = useRef<number>()
  rangeRef.current = range
  const maximumSample = Math.max(0, signal.length - 1)

  useEffect(() => {
    const element = containerRef.current
    if (!element) return
    const updateWidth = () => setOverviewPixels(Math.max(1, element.clientWidth || 900))
    updateWidth()
    if (typeof ResizeObserver === 'undefined') return
    const observer = new ResizeObserver(updateWidth)
    observer.observe(element)
    return () => observer.disconnect()
  }, [])

  useEffect(() => () => {
    if (frameRef.current !== undefined) window.cancelAnimationFrame(frameRef.current)
  }, [])

  const scheduleRange = (next: SampleRange) => {
    pendingRangeRef.current = next
    if (frameRef.current !== undefined) return
    frameRef.current = requestFrame(() => {
      frameRef.current = undefined
      const pending = pendingRangeRef.current
      pendingRangeRef.current = undefined
      if (pending) onRangeChange(pending)
    })
  }

  const flushRange = () => {
    if (frameRef.current !== undefined) {
      window.cancelAnimationFrame(frameRef.current)
      frameRef.current = undefined
    }
    const pending = pendingRangeRef.current
    pendingRangeRef.current = undefined
    if (pending) onRangeChange(pending)
  }

  const sampleToX = (sample: number) => PLOT_LEFT + (maximumSample ? sample / maximumSample : 0) * (PLOT_RIGHT - PLOT_LEFT)
  const sampleForClientX = (clientX: number, svg: SVGSVGElement) => {
    const rect = svg.getBoundingClientRect()
    const svgX = (clientX - rect.left) / Math.max(1, rect.width) * VIEW_WIDTH
    return Math.round(Math.min(maximumSample, Math.max(0, (svgX - PLOT_LEFT) / (PLOT_RIGHT - PLOT_LEFT) * maximumSample)))
  }
  const centerWindowAt = (sample: number) => {
    const width = rangeRef.current.end - rangeRef.current.start
    scheduleRange(panRange({ start: Math.round(sample - width / 2), end: Math.round(sample + width / 2) }, 0, signal.length))
  }

  const bounds = useMemo(() => {
    if (!signal.length) return { min: 0, max: 1 }
    let min = signal[0]
    let max = signal[0]
    for (const value of signal) {
      min = Math.min(min, value)
      max = Math.max(max, value)
    }
    return { min, max }
  }, [signal])
  const overview = useMemo(() => envelope(signal, Math.floor(overviewPixels)), [overviewPixels, signal])
  const path = useMemo(() => {
    if (!overview.length) return ''
    const y = (value: number) => PLOT_BOTTOM - ((value - bounds.min) / (bounds.max - bounds.min || 1)) * (PLOT_BOTTOM - PLOT_TOP)
    const upper = overview.map((bucket, index) => `${sampleToX(index * maximumSample / Math.max(1, overview.length - 1))},${y(bucket.max)}`)
    const lower = overview.slice().reverse().map((bucket, reverseIndex) => {
      const index = overview.length - 1 - reverseIndex
      return `${sampleToX(index * maximumSample / Math.max(1, overview.length - 1))},${y(bucket.min)}`
    })
    return `M${upper.join(' L')} L${lower.join(' L')} Z`
  }, [bounds, maximumSample, overview])
  const windowX = sampleToX(range.start)
  const windowWidth = Math.max(2, sampleToX(range.end) - windowX)
  const rangeText = `desde ${(range.start / Math.max(1, samplingHz)).toFixed(2)} s hasta ${(range.end / Math.max(1, samplingHz)).toFixed(2)} s`

  const beginDrag = (event: PointerEvent<SVGRectElement>, mode: DragMode) => {
    event.stopPropagation()
    event.currentTarget.setPointerCapture(event.pointerId)
    const svg = event.currentTarget.ownerSVGElement
    if (!svg) return
    dragRef.current = { mode, x: event.clientX, range: rangeRef.current }
  }
  const onPointerMove = (event: PointerEvent<SVGSVGElement>) => {
    const drag = dragRef.current
    if (!drag) return
    const startSample = sampleForClientX(drag.x, event.currentTarget)
    const currentSample = sampleForClientX(event.clientX, event.currentTarget)
    const delta = currentSample - startSample
    if (drag.mode === 'pan') scheduleRange(panRange(drag.range, delta, signal.length))
    else scheduleRange(resizeRange(drag.range, drag.mode === 'resize-start' ? 'start' : 'end', (drag.mode === 'resize-start' ? drag.range.start : drag.range.end) + delta, signal.length, MIN_FOCUS_WIDTH))
  }
  const stopDrag = () => { dragRef.current = undefined; flushRange() }
  const onWindowKeyDown = (event: KeyboardEvent<SVGRectElement>) => {
    const current = rangeRef.current
    const width = Math.max(MIN_FOCUS_WIDTH, current.end - current.start)
    let next: SampleRange | undefined
    if (event.key === 'ArrowLeft') next = panRange(current, -width * 0.2, signal.length)
    if (event.key === 'ArrowRight') next = panRange(current, width * 0.2, signal.length)
    if (event.key === '+' || event.key === '=') next = zoomRange(current, 1.5, (current.start + current.end) / 2, signal.length)
    if (event.key === '-') next = zoomRange(current, 0.67, (current.start + current.end) / 2, signal.length)
    if (event.key === 'Home') next = panRange({ start: 0, end: width }, 0, signal.length)
    if (event.key === 'End') next = panRange({ start: maximumSample - width, end: maximumSample }, 0, signal.length)
    if (!next) return
    event.preventDefault()
    scheduleRange(next)
  }

  return <div className="focus-overview" ref={containerRef}>
    <svg viewBox={`0 0 ${VIEW_WIDTH} ${VIEW_HEIGHT}`} role="group" aria-label="Vista general del registro ECG" onPointerMove={onPointerMove} onPointerUp={stopDrag} onPointerCancel={stopDrag}>
      <rect className="overview-hit-area" x={PLOT_LEFT} y={PLOT_TOP} width={PLOT_RIGHT - PLOT_LEFT} height={PLOT_BOTTOM - PLOT_TOP} onPointerDown={event => centerWindowAt(sampleForClientX(event.clientX, event.currentTarget.ownerSVGElement!))} />
      <path className="overview-envelope" d={path} aria-hidden="true" />
      <line className="overview-axis" x1={PLOT_LEFT} x2={PLOT_RIGHT} y1={PLOT_BOTTOM} y2={PLOT_BOTTOM} />
      <rect
        className="focus-window"
        x={windowX}
        y={PLOT_TOP}
        width={windowWidth}
        height={PLOT_BOTTOM - PLOT_TOP}
        role="slider"
        tabIndex={0}
        aria-label="Ventana de foco del detalle"
        aria-valuemin={0}
        aria-valuemax={maximumSample}
        aria-valuenow={Math.round((range.start + range.end) / 2)}
        aria-valuetext={rangeText}
        onPointerDown={event => beginDrag(event, 'pan')}
        onKeyDown={onWindowKeyDown}
      />
      <rect className="focus-handle focus-handle-start" x={windowX - 2} y={PLOT_TOP} width="7" height={PLOT_BOTTOM - PLOT_TOP} onPointerDown={event => beginDrag(event, 'resize-start')} />
      <rect className="focus-handle focus-handle-end" x={windowX + windowWidth - 5} y={PLOT_TOP} width="7" height={PLOT_BOTTOM - PLOT_TOP} onPointerDown={event => beginDrag(event, 'resize-end')} />
      <text className="focus-window-label" x={windowX + windowWidth / 2} y="9" textAnchor="middle">{rangeText}</text>
      <text className="overview-label" x={PLOT_LEFT} y="68">{(0).toFixed(2)} s</text>
      <text className="overview-label" x={PLOT_RIGHT - 42} y="68">{(maximumSample / Math.max(1, samplingHz)).toFixed(2)} s</text>
    </svg>
  </div>
}
