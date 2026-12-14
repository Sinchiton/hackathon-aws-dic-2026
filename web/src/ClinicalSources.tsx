import { useEffect, useState } from 'react'
import type { CaseData, Source } from './types'
import { sourceStatus } from './evidence'
import { SourceAttribution } from './SourceAttribution'

function defaultOpen() {
  return typeof window !== 'undefined' && window.innerWidth >= 1280 && window.innerHeight >= 700
}

function SourceEntry({ source }: { source: Source }) {
  const status = sourceStatus(source)
  return <article className="source-entry">
    <div className="source-title-row">
      <h3>{source.title}</h3>
      <span className={`source-status ${source.review_status === 'DOI_VERIFICADO' ? 'verified' : 'pending'}`}>{status.label}</span>
    </div>
    <p className="source-meta"><span>{source.year}</span><span>{source.section}</span></p>
    <p className="source-link"><a href={source.url} target="_blank" rel="noopener noreferrer">{source.url}</a></p>
    {status.note && <p className="source-note">{status.note}</p>}
    <p className="source-reuse"><strong>Reutilización:</strong> {source.license_reuse_status}</p>
  </article>
}

export function ClinicalSources({ data }: { data: CaseData }) {
  const [open, setOpen] = useState(defaultOpen)
  useEffect(() => { setOpen(defaultOpen()) }, [])
  return <details className="sources-panel" open={open} onToggle={event => setOpen(event.currentTarget.open)}>
    <summary>Literatura y fuentes <span className="badge">{data.sources.length}</span></summary>
    <div className="sources-content">
      <p className="sources-context">Contexto del hallazgo; no valida este modelo.</p>
      {data.sources.map(source => <SourceEntry key={source.id} source={source} />)}
      <SourceAttribution data={data} />
    </div>
  </details>
}
