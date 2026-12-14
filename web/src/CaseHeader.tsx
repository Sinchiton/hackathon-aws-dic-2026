import { ALLOWED_CASE_IDS, ALLOWED_CASE_LABELS } from './api/client'
import type { CaseData } from './types'

interface CaseHeaderProps {
  caseId: string
  source: 'api' | 'fixture'
  data: CaseData
  onChange: (caseId: string) => void
}

export function CaseHeader({ caseId, source, data, onChange }: CaseHeaderProps) {
  return <div className="case-selector">
    <label htmlFor="case-select">Caso</label>
    <select id="case-select" aria-label="Seleccionar caso" value={caseId} onChange={event => onChange(event.target.value)}>
      {!(ALLOWED_CASE_IDS as readonly string[]).includes(caseId) && <option value={caseId}>Par cargado · {caseId}</option>}
      {ALLOWED_CASE_IDS.map(id => <option key={id} value={id}>{ALLOWED_CASE_LABELS[id]}</option>)}
    </select>
    <span className="case-meta">{data.exam.modality.leads[0]} · {data.exam.modality.sampling_hz} Hz</span>
    <span className="api-status"><i className={`status-dot ${source === 'fixture' ? 'fixture' : ''}`} />{source === 'api' ? 'API' : 'Datos de ejemplo'}</span>
  </div>
}
