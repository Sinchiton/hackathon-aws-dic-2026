import { useEffect, useRef, useState } from 'react'
import { ClinicalSources } from './ClinicalSources'
import { EvidenceInspector } from './EvidenceInspector'
import type { CaseData, EvidenceItem } from './types'

export type InspectorTab = 'findings' | 'literature'
export const INSPECTOR_TABS: InspectorTab[] = ['findings', 'literature']

export function inspectorTabFromKey(current: InspectorTab, key: string): InspectorTab | undefined {
  const index = INSPECTOR_TABS.indexOf(current)
  if (key === 'ArrowRight') return INSPECTOR_TABS[(index + 1) % INSPECTOR_TABS.length]
  if (key === 'ArrowLeft') return INSPECTOR_TABS[(index - 1 + INSPECTOR_TABS.length) % INSPECTOR_TABS.length]
  if (key === 'Home') return INSPECTOR_TABS[0]
  if (key === 'End') return INSPECTOR_TABS[INSPECTOR_TABS.length - 1]
  return undefined
}

const tabLabel: Record<InspectorTab, string> = { findings: 'Hallazgos', literature: 'Literatura' }

export function InspectorTabs({ data, onLocate }: { data: CaseData; onLocate: (item: EvidenceItem) => void }) {
  const [activeTab, setActiveTab] = useState<InspectorTab>('findings')
  const [highlightedSourceId, setHighlightedSourceId] = useState<string>()
  const tabRefs = useRef<Record<InspectorTab, HTMLButtonElement | null>>({ findings: null, literature: null })

  useEffect(() => {
    setActiveTab('findings')
    setHighlightedSourceId(undefined)
  }, [data.id])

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
      {INSPECTOR_TABS.map(tab => <button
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
          const next = inspectorTabFromKey(activeTab, event.key)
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
  </section>
}
