import { useEffect, useMemo, useState } from 'react'
import type { EvidenceItem, Locator, Observation } from '../types'
import { beatQuality } from './beatQuality'
import { EcgDetail } from './EcgDetail'
import { FocusOverview } from './FocusOverview'
import { clampRange, type SampleRange } from './viewport'
import { useViewport } from './useViewport'

function signalRange(locator: Locator | undefined, length: number): SampleRange | undefined {
  if (locator?.kind !== 'signal') return undefined
  return clampRange({ start: locator.start_sample, end: locator.end_sample }, length)
}

export function EcgViewer({
  signal, samplingHz, observations, selected, lead,
}: {
  signal: number[]
  samplingHz: number
  observations: Observation[]
  selected?: EvidenceItem
  lead: string
}) {
  const viewport = useViewport(signal, samplingHz)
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
  const selectedRange = useMemo(() => signalRange(selected?.locator, signal.length), [selected, signal.length])
  const quality = useMemo(() => beatQuality(peakSamples, signal.length, samplingHz), [peakSamples, samplingHz, signal.length])

  useEffect(() => {
    if (!selectedRange) return
    const margin = Math.max(1, (selectedRange.end - selectedRange.start) * 0.2)
    viewport.setRange(clampRange({ start: selectedRange.start - margin, end: selectedRange.end + margin }, signal.length))
  }, [selectedRange, signal.length, viewport.setRange])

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
      : 'Seleccione una evidencia para ubicar su intervalo.'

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
        <button className="viewer-control" type="button" aria-label="Desplazar a la izquierda" onClick={() => viewport.pan(-(viewport.range.end - viewport.range.start) * 0.2)}>←</button>
        <button className="viewer-control" type="button" aria-label="Desplazar a la derecha" onClick={() => viewport.pan((viewport.range.end - viewport.range.start) * 0.2)}>→</button>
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
