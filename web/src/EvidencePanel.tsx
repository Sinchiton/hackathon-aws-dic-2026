import type { CaseData, Direction, EvidenceItem } from './types'

export const groupEvidence = (items: EvidenceItem[], direction: Direction) => items.filter(item => item.direction === direction)

const titles: Record<Direction, string> = { support: 'A favor', against: 'En contra', uncertain: 'Incierta' }

export function EvidencePanel({ fixture, onLocate }: { fixture: CaseData; onLocate: (item: EvidenceItem) => void }) {
  return <section className="evidence-panel" aria-labelledby="evidence-title">
    <div className="section-heading"><h2 id="evidence-title">Evidencia</h2><span className="badge">{fixture.evidence.length}</span></div>
    {(['support', 'against', 'uncertain'] as Direction[]).map(direction => <div className={`evidence-group ${direction}`} key={direction}>
      <h3><span className="direction-dot" />{titles[direction]} <small>{groupEvidence(fixture.evidence, direction).length}</small></h3>
      {groupEvidence(fixture.evidence, direction).map(item => <article className="evidence-card" key={item.id}>
        <p>{item.claim}</p>
        <button className="locator-link" aria-label={`Ubicar evidencia ${item.id} en la señal`} onClick={() => onLocate(item)}>Ubicar</button>
        <details><summary>Detalles</summary><div className="limitations">{item.limitations.join(' · ')}</div><footer><span>{item.method}</span><span>{item.source_ids.join(', ')}</span></footer></details>
      </article>)}
    </div>)}
  </section>
}
