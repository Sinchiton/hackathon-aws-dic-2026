import { humanizeText, measurementName } from './clinicalLanguage'
import type { CaseData, Direction, EvidenceItem, Observation } from './types'
import { directionLabels, featureDefinition, formatEsAr, FEATURE_DEFINITIONS, observationFor, sourceFor } from './evidence'

const directionIcon: Record<Direction, string> = { support: '↑', against: '↓', uncertain: '?' }
const observationNames: Record<string, string> = { signal_quality: 'Calidad de señal', signal_quality_score: 'Puntaje de calidad de señal', rr_interval: 'Intervalo RR', r_peak: 'Pico R' }
const units: Record<string, string> = { engineering_score: 'puntaje de ingeniería', sample: 'muestra' }

function observationName(observation?: Observation) {
  if (!observation) return ''
  return FEATURE_DEFINITIONS[observation.code] ? featureDefinition(observation.code).name : observationNames[observation.code] ?? measurementName(observation.code)
}

export function DivergingBar({ item, maximum }: { item: EvidenceItem; maximum: number }) {
  const value = item.contribution?.logit ?? 0
  const width = maximum ? Math.min(50, Math.abs(value) / maximum * 50) : 0
  return <div className={`diverging-bar ${item.direction}`} aria-label={`Contribución ${value >= 0 ? '+' : ''}${formatEsAr(value)}; ${directionLabels[item.direction]}`}>
    <div className="diverging-track"><span className="diverging-zero" /><span className="diverging-fill" style={{ width: `${width}%` }} /></div><span className="diverging-value">{value >= 0 ? '+' : ''}{formatEsAr(value)}</span>
  </div>
}

function presentation(item: EvidenceItem, data: CaseData) {
  const observation = observationFor(item, data.observations)
  const contribution = item.contribution
  const feature = contribution ? featureDefinition(contribution.feature) : observation && FEATURE_DEFINITIONS[observation.code] ? featureDefinition(observation.code) : undefined
  return { contribution, feature, title: feature?.name ?? (observationName(observation) || humanizeText(item.claim)), measurement: observation ? `${formatEsAr(observation.value)} ${feature?.unit ?? units[observation.unit] ?? observation.unit}` : undefined, sources: item.source_ids.filter(id => Boolean(sourceFor(id, data.sources))) }
}

export function EvidenceDetail({ item, data, maximum, onLocate, onViewSource }: { item: EvidenceItem; data: CaseData; maximum: number; onLocate: (item: EvidenceItem) => void; onViewSource: (sourceId: string) => void }) {
  const { contribution, feature, title, measurement, sources } = presentation(item, data)
  return <>
    <div className="selected-evidence-heading"><div><p className="eyebrow">Tramo seleccionado</p><h2>{title}</h2>{measurement && <p className="measurement">{measurement}</p>}</div><span className={`direction-label ${item.direction}`}><span className="direction-icon" aria-hidden="true">{directionIcon[item.direction]}</span>{directionLabels[item.direction]}</span></div>
    <DivergingBar item={item} maximum={maximum} />
    <div className="evidence-detail selected-evidence-detail"><p>{feature?.definition || humanizeText(item.claim)}</p>{contribution && <p className="technical-copy">Contribución matemática al logit: <code>{formatEsAr(contribution.logit)}</code>. No implica causalidad.</p>}
      <div className="evidence-detail-actions"><button className="locator-link" type="button" onClick={() => onLocate(item)}>Ubicar en el ECG</button>{sources.length > 0 && <div className="evidence-source-chips" aria-label="Fuentes de esta evidencia">{sources.map((id, index) => <button type="button" key={id} onClick={() => onViewSource(id)}>[{index + 1}]</button>)}</div>}</div>
      {item.limitations.length > 0 && <details className="limitations-accordion"><summary>Limitaciones</summary><p>{item.limitations.join(' · ')}</p></details>}
    </div>
  </>
}

function EvidenceRow({ item, data, maximum, onLocate, onViewSource }: { item: EvidenceItem; data: CaseData; maximum: number; onLocate: (item: EvidenceItem) => void; onViewSource: (sourceId: string) => void }) {
  const { feature, measurement, title, sources } = presentation(item, data)
  return <details className={`evidence-item ${item.direction}`}>
    <summary className="evidence-row"><span className="evidence-row-copy"><strong>{title}</strong>{measurement && <span className="measurement">{measurement}</span>}</span><span className="direction-label"><span className="direction-icon" aria-hidden="true">{directionIcon[item.direction]}</span>{directionLabels[item.direction]}</span><DivergingBar item={item} maximum={maximum} /></summary>
    <div className="evidence-detail"><p>{feature?.definition || humanizeText(item.claim)}</p>{item.contribution && <p className="technical-copy">Contribución matemática al logit: <code>{formatEsAr(item.contribution.logit)}</code>. No implica causalidad.</p>}
      <div className="evidence-detail-actions"><button className="locator-link" type="button" onClick={() => onLocate(item)}>Ubicar</button>{sources.length > 0 && <div className="evidence-source-chips" aria-label="Fuentes de esta evidencia">{sources.map((id, index) => <button type="button" key={id} onClick={() => onViewSource(id)}>[{index + 1}]</button>)}</div>}</div>
      {item.limitations.length > 0 && <details className="limitations-accordion"><summary>Limitaciones</summary><p>{item.limitations.join(' · ')}</p></details>}
      <details className="technical-details"><summary>Detalle técnico</summary><dl><div><dt>Método</dt><dd>{item.method}</dd></div><div><dt>ID</dt><dd>{item.id}</dd></div>{item.observation_id && <div><dt>Observación</dt><dd>{item.observation_id}</dd></div>}</dl></details>
    </div>
  </details>
}

export function EvidenceInspector({ fixture, onLocate, onViewSource }: { fixture: CaseData; onLocate: (item: EvidenceItem) => void; onViewSource?: (sourceId: string) => void }) {
  const maximum = Math.max(0, ...fixture.evidence.map(item => Math.abs(item.contribution?.logit ?? 0)))
  const viewSource = onViewSource ?? (() => undefined)
  return <section className="evidence-inspector" aria-labelledby="evidence-title"><div className="section-heading"><div><h2 id="evidence-title">Todos los hallazgos</h2><p>{fixture.evidence.length} mediciones y observaciones trazables</p></div></div>{fixture.evidence.length === 0 && <p className="inspector-empty">No hay evidencias disponibles para este análisis.</p>}<div className="evidence-list">{fixture.evidence.map(item => <EvidenceRow key={item.id} item={item} data={fixture} maximum={maximum} onLocate={onLocate} onViewSource={viewSource} />)}</div><p className="inspector-notice" role="note">Una contribución positiva no es un criterio médico confirmatorio.</p></section>
}
