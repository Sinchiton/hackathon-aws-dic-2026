import type { CaseData, CaseFixture } from './types'

interface CaseHeaderProps {
  caseId: string
  source: 'api' | 'fixture'
  data: CaseData
  cases: CaseFixture[]
  onChange: (caseId: string) => void
}

export function CaseHeader({ caseId, source, data, cases, onChange }: CaseHeaderProps) {
  return <section className="case-bar">
    <div><label htmlFor="case-select">CASE SELECTOR</label>
      <select id="case-select" value={caseId} onChange={event => onChange(event.target.value)}>
        {cases.map(item => <option key={item.id} value={item.id}>{item.label} · {item.id.replace('case-', '')}</option>)}
      </select>
    </div>
    <div className="case-meta"><span className="synthetic-pill">{source === 'api' ? 'API' : 'EXAMPLE DATA'}</span>
      <span>{data.exam.id}</span><span>•</span>
      <span>{data.exam.modality.leads[0]} / {data.exam.modality.sampling_hz} Hz</span>
    </div>
  </section>
}
