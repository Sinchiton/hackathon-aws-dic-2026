import { useEffect, useState } from 'react'
import { ClinicalSources } from './ClinicalSources'
import { EvidenceDetail, EvidenceInspector } from './EvidenceInspector'
import { CopilotPanel } from './copilot/CopilotPanel'
import { formatSectionContext, SectionDetail } from './SectionDetail'
import type { HealthCapabilities } from './api/client'
import type { SectionFocus } from './exam/sections'
import type { CaseData, EvidenceItem } from './types'

export type InspectorTab = 'findings' | 'literature' | 'copilot'
export const INSPECTOR_TABS: InspectorTab[] = ['findings', 'literature']
export function inspectorPanelKey(section?: SectionFocus, selected?: EvidenceItem) {
  return selected?.id ?? section?.id ?? 'empty'
}
export function inspectorTabFromKey(current: InspectorTab, key: string, tabs = INSPECTOR_TABS): InspectorTab | undefined {
  const index = tabs.indexOf(current)
  if (index < 0) return tabs[0]
  if (key === 'ArrowRight') return tabs[(index + 1) % tabs.length]
  if (key === 'ArrowLeft') return tabs[(index - 1 + tabs.length) % tabs.length]
  if (key === 'Home') return tabs[0]
  if (key === 'End') return tabs[tabs.length - 1]
  return undefined
}

export function InspectorTabs({ data, selected, section, onLocate, capabilities }: { data: CaseData; selected?: EvidenceItem; section?: SectionFocus; onLocate: (item: EvidenceItem) => void; capabilities: HealthCapabilities }) {
  const [highlightedSourceId, setHighlightedSourceId] = useState<string>()
  const [literatureOpen, setLiteratureOpen] = useState(false)
  const maximum = Math.max(0, ...data.evidence.map(item => Math.abs(item.contribution?.logit ?? 0)))
  useEffect(() => { setHighlightedSourceId(undefined); setLiteratureOpen(false) }, [data.id])
  const viewSource = (sourceId: string) => { setHighlightedSourceId(sourceId); setLiteratureOpen(true) }
  return <section className="inspector-tabs" aria-label="Secciones del inspector">
    <section className="selected-evidence-panel panel-swap" key={inspectorPanelKey(section, selected)} aria-live="polite">
      {selected
        ? <EvidenceDetail item={selected} data={data} maximum={maximum} onLocate={onLocate} onViewSource={viewSource} />
        : section
          ? <SectionDetail section={section} evidence={data.evidence} samplingHz={data.exam.modality.sampling_hz} onLocate={onLocate} />
          : <><p className="eyebrow">Tramo seleccionado</p><h2>Elegí un tramo en la barra del ECG</h2><p className="inspector-empty">Las mediciones vinculadas aparecerán aquí con su contribución, fuentes y limitaciones.</p></>}
    </section>
    <details className="inspector-disclosure"><summary>Todos los hallazgos <span>{data.evidence.length}</span></summary><EvidenceInspector fixture={data} onLocate={onLocate} onViewSource={viewSource} /></details>
    <details className="inspector-disclosure literature-disclosure" open={literatureOpen} onToggle={event => setLiteratureOpen(event.currentTarget.open)}><summary>Literatura <span>{data.sources.length}</span></summary><ClinicalSources data={data} highlightedSourceId={highlightedSourceId} /></details>
    <div className="copilot-mount"><CopilotPanel data={data} focus={selected} sectionContext={section ? formatSectionContext(section) : undefined} onLocate={onLocate} onViewSource={viewSource} enabled={capabilities.chat} /></div>
  </section>
}
