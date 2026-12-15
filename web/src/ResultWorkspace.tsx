import { useEffect, useState } from 'react'
import { AnalysisSummary } from './AnalysisSummary'
import { CaseHeader } from './CaseHeader'
import { ExamRenderer } from './exam/ExamRenderer'
import { Finish } from './journey/Finish'
import { InspectorTabs } from './InspectorTabs'
import { ModelCard } from './ModelCard'
import type { CaseData, EvidenceItem, ModelProvenance } from './types'
import type { HealthCapabilities } from './api/client'
import type { SectionFocus } from './exam/sections'

export function ResultWorkspace({ data, caseId, source, capabilities, healthProvenance, fallbackReason, selected, onSelect, onChange, onRetry, onNewAnalysis, onCases }: {
  data: CaseData; caseId: string; source: 'api' | 'fixture'; capabilities: HealthCapabilities; fallbackReason: string; selected?: EvidenceItem
  healthProvenance?: ModelProvenance
  onSelect: (item: EvidenceItem | undefined) => void; onChange: (caseId: string) => void; onRetry: () => void; onNewAnalysis: () => void; onCases: () => void
}) {
  const [section, setSection] = useState<SectionFocus>()
  useEffect(() => { setSection(undefined) }, [data.id])
  const selectSection = (nextSection: SectionFocus | undefined) => {
    setSection(nextSection)
    onSelect(undefined)
  }
  const locateEvidence = (item: EvidenceItem) => {
    setSection(undefined)
    onSelect(item)
  }
  return <>
    {source === 'fixture' && <div className="fallback-notice" role="status"><span>{fallbackReason || 'Datos de ejemplo: la API no respondió'}</span><button type="button" className="viewer-control" onClick={onRetry}>Reintentar</button></div>}
    <div className="workspace">
      <div className="primary-column">
        <CaseHeader caseId={caseId} source={source} data={data} onChange={onChange} />
        <AnalysisSummary data={data} source={source} fallbackReason={fallbackReason} />
        <ExamRenderer exam={data.exam} data={data} selected={selected} selectedSection={section} onSelectSection={selectSection} />
      </div>
      <aside className="inspector-column" aria-label="Inspector de evidencia">
        <InspectorTabs data={data} selected={selected} section={section} capabilities={capabilities} onLocate={locateEvidence} />
        <ModelCard data={data} source={source} healthProvenance={healthProvenance} />
      </aside>
    </div>
    <Finish onNewAnalysis={onNewAnalysis} onCases={onCases} />
  </>
}
