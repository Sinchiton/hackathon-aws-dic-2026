import type { CaseData, CaseFixture } from './types'

interface CaseHeaderProps {
  caseId: string
  source: 'api' | 'fixture'
  data: CaseData
  cases: CaseFixture[]
  onChange: (caseId: string) => void
}

export function CaseHeader({ caseId, source, data, cases, onChange }: CaseHeaderProps) {
  return <div className="case-selector">
    <label htmlFor="case-select">Caso</label>
    <select id="case-select" aria-label="Seleccionar caso" value={caseId} onChange={event => onChange(event.target.value)}>
      {!cases.some(item => item.id === caseId) && <option value={caseId}>Par cargado · {caseId}</option>}
      {cases.map(item => <option key={item.id} value={item.id}>{item.id === 'case-irregular' ? 'Ritmo irregular' : item.id === 'case-regular' ? 'Ritmo regular' : 'Señal ruidosa'}</option>)}
    </select>
    <span className="case-meta">{data.exam.modality.leads[0]} · {data.exam.modality.sampling_hz} Hz</span>
    <span className="api-status"><i className={`status-dot ${source === 'fixture' ? 'fixture' : ''}`} />{source === 'api' ? 'API' : 'Datos de ejemplo'}</span>
  </div>
}
