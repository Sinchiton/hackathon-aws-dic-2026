import { AnalysisSummary } from './AnalysisSummary'
import { CaseHeader } from './CaseHeader'
import { ExamRenderer } from './exam/ExamRenderer'
import { FIXTURES } from './fixtures'
import { EvidenceInspector } from './EvidenceInspector'
import { Finish } from './journey/Finish'
import { InspectorTabs } from './InspectorTabs'
import { ModelCard } from './ModelCard'
import type { CaseData, EvidenceItem } from './types'
import type { HealthCapabilities } from './api/client'

export function ResultWorkspace({ data, caseId, source, capabilities, fallbackReason, selected, onSelect, onChange, onRetry, onNewAnalysis, onCases }: {
  data: CaseData; caseId: string; source: 'api' | 'fixture'; capabilities: HealthCapabilities; fallbackReason: string; selected?: EvidenceItem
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
        <InspectorTabs data={data} capabilities={capabilities} onLocate={onSelect} />
        <ModelCard data={data} />
      </aside>
    </div>
    <Finish onNewAnalysis={onNewAnalysis} onCases={onCases} />
  </>
}
