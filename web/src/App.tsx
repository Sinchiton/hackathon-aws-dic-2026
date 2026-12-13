import { useEffect, useMemo, useState } from 'react'
import { EvidencePanel } from './EvidencePanel'
import { loadCase } from './api/client'
import { FIXTURES } from './fixtures'
import type { CaseData, EvidenceItem, Locator } from './types'
import './styles.css'

function SignalChart({ signal, selected, samplingHz }: { signal: number[]; selected?: EvidenceItem; samplingHz: number }) {
  const points = useMemo(() => signal.map((value, index) => `${30 + index * (860 / Math.max(signal.length - 1, 1))},${105 - value * 70}`).join(' '), [signal])
  const marker: Extract<Locator, { kind: 'signal' }> | undefined = selected?.locator?.kind === 'signal' ? selected.locator : undefined
  const x = (sample: number) => 30 + sample * (860 / Math.max(signal.length - 1, 1))
  return <div className="chart-wrap"><svg viewBox="0 0 910 150" role="img" aria-label={`ECG trace with locator markers at ${samplingHz} Hz`}>
    <g className="grid">{[25, 55, 85, 115].map(y => <line key={y} x1="30" x2="890" y1={y} y2={y} />)}{[30, 270, 510, 750].map(value => <line key={value} x1={value} x2={value} y1="12" y2="136" />)}</g>
    {marker && <rect className="selection" x={x(marker.start_sample)} width={Math.max(2, x(marker.end_sample) - x(marker.start_sample))} y="12" height="124" rx="4" />}
    <polyline className="trace" points={points} /><line className="axis" x1="30" x2="890" y1="136" y2="136" />
  </svg><div className="axis-labels"><span>0 samples</span><span>{((signal.length / samplingHz) * 1000).toFixed(0)} ms · {samplingHz} Hz</span><span>{Math.max(0, signal.length - 1)} samples</span></div></div>
}

const abstentionText: Record<string, string> = { noise: 'Signal quality is insufficient for a dependable score.', missing_variables: 'A required input variable is missing.', out_of_domain: 'The input is outside the evaluated domain.', error: 'The analysis could not be completed.' }
const summaryFor = (data: CaseData) => data.summary ?? data.exam.kind

export default function App() {
  const [caseId, setCaseId] = useState(FIXTURES[0].id)
  const [data, setData] = useState<CaseData>(FIXTURES[0])
  const [selected, setSelected] = useState<EvidenceItem>()
  const [status, setStatus] = useState<'loading' | 'ready' | 'error'>('ready')
  const [source, setSource] = useState<'api' | 'fixture'>('fixture')
  const [fallbackReason, setFallbackReason] = useState('')

  useEffect(() => {
    const fallback = FIXTURES.find(item => item.id === caseId) ?? FIXTURES[0]
    const controller = new AbortController()
    setStatus('loading'); setSelected(undefined)
    loadCase(caseId, fallback, controller.signal).then(result => {
      if (controller.signal.aborted) return
      setData(result.data); setSource(result.source); setFallbackReason(result.source === 'fixture' ? result.reason : ''); setStatus('ready')
    }).catch(() => { if (!controller.signal.aborted) setStatus('error') })
    return () => controller.abort()
  }, [caseId])

  const abstainReason = data.prediction?.abstain_reason ?? data.abstain_reason ?? undefined
  const quality = data.prediction?.quality ?? 'poor'
  const disclaimer = data.disclaimer ?? 'Research only. This evidence view is not for diagnosis, treatment, or clinical use.'
  return <div className="app-shell">
    <header className="topbar"><div className="brand"><span className="brand-mark">V</span><div><strong>VitalGraph</strong><span>AI / evidence workspace</span></div></div><div className="topbar-meta"><span className="status-dot" />{source === 'api' ? 'API connected' : 'Example data'} <span className="divider" /> schema {data.exam.schema_version}</div></header>
    <main>
      <div className="intro"><div><p className="eyebrow">ECG copilot · research edition</p><h1>Make the signal<br /><em>auditable.</em></h1><p className="lede">A transparent view of model score, localized observations, and the limits around them.</p></div><div className="research-note"><span>◎</span><div><strong>Research only</strong><br />Synthetic fixtures · no clinical use</div></div></div>
      <section className="case-bar"><div><label htmlFor="case-select">CASE SELECTOR</label><select id="case-select" value={caseId} onChange={event => setCaseId(event.target.value)}>{FIXTURES.map(item => <option key={item.id} value={item.id}>{item.label} · {item.id.replace('synthetic-', '')}</option>)}</select></div><div className="case-meta"><span className="synthetic-pill">{source === 'api' ? 'API' : 'EXAMPLE DATA'}</span><span>{data.exam.id}</span><span>•</span><span>{data.exam.modality.leads[0]} / {data.exam.modality.sampling_hz} Hz</span></div></section>
      {source === 'fixture' && <div className="fallback-notice" role="status"><strong>Datos de ejemplo:</strong> la API no respondió. {fallbackReason}</div>}
      {status === 'loading' && <div className="loading" role="status" aria-live="polite">Loading case evidence…</div>}
      {status === 'error' && <div className="error" role="alert">The case could not be displayed.</div>}
      {abstainReason && <div className="abstain-banner" role="alert"><span className="alert-icon">!</span><div><strong>Abstention active</strong><p>{abstentionText[abstainReason] ?? abstainReason} No pattern conclusion is presented.</p></div><span className="abstain-action">INDETERMINATE</span></div>}
      <div className="workspace-grid"><div className="left-column"><section className="signal-panel"><div className="section-heading"><div><p className="eyebrow">Signal viewer</p><h2>{data.exam.modality.leads[0]} <span>/ {summaryFor(data)}</span></h2></div><span className="quality"><i className={quality} /> quality: {quality}</span></div><SignalChart signal={data.signal} selected={selected} samplingHz={data.exam.modality.sampling_hz} /><div className="signal-foot"><span>Source <strong>{data.exam.payload_ref}</strong></span><span>Markers are original sample indices</span></div></section><section className="score-card"><div><p className="eyebrow">Recommendation</p><h2>{data.recommendation.action}</h2><p>{disclaimer}</p></div><strong className="score-value">{abstainReason || !data.prediction ? '—' : data.prediction.score.toFixed(2)}</strong></section></div><EvidencePanel fixture={data} onLocate={setSelected} /></div>
      <footer className="app-footer"><span>VitalGraph AI <b>·</b> schema v1</span><span>{disclaimer}</span><span>Human review required</span></footer>
    </main>
  </div>
}
