import { useEffect, useState } from 'react'
import { AppFooter } from './AppFooter'
import { CaseHeader } from './CaseHeader'
import { loadCase } from './api/client'
import { AnalysisSummary } from './AnalysisSummary'
import { ExamRenderer } from './exam/ExamRenderer'
import { EvidenceInspector } from './EvidenceInspector'
import { ClinicalSources } from './ClinicalSources'
import { FIXTURES } from './fixtures'
import { ModelCard } from './ModelCard'
import type { CaseData, EvidenceItem } from './types'
import './styles.css'

export default function App() {
  const [caseId, setCaseId] = useState(FIXTURES[0].id)
  const [data, setData] = useState<CaseData>(FIXTURES[0])
  const [selected, setSelected] = useState<EvidenceItem>()
  const [source, setSource] = useState<'api' | 'fixture'>('fixture')
  const [fallbackReason, setFallbackReason] = useState('')
  const [loading, setLoading] = useState(true)
  const [attempt, setAttempt] = useState(0)

  useEffect(() => {
    const fallback = FIXTURES.find(item => item.id === caseId) ?? FIXTURES[0]
    const controller = new AbortController()
    setSelected(undefined)
    setLoading(true)
    setFallbackReason('')
    loadCase(caseId, fallback, controller.signal).then(result => {
      if (controller.signal.aborted) return
      setData(result.data)
      setSource(result.source)
      setFallbackReason(result.source === 'fixture' ? result.reason : '')
      setLoading(false)
    })
    return () => controller.abort()
  }, [caseId, attempt])

  return <div className="app-shell">
    <a className="skip-link" href="#main-content">Saltar al contenido</a>
    <header className="topbar">
      <div className="brand"><span className="brand-mark">V</span><strong>VitalGraph</strong></div>
      <CaseHeader caseId={caseId} source={source} data={data} cases={FIXTURES} onChange={setCaseId} />
      <span className="api-status"><i className={`status-dot ${source === 'fixture' ? 'fixture' : ''}`} />{loading ? 'Conectando…' : source === 'api' ? 'API' : 'Datos de ejemplo'}</span>
    </header>
    <main id="main-content">
      {source === 'fixture' && !loading && <div className="fallback-notice" role="status">
        <span>Datos de ejemplo: la API no respondió</span>
        <button type="button" className="viewer-control" onClick={() => setAttempt(value => value + 1)}>Reintentar</button>
      </div>}
      <div className="workspace">
        <div className="primary-column">
          <AnalysisSummary data={data} loading={loading} source={source} fallbackReason={fallbackReason} />
          {loading
            ? <section className="section-panel loading-panel" aria-busy="true"><p>Cargando el trazado del caso…</p></section>
            : <ExamRenderer exam={data.exam} data={data} selected={selected} />}
        </div>
        <aside className="inspector-column" aria-label="Inspector de evidencia">
          {loading
            ? <section className="section-panel loading-panel" aria-busy="true"><p>Cargando evidencia…</p></section>
            : <><EvidenceInspector fixture={data} onLocate={setSelected} /><ClinicalSources data={data} /></>}
          <ModelCard />
        </aside>
      </div>
      <AppFooter />
    </main>
  </div>
}
