import type { CaseData, Direction, EvidenceItem } from './types'

export const groupEvidence = (items: EvidenceItem[], direction: Direction) => items.filter(item => item.direction === direction)

const titles: Record<Direction, string> = { support: 'For the pattern', against: 'Against the pattern', uncertain: 'Uncertain / limits' }

export function EvidencePanel({ fixture, onLocate }: { fixture: CaseData; onLocate: (item: EvidenceItem) => void }) {
  return <section className="evidence-panel" aria-labelledby="evidence-title">
    <div className="section-heading"><div><p className="eyebrow">Traceable reasoning</p><h2 id="evidence-title">Evidence ledger</h2></div><span className="badge">{fixture.evidence.length} items</span></div>
    {(['support', 'against', 'uncertain'] as Direction[]).map(direction => <div className={`evidence-group ${direction}`} key={direction}>
      <h3><span className="direction-dot" />{titles[direction]} <small>{groupEvidence(fixture.evidence, direction).length}</small></h3>
      {groupEvidence(fixture.evidence, direction).map(item => <article className="evidence-card" key={item.id}>
        <button className="locator-link" aria-label={`Locate evidence ${item.id} on the signal`} onClick={() => onLocate(item)}>{item.locator?.kind === 'signal' ? `⌁ samples ${item.locator.start_sample}–${item.locator.end_sample}` : '⌁ linked observation'}</button>
        <p>{item.claim}</p>
        {item.contribution && <div className="math"><span>contribution</span><strong>{item.contribution.logit > 0 ? '+' : ''}{item.contribution.logit.toFixed(2)} logit</strong></div>}
        <div className="limitations">{item.limitations.join(' · ')}</div><footer><span>{item.method}</span><span>{item.source_ids.join(', ')}</span></footer>
      </article>)}
    </div>)}
  </section>
}
