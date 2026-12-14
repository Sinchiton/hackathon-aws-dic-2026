import { useEffect, useState } from 'react'
import { AppFooter } from './AppFooter'
import { CaseHeader } from './CaseHeader'
import { AnalysisSummary } from './AnalysisSummary'
import { ExamRenderer } from './exam/ExamRenderer'
import { EvidenceInspector } from './EvidenceInspector'
import { ClinicalSources } from './ClinicalSources'
import { ModelCard } from './ModelCard'
import { FIXTURES } from './fixtures'
import { ErrorState } from './journey/ErrorState'
import { Finish } from './journey/Finish'
import { Home } from './journey/Home'
import { NewAnalysis } from './journey/NewAnalysis'
import { Processing } from './journey/Processing'
import { Validation } from './journey/Validation'
import { useAnalysisFlow } from './journey/useAnalysisFlow'
import './styles.css'
import type { CaseData, EvidenceItem } from './types'

export default function App() {
  const flow = useAnalysisFlow()
  const [selected, setSelected] = useState<EvidenceItem>()

  useEffect(() => setSelected(undefined), [flow.caseId])
  useEffect(() => {
    if (flow.state !== 'result') return
    const heading = document.querySelector<HTMLElement>('.analysis-summary h1')
    if (!heading) return
    heading.tabIndex = -1
    heading.focus()
  }, [flow.state, flow.caseId, flow.data])

  return <div className="app-shell">
    <a className="skip-link" href="#main-content">Saltar al contenido</a>
    <header className="topbar">
      <a className="brand" href="#/" aria-label="VitalGraph, ir al inicio"><span className="brand-mark">V</span><strong>VitalGraph</strong></a>
      <nav className="topbar-actions" aria-label="Acciones principales">
        <button className="topbar-action" type="button" onClick={flow.goToNewAnalysis}>Nuevo análisis</button>
      </nav>
    </header>
    <main id="main-content">
      {flow.state === 'home' && <Home onNewAnalysis={flow.goToNewAnalysis} onExplore={flow.goToCases} />}
      {flow.state === 'intake' && <NewAnalysis cases={FIXTURES} selectedCaseId={flow.caseId} invalidMessage={flow.routeError} onSelectCase={flow.selectCase} />}
      {flow.state === 'validating' && flow.data && <Validation data={flow.data} onAnalyze={flow.analyzeSelected} />}
      {flow.state === 'analyzing' && <Processing caseId={flow.caseId} onCancel={flow.cancelAnalysis} />}
      {flow.state === 'error' && <ErrorState message={flow.errorMessage} onRetry={flow.retry} onCases={flow.goToCases} onExample={flow.showExample} />}
      {flow.state === 'result' && flow.data && <ResultWorkspace data={flow.data} caseId={flow.caseId ?? flow.data.id} source={flow.source} fallbackReason={flow.fallbackReason} selected={selected} onSelect={setSelected} onChange={flow.selectCase} onRetry={flow.retry} onNewAnalysis={flow.goToNewAnalysis} onCases={flow.goToCases} />}
      {flow.state !== 'home' && <AppFooter />}
    </main>
  </div>
}

function ResultWorkspace({ data, caseId, source, fallbackReason, selected, onSelect, onChange, onRetry, onNewAnalysis, onCases }: {
  data: CaseData; caseId: string; source: 'api' | 'fixture'; fallbackReason: string; selected?: EvidenceItem
  onSelect: (item: EvidenceItem | undefined) => void; onChange: (caseId: string) => void; onRetry: () => void; onNewAnalysis: () => void; onCases: () => void
}) {
  return <>
    {source === 'fixture' && <div className="fallback-notice" role="status"><span>{fallbackReason || 'Datos de ejemplo: la API no respondió'}</span><button type="button" className="viewer-control" onClick={onRetry}>Reintentar</button></div>}
    <div className="workspace">
      <div className="primary-column">
        <CaseHeader caseId={caseId} source={source} data={data} cases={FIXTURES} onChange={onChange} />
        <AnalysisSummary data={data} source={source} fallbackReason={fallbackReason} />
        <ExamRenderer exam={data.exam} data={data} selected={selected} />
      </div>
      <aside className="inspector-column" aria-label="Inspector de evidencia">
        <EvidenceInspector fixture={data} onLocate={onSelect} />
        <ClinicalSources data={data} />
        <ModelCard />
      </aside>
    </div>
    <Finish onNewAnalysis={onNewAnalysis} onCases={onCases} />
  </>
}
