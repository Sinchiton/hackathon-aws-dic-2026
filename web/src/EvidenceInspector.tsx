import type { CaseData, Direction, EvidenceItem, Observation } from './types'
import {
  directionLabels, directionTitles, featureDefinition, formatEsAr,
  groupEvidence, locatorIsInterval, modelClassLabel, observationFor, sourceFor,
  FEATURE_DEFINITIONS,
} from './evidence'

const directions: Direction[] = ['support', 'against', 'uncertain']

function observationName(observation?: Observation) {
  if (!observation) return ''
  if (FEATURE_DEFINITIONS[observation.code]) return featureDefinition(observation.code).name
  const names: Record<string, string> = {
    signal_quality: 'Calidad de señal', signal_quality_score: 'Puntaje de calidad de señal', rr_interval: 'Intervalo RR', r_peak: 'Pico R',
  }
  return names[observation.code] ?? observation.code
}

const UNIT_LABELS: Record<string, string> = { engineering_score: 'puntaje de ingeniería', sample: 'muestra' }

function unitLabel(unit: string) {
  return UNIT_LABELS[unit] ?? unit
}

function signedNumber(value: number) {
  return `${value >= 0 ? '+' : ''}${formatEsAr(value)}`
}

function ContributionBar({ item, maximum }: { item: EvidenceItem; maximum: number }) {
  if (!item.contribution) return null
  const { logit } = item.contribution
  const width = maximum > 0 ? Math.abs(logit) / maximum * 100 : 0
  return <div className="contribution" aria-label={`Contribución ${signedNumber(logit)}; ${directionLabels[item.direction]}`}>
    <div className="contribution-track" aria-hidden="true"><span style={{ width: `${width}%` }} /></div>
    <span className="contribution-value">logit {signedNumber(logit)} · {directionLabels[item.direction]}</span>
  </div>
}

function TechnicalDetails({ item }: { item: EvidenceItem }) {
  const contribution = item.contribution
  return <details className="technical-details">
    <summary>Limitaciones y detalle técnico</summary>
    {item.limitations.length > 0 && <p className="limitations"><strong>Limitaciones:</strong> {item.limitations.join(' · ')}</p>}
    <dl>
      <div><dt>method</dt><dd>{item.method}</dd></div>
      <div><dt>id</dt><dd>{item.id}</dd></div>
      {item.observation_id && <div><dt>observation_id</dt><dd>{item.observation_id}</dd></div>}
      {contribution && <>
        <div><dt>feature</dt><dd>{contribution.feature}</dd></div>
        <div><dt>weight</dt><dd>{formatEsAr(contribution.weight)}</dd></div>
        <div><dt>standardized_value</dt><dd>{formatEsAr(contribution.standardized_value)}</dd></div>
        <div><dt>logit</dt><dd>{signedNumber(contribution.logit)}</dd></div>
      </>}
      {item.locator && <div><dt>locator</dt><dd><code>{JSON.stringify(item.locator)}</code></dd></div>}
      <div><dt>claim</dt><dd>{item.claim}</dd></div>
    </dl>
  </details>
}

function EvidenceItemView({ item, data, maximum, onLocate, onViewSource }: {
  item: EvidenceItem; data: CaseData; maximum: number; onLocate: (item: EvidenceItem) => void; onViewSource: (sourceId: string) => void
}) {
  const observation = observationFor(item, data.observations)
  const feature = item.contribution
    ? featureDefinition(item.contribution.feature)
    : observation && FEATURE_DEFINITIONS[observation.code] ? featureDefinition(observation.code) : undefined
  const title = feature?.name ?? (observationName(observation) || item.claim)
  const explanation = feature?.definition || item.claim
  const intervalLabel = locatorIsInterval(item) ? 'Intervalo usado en la medición' : ''
  return <article className={`evidence-item ${item.direction}`}>
    <div className="evidence-item-heading">
      <div>
        <span className="evidence-type">{item.contribution ? 'Contribución del modelo' : 'Medición'}</span>
        <h4>{title}</h4>
      </div>
      <span className="direction-label"><span className="direction-dot" aria-hidden="true" />{directionLabels[item.direction]}</span>
    </div>
    {observation && <p className="measurement"><strong>{formatEsAr(observation.value)}</strong> <span>{feature?.unit || unitLabel(observation.unit)}</span></p>}
    <ContributionBar item={item} maximum={maximum} />
    <p className="evidence-explanation">{explanation}</p>
    <div className="evidence-actions">
      <button className="locator-link" type="button" onClick={() => onLocate(item)} aria-label={`Ubicar evidencia ${item.id}${intervalLabel ? ` · ${intervalLabel}` : ''}`}>
        Ubicar{intervalLabel && <span className="locator-context"> · {intervalLabel}</span>}
      </button>
    </div>
    {item.source_ids.length > 0 && <div className="evidence-sources"><strong>Fuente(s):</strong> {item.source_ids.map((id, index) => {
      const source = sourceFor(id, data.sources)
      return <span key={id}>{index > 0 && ' · '}{source ? <><a href={source.url} target="_blank" rel="noopener noreferrer">{source.title}</a> <button className="source-action" type="button" onClick={() => onViewSource(id)}>Ver en Literatura</button></> : id}</span>
    })}</div>}
    <TechnicalDetails item={item} />
  </article>
}

export function EvidenceInspector({ fixture, onLocate, onViewSource }: {
  fixture: CaseData; onLocate: (item: EvidenceItem) => void; onViewSource?: (sourceId: string) => void
}) {
  const contributions = fixture.evidence.flatMap(item => item.contribution ? [Math.abs(item.contribution.logit)] : [])
  const maximum = Math.max(0, ...contributions)
  const handleViewSource = onViewSource ?? (() => undefined)
  return <section className="evidence-inspector" aria-labelledby="evidence-title">
    <div className="section-heading">
      <div><h2 id="evidence-title">Inspector de evidencia</h2><p>{fixture.evidence.length} elementos trazables{fixture.prediction && <> · clase del modelo: <strong>{modelClassLabel(fixture.prediction.target)}</strong></>}</p></div>
      <span className="badge" aria-label={`${fixture.evidence.length} evidencias`}>{fixture.evidence.length}</span>
    </div>
    {directions.map(direction => {
      const items = groupEvidence(fixture.evidence, direction)
      return <section className={`evidence-group ${direction}`} key={direction} aria-labelledby={`evidence-group-${direction}`}>
        <h3 id={`evidence-group-${direction}`}><span className="direction-dot" aria-hidden="true" />{directionTitles[direction]} <small>{items.length}</small></h3>
        {items.length === 0 && <p className="empty-group">Sin elementos.</p>}
        {items.map(item => <EvidenceItemView key={item.id} item={item} data={fixture} maximum={maximum} onLocate={onLocate} onViewSource={handleViewSource} />)}
      </section>
    })}
    <p className="inspector-notice" role="note">Una contribución positiva no es un criterio médico confirmatorio.</p>
  </section>
}
