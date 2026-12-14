import { useEffect, useState } from 'react'
import { AppFooter } from './AppFooter'
import { FIXTURES } from './fixtures'
import { ErrorState } from './journey/ErrorState'
import { Home } from './journey/Home'
import { NewAnalysis } from './journey/NewAnalysis'
import { Processing } from './journey/Processing'
import { Validation } from './journey/Validation'
import { useAnalysisFlow } from './journey/useAnalysisFlow'
import { ResultWorkspace } from './ResultWorkspace'
import { useCapabilities } from './api/useCapabilities'
import './styles.css'
import type { EvidenceItem } from './types'

export default function App() {
  const flow = useAnalysisFlow()
  const { capabilities } = useCapabilities()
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
      <div key={flow.state} className="view-enter">
        {flow.state === 'home' && <Home onNewAnalysis={flow.goToNewAnalysis} onExplore={flow.goToCases} />}
        {flow.state === 'intake' && <NewAnalysis cases={FIXTURES} selectedCaseId={flow.caseId} invalidMessage={flow.routeError} capabilities={capabilities} onSelectCase={flow.selectCase} onAnalyzeUpload={flow.analyzeUpload} />}
        {flow.state === 'validating' && flow.data && <Validation data={flow.data} onAnalyze={flow.analyzeSelected} />}
        {flow.state === 'analyzing' && <Processing caseId={flow.caseId} onCancel={flow.cancelAnalysis} />}
        {flow.state === 'error' && <ErrorState message={flow.errorMessage} showExample={Boolean(flow.caseId)} onRetry={flow.retry} onCases={flow.goToCases} onExample={flow.showExample} />}
        {flow.state === 'result' && flow.data && <ResultWorkspace data={flow.data} caseId={flow.caseId ?? flow.data.id} source={flow.source} capabilities={capabilities} fallbackReason={flow.fallbackReason} selected={selected} onSelect={setSelected} onChange={flow.selectCase} onRetry={flow.retry} onNewAnalysis={flow.goToNewAnalysis} onCases={flow.goToCases} />}
        {flow.state !== 'home' && <AppFooter />}
      </div>
    </main>
  </div>
}
