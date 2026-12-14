import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import type { EvidenceItem, Locator, Observation } from '../types'
import { beatQuality } from './beatQuality'
import { EcgDetail } from './EcgDetail'
import { FocusOverview } from './FocusOverview'
import { SectionStrip } from './SectionStrip'
import { deriveSections, type SectionFocus } from './sections'
import { clampRange, type SampleRange } from './viewport'
import { useViewport } from './useViewport'

function signalRange(locator: Locator | undefined, length: number): SampleRange | undefined {
  if (locator?.kind !== 'signal') return undefined
  return clampRange({ start: locator.start_sample, end: locator.end_sample }, length)
}

function requestFrame(callback: FrameRequestCallback) {
  if (typeof window !== 'undefined' && window.requestAnimationFrame) return window.requestAnimationFrame(callback)
  return globalThis.setTimeout(() => callback(performance.now()), 0)
}

function cancelFrame(frame: number) {
  if (typeof window !== 'undefined' && window.cancelAnimationFrame) window.cancelAnimationFrame(frame)
  else globalThis.clearTimeout(frame)
}

function reduceMotion() {
  return typeof window !== 'undefined' && window.matchMedia?.('(prefers-reduced-motion: reduce)').matches
}

export function EcgViewer({
  signal, samplingHz, observations, evidence = [], selected, selectedSection, lead, onSelectSection,
}: {
  signal: number[]
  samplingHz: number
  observations: Observation[]
  evidence?: EvidenceItem[]
  selected?: EvidenceItem
  selectedSection?: SectionFocus
  lead: string
  onSelectSection?: (section: SectionFocus | undefined) => void
}) {
  const viewport = useViewport(signal, samplingHz)
  const animationRef = useRef<number>()
  const [showPeaks, setShowPeaks] = useState(true)
  const [showIntervals, setShowIntervals] = useState(true)
  const [showEvidence, setShowEvidence] = useState(true)
  const peakSamples = useMemo(() => observations
    .filter(observation => observation.code === 'r_peak')
    .map(observation => Number(observation.value))
    .filter(sample => Number.isFinite(sample)), [observations])
  const intervals = useMemo(() => observations
    .filter(observation => observation.code === 'rr_interval' && observation.locator.kind === 'signal')
    .map(observation => observation.locator)
    .filter((locator): locator is Extract<Locator, { kind: 'signal' }> => locator.kind === 'signal'), [observations])
  const sections = useMemo(() => deriveSections(observations, evidence, {
    signalLength: signal.length, samplingHz,
  }), [evidence, observations, samplingHz, signal.length])
  const selectedRange = useMemo(() => signalRange(selected?.locator, signal.length), [selected, signal.length])
  const quality = useMemo(() => beatQuality(peakSamples, signal.length, samplingHz), [peakSamples, samplingHz, signal.length])

  const focusRange = useCallback((range: SampleRange) => {
    const margin = Math.max(1, Math.round((range.end - range.start) * 0.15))
    const target = clampRange({ start: range.start - margin, end: range.end + margin }, signal.length)
    const initial = viewport.rangeRef.current
    if (reduceMotion()) {
      viewport.setRange(target)
      return
    }
    if (animationRef.current !== undefined) cancelFrame(animationRef.current)
    const startedAt = performance.now()
    const animate = (now: number) => {
      const progress = Math.min(1, (now - startedAt) / 240)
      const eased = 1 - (1 - progress) ** 3
      viewport.setRange({
        start: Math.round(initial.start + (target.start - initial.start) * eased),
        end: Math.round(initial.end + (target.end - initial.end) * eased),
      })
      if (progress < 1) animationRef.current = requestFrame(animate)
      else animationRef.current = undefined
    }
    animationRef.current = requestFrame(animate)
  }, [signal.length, viewport.setRange, viewport.rangeRef])

  useEffect(() => () => {
    if (animationRef.current !== undefined) cancelFrame(animationRef.current)
  }, [])

  useEffect(() => {
    if (!selectedRange) return
    focusRange(selectedRange)
  }, [focusRange, selectedRange])

  useEffect(() => {
    if (!selectedSection) return
    focusRange(selectedSection.range)
  }, [focusRange, selectedSection?.id])

  const handleKeyDown = (event: React.KeyboardEvent<HTMLElement>) => {
    if ((event.target as HTMLElement).getAttribute('role') === 'slider') return
    const current = viewport.rangeRef.current
    const width = current.end - current.start
    if (event.key === '+' || event.key === '=') { event.preventDefault(); viewport.zoom(1.5) }
    if (event.key === '-') { event.preventDefault(); viewport.zoom(0.67) }
    if (event.key === '0') { event.preventDefault(); viewport.reset() }
    if (event.key === 'ArrowLeft') { event.preventDefault(); viewport.pan(-width * 0.2) }
    if (event.key === 'ArrowRight') { event.preventDefault(); viewport.pan(width * 0.2) }
  }

  const duration = signal.length / Math.max(1, samplingHz)
  const selectedWindow = selectedRange ? [selectedRange.start, selectedRange.end] as [number, number] : undefined
  const summaryNote = selected && !selectedWindow
    ? 'Medida global: no tiene un intervalo único'
    : selectedWindow && showEvidence
      ? 'Intervalo usado en la medición'
      : 'Elegí un tramo en la barra inferior o una evidencia para ubicarla.'

  return <section className="section-panel ecg-viewer" aria-labelledby="ecg-title" onKeyDown={handleKeyDown} tabIndex={0}>
    <div className="section-heading">
      <div><h2 id="ecg-title">Visor ECG</h2><p>{lead} · señal en mV</p></div>
      <span className="quality"><i className="quality-dot" />{samplingHz} Hz</span>
    </div>
    <div className="viewer-toolbar">
      <div className="viewer-controls" aria-label="Controles del visor">
        <button className="viewer-control" type="button" aria-label="Alejar" onClick={() => viewport.zoom(0.67)}>-</button>
        <button className="viewer-control" type="button" aria-label="Acercar" onClick={() => viewport.zoom(1.5)}>+</button>
        <button className="viewer-control" type="button" onClick={viewport.reset}>Restablecer</button>
      </div>
      <div className="layer-controls" aria-label="Capas del visor">
        <label className="layer-toggle"><input type="checkbox" checked={showPeaks} onChange={event => setShowPeaks(event.target.checked)} />Picos R</label>
        <label className="layer-toggle"><input type="checkbox" checked={showIntervals} onChange={event => setShowIntervals(event.target.checked)} />Intervalos RR</label>
        <label className="layer-toggle"><input type="checkbox" checked={showEvidence} onChange={event => setShowEvidence(event.target.checked)} />Ventana de evidencia</label>
      </div>
    </div>
    <div className="focus-region" title="La reducción de la vista general es solo visual; las mediciones usan las muestras originales.">
      <div className="focus-region-heading"><h3>Vista general</h3><span>Registro completo · {duration.toFixed(2)} s</span></div>
      <FocusOverview signal={signal} range={viewport.range} samplingHz={samplingHz} onRangeChange={viewport.setRange} />
    </div>
    <div className="focus-region detail-region">
      <div className="focus-region-heading"><h3>Detalle</h3><span>Muestras originales del rango activo</span></div>
      <EcgDetail
        signal={signal}
        samplingHz={samplingHz}
        range={viewport.range}
        peakSamples={peakSamples}
        intervals={intervals}
        selectedWindow={selectedWindow}
        showPeaks={showPeaks}
        showIntervals={showIntervals}
        showEvidence={showEvidence}
        plotPixels={viewport.plotPixels}
        chartRef={viewport.chartRef}
        cursor={viewport.cursor}
        svgRef={viewport.detailSvgRef}
        onPointerDown={viewport.onDetailPointerDown}
        onPointerMove={viewport.onDetailPointerMove}
        onPointerUp={viewport.stopDetailDrag}
        onPointerLeave={() => { viewport.stopDetailDrag(); viewport.setCursor(undefined) }}
      />
      <SectionStrip
        sections={sections}
        signalLength={signal.length}
        selectedSection={selectedSection}
        onSelectSection={onSelectSection ?? (() => undefined)}
        onZoomToSection={focusRange}
      />
    </div>
    <div className="signal-foot"><span>{duration.toFixed(2)} s · {samplingHz} Hz · {peakSamples.length} picos R</span><span>Teclas: + − 0 · flechas · arrastre</span></div>
    {quality.warn && <p className="beat-quality-warning" role="note">
      <strong>Pocos latidos detectados: el puntaje puede no ser representativo.</strong>
      <span>Razones: {quality.reasons.join(' · ')}.</span>
      <small>Umbrales de ingeniería, no clínicos; no cambian la predicción ni la abstención.</small>
    </p>}
    <p className="summary-note">{summaryNote}</p>
  </section>
}
