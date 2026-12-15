import { useEffect, useId, useRef, useState, type KeyboardEvent } from 'react'
import { ClinicalSources } from './ClinicalSources'
import { EvidenceDetail, EvidenceInspector } from './EvidenceInspector'
import { CopilotPanel } from './copilot/CopilotPanel'
import { formatSectionContext, SectionDetail } from './SectionDetail'
import type { HealthCapabilities } from './api/client'
import type { SectionFocus } from './exam/sections'
import type { CaseData, EvidenceItem } from './types'

export type InspectorTab = 'findings' | 'literature' | 'copilot'
export const INSPECTOR_TABS: InspectorTab[] = ['findings', 'literature', 'copilot']
export const INSPECTOR_TAB_LABELS: Record<InspectorTab, string> = {
  findings: 'Hallazgos', literature: 'Literatura', copilot: 'Copiloto',
}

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
  const [activeTab, setActiveTab] = useState<InspectorTab>('findings')
  const tabRefs = useRef<Array<HTMLButtonElement | null>>([])
  const tabBaseId = useId()
  const maximum = Math.max(0, ...data.evidence.map(item => Math.abs(item.contribution?.logit ?? 0)))

  useEffect(() => { setHighlightedSourceId(undefined); setActiveTab('findings') }, [data.id])

  const viewSource = (sourceId: string) => { setHighlightedSourceId(sourceId); setActiveTab('literature') }
  const handleTabKeyDown = (event: KeyboardEvent<HTMLButtonElement>) => {
    const next = inspectorTabFromKey(activeTab, event.key)
    if (!next) return
    event.preventDefault()
    setActiveTab(next)
    tabRefs.current[INSPECTOR_TABS.indexOf(next)]?.focus()
  }
  const panelId = `${tabBaseId}-panel`

  return <section className="inspector-tabs" aria-label="Secciones del inspector">
    <div className="inspector-tablist" role="tablist" aria-label="Contenido del inspector">
      {INSPECTOR_TABS.map((tab, index) => <button
        className="inspector-tab" key={tab} ref={node => { tabRefs.current[index] = node }}
        id={`${tabBaseId}-tab-${tab}`} role="tab" type="button" aria-selected={activeTab === tab}
        aria-controls={panelId} tabIndex={activeTab === tab ? 0 : -1}
        onClick={() => setActiveTab(tab)} onKeyDown={handleTabKeyDown}
      >{INSPECTOR_TAB_LABELS[tab]}{tab === 'findings' && <span className="tab-count">{data.evidence.length}</span>}{tab === 'literature' && <span className="tab-count">{data.sources.length}</span>}</button>)}
    </div>
    <div className="inspector-panel panel-swap" key={activeTab === 'copilot' ? 'copilot' : `${activeTab}-${inspectorPanelKey(section, selected)}`} id={panelId} role="tabpanel" aria-labelledby={`${tabBaseId}-tab-${activeTab}`} tabIndex={0}>
      {activeTab === 'findings' && <>
        <section className="selected-evidence-panel" aria-live="polite">
          {selected
            ? <EvidenceDetail item={selected} data={data} maximum={maximum} onLocate={onLocate} onViewSource={viewSource} />
            : section
              ? <SectionDetail section={section} evidence={data.evidence} samplingHz={data.exam.modality.sampling_hz} onLocate={onLocate} />
              : <><p className="eyebrow">Tramo seleccionado</p><h2>Elegí un tramo en la barra del ECG</h2><p className="inspector-empty">Las mediciones vinculadas aparecerán aquí con su contribución y limitaciones.</p></>}
        </section>
        <EvidenceInspector fixture={data} onLocate={onLocate} onViewSource={viewSource} />
      </>}
      {activeTab === 'literature' && <ClinicalSources data={data} highlightedSourceId={highlightedSourceId} />}
      {activeTab === 'copilot' && <CopilotPanel key={data.id} data={data} focus={selected} sectionContext={section ? formatSectionContext(section) : undefined} onLocate={onLocate} onViewSource={viewSource} enabled={capabilities.chat} />}
    </div>
  </section>
}
