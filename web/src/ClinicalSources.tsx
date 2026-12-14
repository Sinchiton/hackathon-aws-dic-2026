import { useEffect, useRef } from 'react'
import type { CaseData, Source } from './types'
import { sourceCategory, sourceStatus } from './evidence'
import { SourceAttribution } from './SourceAttribution'

function SourceEntry({ source, highlighted, sourceRef }: { source: Source; highlighted: boolean; sourceRef: (node: HTMLElement | null) => void }) {
  const status = sourceStatus(source)
  const statusText = status.label === 'DOI verificado' ? 'DOI verificado · contenido y sección no revisados' : status.label
  return <article className={`source-entry${highlighted ? ' highlighted' : ''}`} data-source-id={source.id} ref={sourceRef}>
    <div className="source-title-row">
      <h3>{source.title}</h3>
      <div className="source-badges"><span className="source-category">{sourceCategory(source)}</span><span className={`source-status ${source.review_status === 'DOI_VERIFICADO' ? 'verified' : 'pending'}`}>{statusText}</span></div>
    </div>
    <p className="source-meta"><span>{source.year}</span><span>{source.section}</span></p>
    <p className="source-link"><a href={source.url} target="_blank" rel="noopener noreferrer">{source.url}</a></p>
    <p className="source-reuse"><strong>Reutilización:</strong> {source.license_reuse_status}</p>
  </article>
}

export function ClinicalSources({ data, highlightedSourceId }: { data: CaseData; highlightedSourceId?: string }) {
  const sourceRefs = useRef<Record<string, HTMLElement | null>>({})
  useEffect(() => {
    if (!highlightedSourceId) return
    const element = sourceRefs.current[highlightedSourceId]
    if (!element) return
    const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)').matches
    element.scrollIntoView({ behavior: reducedMotion ? 'auto' : 'smooth', block: 'nearest' })
  }, [highlightedSourceId])
  return <section className="sources-panel" aria-labelledby="sources-title">
    <div className="section-heading"><div><h2 id="sources-title">Literatura y fuentes</h2><p>Referencias enlazadas al catálogo permitido.</p></div><span className="badge">{data.sources.length}</span></div>
    <div className="sources-content">
      <p className="sources-context">Contexto del hallazgo; no valida este modelo.</p>
      {data.sources.map(source => <SourceEntry key={source.id} source={source} highlighted={source.id === highlightedSourceId} sourceRef={node => { sourceRefs.current[source.id] = node }} />)}
      <SourceAttribution data={data} />
    </div>
  </section>
}
