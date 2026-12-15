import { useCallback, useEffect, useRef, useState, type PointerEvent } from 'react'
import { clampRange, panRange, zoomRange, type SampleRange } from './viewport'

export const DETAIL_VIEW_WIDTH = 1000
export const DETAIL_PLOT_LEFT = 48
export const DETAIL_PLOT_RIGHT = 980
export const DETAIL_PLOT_TOP = 22
export const DETAIL_PLOT_BOTTOM = 318

export interface CursorReadout {
  x: number
  sample: number
  value: number
}

interface DragState {
  x: number
  range: SampleRange
}

function requestFrame(callback: FrameRequestCallback) {
  if (typeof window !== 'undefined' && window.requestAnimationFrame) return window.requestAnimationFrame(callback)
  return window.setTimeout(() => callback(performance.now()), 0)
}

function cancelFrame(frame: number) {
  if (typeof window !== 'undefined' && window.cancelAnimationFrame) window.cancelAnimationFrame(frame)
  else window.clearTimeout(frame)
}

export function useViewport(signal: number[], samplingHz: number) {
  const [range, setRange] = useState<SampleRange>(() => ({ start: 0, end: Math.max(0, signal.length - 1) }))
  const [plotPixels, setPlotPixels] = useState(860)
  const [cursor, setCursor] = useState<CursorReadout>()
  const chartRef = useRef<HTMLDivElement>(null)
  const detailSvgRef = useRef<SVGSVGElement>(null)
  const rangeRef = useRef(range)
  const dragRef = useRef<DragState>()
  const pendingRangeRef = useRef<SampleRange>()
  const frameRef = useRef<number>()
  rangeRef.current = range

  const scheduleRange = useCallback((next: SampleRange) => {
    pendingRangeRef.current = clampRange(next, signal.length)
    if (frameRef.current !== undefined) return
    frameRef.current = requestFrame(() => {
      frameRef.current = undefined
      const pending = pendingRangeRef.current
      pendingRangeRef.current = undefined
      if (pending) setRange(pending)
    })
  }, [signal.length])

  const reset = useCallback(() => {
    const next = { start: 0, end: Math.max(0, signal.length - 1) }
    pendingRangeRef.current = undefined
    setRange(next)
  }, [signal.length])

  const zoom = useCallback((factor: number) => {
    const current = rangeRef.current
    scheduleRange(zoomRange(current, factor, (current.start + current.end) / 2, signal.length))
  }, [scheduleRange, signal.length])

  const pan = useCallback((delta: number) => {
    scheduleRange(panRange(rangeRef.current, delta, signal.length))
  }, [scheduleRange, signal.length])

  useEffect(() => {
    const next = { start: 0, end: Math.max(0, signal.length - 1) }
    rangeRef.current = next
    setRange(next)
  }, [signal])

  useEffect(() => {
    const element = chartRef.current
    if (!element) return
    const updateWidth = () => setPlotPixels(Math.max(1, element.clientWidth || 860))
    updateWidth()
    if (typeof ResizeObserver === 'undefined') return
    const observer = new ResizeObserver(updateWidth)
    observer.observe(element)
    return () => observer.disconnect()
  }, [])

  // React registra onWheel como pasivo; el zoom necesita un listener nativo no pasivo.
  useEffect(() => {
    const element = detailSvgRef.current
    if (!element) return
    const onWheel = (event: WheelEvent) => {
      event.preventDefault()
      const rect = element.getBoundingClientRect()
      const svgX = (event.clientX - rect.left) / Math.max(1, rect.width) * DETAIL_VIEW_WIDTH
      const ratio = (svgX - DETAIL_PLOT_LEFT) / (DETAIL_PLOT_RIGHT - DETAIL_PLOT_LEFT)
      const current = rangeRef.current
      const anchor = current.start + Math.min(1, Math.max(0, ratio)) * (current.end - current.start)
      scheduleRange(zoomRange(current, event.deltaY < 0 ? 1.5 : 0.67, anchor, signal.length))
    }
    element.addEventListener('wheel', onWheel, { passive: false })
    return () => element.removeEventListener('wheel', onWheel)
  }, [scheduleRange, signal.length])

  useEffect(() => () => {
    if (frameRef.current !== undefined) cancelFrame(frameRef.current)
  }, [])

  const sampleForEvent = useCallback((event: PointerEvent<SVGSVGElement>) => {
    const rect = event.currentTarget.getBoundingClientRect()
    const svgX = (event.clientX - rect.left) / Math.max(1, rect.width) * DETAIL_VIEW_WIDTH
    const current = rangeRef.current
    const ratio = (svgX - DETAIL_PLOT_LEFT) / (DETAIL_PLOT_RIGHT - DETAIL_PLOT_LEFT)
    return Math.min(current.end, Math.max(current.start, current.start + ratio * (current.end - current.start)))
  }, [])

  const updateCursor = useCallback((event: PointerEvent<SVGSVGElement>) => {
    const sample = sampleForEvent(event)
    const index = Math.round(sample)
    const current = rangeRef.current
    const x = DETAIL_PLOT_LEFT + ((sample - current.start) / Math.max(1, current.end - current.start)) * (DETAIL_PLOT_RIGHT - DETAIL_PLOT_LEFT)
    setCursor({ x, sample, value: signal[index] ?? 0 })
  }, [sampleForEvent, signal])

  const onDetailPointerDown = useCallback((event: PointerEvent<SVGSVGElement>) => {
    event.currentTarget.setPointerCapture(event.pointerId)
    dragRef.current = { x: event.clientX, range: rangeRef.current }
  }, [])

  const onDetailPointerMove = useCallback((event: PointerEvent<SVGSVGElement>) => {
    updateCursor(event)
    const drag = dragRef.current
    if (!drag) return
    const rect = event.currentTarget.getBoundingClientRect()
    const delta = (drag.x - event.clientX) / Math.max(1, rect.width) * (drag.range.end - drag.range.start)
    scheduleRange(panRange(drag.range, delta, signal.length))
  }, [scheduleRange, signal.length, updateCursor])

  const stopDetailDrag = useCallback(() => { dragRef.current = undefined }, [])

  return {
    range,
    setRange,
    rangeRef,
    reset,
    zoom,
    pan,
    plotPixels,
    chartRef,
    detailSvgRef,
    cursor,
    setCursor,
    onDetailPointerDown,
    onDetailPointerMove,
    stopDetailDrag,
  }
}
