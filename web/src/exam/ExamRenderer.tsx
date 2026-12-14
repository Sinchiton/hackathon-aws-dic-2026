import type { CaseData, EvidenceItem, Exam } from '../types'
import { EcgViewer } from './EcgViewer'
import { rendererForModality } from './registry'

export function ExamRenderer({ exam, data, selected, onSelectEvidence }: { exam: Exam; data: CaseData; selected?: EvidenceItem; onSelectEvidence?: (item: EvidenceItem | undefined) => void }) {
  const renderer = rendererForModality(exam.modality.name)
  if (renderer === 'ecg') {
    return <EcgViewer signal={data.signal} samplingHz={exam.modality.sampling_hz} observations={data.observations} evidence={data.evidence} selected={selected} onSelectEvidence={onSelectEvidence} lead={exam.modality.leads[0] ?? 'sin derivación'} />
  }
  return <section className="section-panel analysis-summary" aria-live="polite">
    <p className="eyebrow">Examen</p>
    <h2>Modalidad futura</h2>
    <p>{exam.modality.name} todavía no tiene un renderer implementado.</p>
  </section>
}
