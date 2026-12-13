import { useEffect, useState } from 'react'
import { AbstentionBanner } from './AbstentionBanner'
import { AppFooter } from './AppFooter'
import { CaseHeader } from './CaseHeader'
import { loadCase } from './api/client'
import { EvidencePanel } from './EvidencePanel'
import { FIXTURES } from './fixtures'
import { ModelCard } from './ModelCard'
import { RecommendationCard } from './RecommendationCard'
import { SignalChart } from './SignalChart'
import type { CaseData, EvidenceItem } from './types'
import './styles.css'

export default function App() {
  const [caseId, setCaseId] = useState(FIXTURES[0].id)
  const [data, setData] = useState<CaseData>(FIXTURES[0])
  const [selected, setSelected] = useState<EvidenceItem>()
  const [source, setSource] = useState<'api' | 'fixture'>('fixture')
  const [fallbackReason, setFallbackReason] = useState('')

  useEffect(() => {
    const fallback = FIXTURES.find(item => item.id === caseId) ?? FIXTURES[0]
    const controller = new AbortController()
    setSelected(undefined)
    loadCase(caseId, fallback, controller.signal).then(result => {
      if (controller.signal.aborted) return
      setData(result.data)
      setSource(result.source)
      setFallbackReason(result.source === 'fixture' ? result.reason : '')
    })
    return () => controller.abort()
  }, [caseId])

  const abstainReason = data.prediction?.abstain_reason ?? data.abstain_reason ?? undefined
  const quality = data.prediction?.quality ?? 'poor'
  return <div className="app-shell">
    <header className="topbar">
      <div className="brand"><span className="brand-mark">V</span><strong>VitalGraph</strong></div>
      <CaseHeader caseId={caseId} source={source} data={data} cases={FIXTURES} onChange={setCaseId} />
      <span className="api-status"><i />{source === 'api' ? 'API' : 'Datos de ejemplo'}</span>
    </header>
    <main>
      {source === 'fixture' && <div className="fallback-notice" role="status">Datos de ejemplo: la API no respondió.</div>}
      <section className="signal-panel">
        <div className="section-heading"><div><h1>Señal ECG</h1><span>{data.exam.modality.leads[0]}</span></div>
          <span className="quality"><i className={quality} />{quality === 'poor' ? 'limitada' : 'adecuada'}</span></div>
        <SignalChart signal={data.signal} selected={selected} samplingHz={data.exam.modality.sampling_hz} />
      </section>
      {abstainReason && <AbstentionBanner reason={abstainReason} />}
      <div className="workspace-grid">
        <div className="left-column"><RecommendationCard data={data} abstainReason={abstainReason} />
          <ModelCard data={data} /></div>
        <EvidencePanel fixture={data} onLocate={setSelected} />
      </div>
      <AppFooter />
    </main>
  </div>
}
