import type { CaseData, EvidenceItem, Exam } from '../types'
import { EcgViewer } from './EcgViewer'
import { rendererForModality } from './registry'
import type { SectionFocus } from './sections'

export function ExamRenderer({ exam, data, selected, selectedSection, onSelectSection }: { exam: Exam; data: CaseData; selected?: EvidenceItem; selectedSection?: SectionFocus; onSelectSection?: (section: SectionFocus | undefined) => void }) {
  const renderer = rendererForModality(exam.modality.name)
  if (renderer === 'ecg') {
    return <EcgViewer signal={data.signal} samplingHz={exam.modality.sampling_hz} observations={data.observations} evidence={data.evidence} selected={selected} selectedSection={selectedSection} onSelectSection={onSelectSection} lead={exam.modality.leads[0] ?? 'sin derivación'} />
  }
  return <section className="section-panel analysis-summary" aria-live="polite">
    <p className="eyebrow">Examen</p>
    <h2>Modalidad futura</h2>
    <p>{exam.modality.name} todavía no tiene un renderer implementado.</p>
  </section>
}
