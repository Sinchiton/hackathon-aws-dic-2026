import type { EvidenceItem } from './types'
import { humanizeText } from './clinicalLanguage'
import { formatEsAr } from './evidence'
import { overlappingEvidence, type RhythmClass, type SectionFocus } from './exam/sections'

function formatSeconds(value: number | undefined) {
  return value === undefined ? 'No disponible' : `${formatEsAr(value)} s`
}

function formatSignedSeconds(value: number | undefined) {
  if (value === undefined) return 'No disponible'
  return `${value >= 0 ? '+' : ''}${formatEsAr(value)} s`
}

function formatMilliseconds(value: number | undefined) {
  if (value === undefined) return 'No disponible'
  const sign = value >= 0 ? '+' : ''
  return `${sign}${Math.round(value * 1000).toLocaleString('es-AR')} ms`
}

function rhythmDescription(rhythmClass: RhythmClass) {
  if (rhythmClass === 'longer') return 'Este intervalo RR es más largo que el promedio del registro.'
  if (rhythmClass === 'shorter') return 'Este intervalo RR es más corto que el promedio del registro.'
  if (rhythmClass === 'typical') return 'Este intervalo RR está dentro de una desviación estándar del promedio del registro.'
  return 'No se puede clasificar este tramo con las métricas disponibles.'
}

export function formatSectionContext(section: SectionFocus) {
  const mean = formatSeconds(section.meanRrSeconds)
  const rr = formatSeconds(section.rrSeconds)
  const difference = section.deviationSeconds === undefined
    ? 'diferencia no disponible'
    : `${formatSignedSeconds(section.deviationSeconds)} sobre el promedio del registro (${mean})`
  return `${section.label} · RR ${rr} · ${difference}`
}

export function SectionDetail({ section, evidence, samplingHz, onLocate }: {
  section: SectionFocus
  evidence: EvidenceItem[]
  samplingHz: number
  onLocate: (item: EvidenceItem) => void
}) {
  const coveredEvidence = overlappingEvidence(section, evidence)
  const startSeconds = section.range.start / Math.max(1, samplingHz)
  const endSeconds = section.range.end / Math.max(1, samplingHz)
  return <div className="section-detail">
    <p className="eyebrow">Tramo seleccionado</p>
    <h2>{section.label} · de {formatEsAr(startSeconds)} s a {formatEsAr(endSeconds)} s</h2>
    <dl className="section-measurements">
      <div><dt>RR del tramo</dt><dd>{formatSeconds(section.rrSeconds)}</dd></div>
      <div><dt>Promedio del registro</dt><dd>{formatSeconds(section.meanRrSeconds)}</dd></div>
      <div><dt>Diferencia</dt><dd>{formatMilliseconds(section.deviationSeconds)}</dd></div>
    </dl>
    <p className="section-rhythm-copy">{rhythmDescription(section.rhythmClass)}</p>
    <p className="section-engineering-note">La comparación usa 1 DE como valor de ingeniería, no clínico.</p>
    <div className="section-evidence">
      <h3>Evidencia del análisis que cubre este tramo</h3>
      {coveredEvidence.length > 0
        ? <div className="section-evidence-list">{coveredEvidence.map(item => <button className="locator-link" type="button" key={item.id} onClick={() => onLocate(item)}>{item.id} · {humanizeText(item.claim)}</button>)}</div>
        : <p className="inspector-empty">No hay una evidencia con ventana localizada que cubra este tramo.</p>}
    </div>
    <p className="inspector-notice" role="note">Las evidencias del modelo son globales del registro; el tramo muestra su medición local.</p>
  </div>
}
