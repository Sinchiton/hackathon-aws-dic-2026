import { useEffect, useRef, useState } from 'react'
import { ClinicalSources } from './ClinicalSources'
import { EvidenceInspector } from './EvidenceInspector'
import { CopilotPanel } from './copilot/CopilotPanel'
import type { HealthCapabilities } from './api/client'
import type { CaseData, EvidenceItem } from './types'

export type InspectorTab = 'findings' | 'literature' | 'copilot'
export const INSPECTOR_TABS: InspectorTab[] = ['findings', 'literature']

export function inspectorTabFromKey(current: InspectorTab, key: string, tabs = INSPECTOR_TABS): InspectorTab | undefined {
  const index = tabs.indexOf(current)
  if (index < 0) return tabs[0]
  if (key === 'ArrowRight') return tabs[(index + 1) % tabs.length]
  if (key === 'ArrowLeft') return tabs[(index - 1 + tabs.length) % tabs.length]
  if (key === 'Home') return tabs[0]
  if (key === 'End') return tabs[tabs.length - 1]
  return undefined
}

const tabLabel: Record<InspectorTab, string> = { findings: 'Hallazgos', literature: 'Literatura', copilot: 'Copiloto' }

export function InspectorTabs({ data, onLocate, capabilities }: { data: CaseData; onLocate: (item: EvidenceItem) => void; capabilities: HealthCapabilities }) {
  const tabs = capabilities.chat ? [...INSPECTOR_TABS, 'copilot' as const] : INSPECTOR_TABS
  const [activeTab, setActiveTab] = useState<InspectorTab>('findings')
  const [highlightedSourceId, setHighlightedSourceId] = useState<string>()
  const tabRefs = useRef<Partial<Record<InspectorTab, HTMLButtonElement | null>>>({})

  useEffect(() => {
    setActiveTab('findings')
    setHighlightedSourceId(undefined)
  }, [data.id, capabilities.chat])

  const activate = (tab: InspectorTab, focus = false) => {
    setActiveTab(tab)
    if (focus) tabRefs.current[tab]?.focus()
  }

  const viewSource = (sourceId: string) => {
    setHighlightedSourceId(sourceId)
    activate('literature')
  }

  return <section className="inspector-tabs" aria-label="Secciones del inspector">
    <div className="inspector-tablist" role="tablist" aria-label="Inspector">
      {tabs.map(tab => <button
        key={tab}
        ref={element => { tabRefs.current[tab] = element }}
        className="inspector-tab"
        id={`inspector-tab-${tab}`}
        type="button"
        role="tab"
        aria-selected={activeTab === tab}
        aria-controls={`inspector-panel-${tab}`}
        tabIndex={activeTab === tab ? 0 : -1}
        onClick={() => activate(tab)}
          onKeyDown={event => {
          const next = inspectorTabFromKey(activeTab, event.key, tabs)
          if (!next) return
          event.preventDefault()
          activate(next, true)
        }}
      >{tabLabel[tab]}</button>)}
    </div>
    <div className="inspector-panel" id="inspector-panel-findings" role="tabpanel" aria-labelledby="inspector-tab-findings" hidden={activeTab !== 'findings'}>
      {activeTab === 'findings' && <EvidenceInspector fixture={data} onLocate={onLocate} onViewSource={viewSource} />}
    </div>
    <div className="inspector-panel" id="inspector-panel-literature" role="tabpanel" aria-labelledby="inspector-tab-literature" hidden={activeTab !== 'literature'}>
      {activeTab === 'literature' && <ClinicalSources data={data} highlightedSourceId={highlightedSourceId} />}
    </div>
    {capabilities.chat && <div className="inspector-panel" id="inspector-panel-copilot" role="tabpanel" aria-labelledby="inspector-tab-copilot" hidden={activeTab !== 'copilot'}>
      {activeTab === 'copilot' && <CopilotPanel data={data} onLocate={onLocate} onViewSource={viewSource} />}
    </div>}
  </section>
}
