import { useEffect, useState } from 'react'
import { EvidencePanel } from './EvidencePanel'
import { loadCase } from './api/client'
import { AbstentionBanner } from './AbstentionBanner'
import { AppFooter } from './AppFooter'
import { CaseHeader } from './CaseHeader'
import { FIXTURES } from './fixtures'
import { ModelCard } from './ModelCard'
import { RecommendationCard } from './RecommendationCard'
import { SignalChart } from './SignalChart'
import { SourceAttribution } from './SourceAttribution'
import type { CaseData, EvidenceItem } from './types'
import './styles.css'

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
    setStatus('loading')
    setSelected(undefined)
    loadCase(caseId, fallback, controller.signal).then(result => {
      if (controller.signal.aborted) return
      setData(result.data)
      setSource(result.source)
      setFallbackReason(result.source === 'fixture' ? result.reason : '')
      setStatus('ready')
    }).catch(() => {
      if (!controller.signal.aborted) setStatus('error')
    })
    return () => controller.abort()
  }, [caseId])

  const abstainReason = data.prediction?.abstain_reason ?? data.abstain_reason ?? undefined
  const quality = data.prediction?.quality ?? 'poor'
  const disclaimer = data.disclaimer ?? 'Research only. This evidence view is not for diagnosis, treatment, or clinical use.'
  return <div className="app-shell">
    <header className="topbar"><div className="brand"><span className="brand-mark">V</span><div><strong>VitalGraph</strong><span>AI / evidence workspace</span></div></div>
      <div className="topbar-meta"><span className="status-dot" />{source === 'api' ? 'API connected' : 'Example data'} <span className="divider" /> schema {data.exam.schema_version}</div>
    </header>
    <main>
      <div className="intro"><div><p className="eyebrow">ECG copilot · research edition</p><h1>Make the signal<br /><em>auditable.</em></h1><p className="lede">A transparent view of model score, localized observations, and the limits around them.</p></div>
        <div className="research-note"><span>◎</span><div><strong>Research only</strong><br />Public data or synthetic fixtures · no clinical use</div></div>
      </div>
      <CaseHeader caseId={caseId} source={source} data={data} cases={FIXTURES} onChange={setCaseId} />
      {source === 'fixture' && <div className="fallback-notice" role="status"><strong>Datos de ejemplo:</strong> la API no respondió. {fallbackReason}</div>}
      {status === 'loading' && <div className="loading" role="status" aria-live="polite">Loading case evidence…</div>}
      {status === 'error' && <div className="error" role="alert">The case could not be displayed.</div>}
      {abstainReason && <AbstentionBanner reason={abstainReason} />}
      <div className="workspace-grid"><div className="left-column">
        <section className="signal-panel"><div className="section-heading"><div><p className="eyebrow">Signal viewer</p><h2>{data.exam.modality.leads[0]} <span>/ {summaryFor(data)}</span></h2></div>
          <span className="quality"><i className={quality} /> quality: {quality}</span></div>
          <SignalChart signal={data.signal} selected={selected} samplingHz={data.exam.modality.sampling_hz} />
          <div className="signal-foot"><span>Source <strong>{data.exam.payload_ref}</strong></span><span>Markers are original sample indices</span></div>
        </section>
        <RecommendationCard data={data} abstainReason={abstainReason} disclaimer={disclaimer} />
        <ModelCard />
        <SourceAttribution data={data} />
      </div><EvidencePanel fixture={data} onLocate={setSelected} /></div>
      <AppFooter disclaimer={disclaimer} />
    </main>
  </div>
}
