import type { HealthCapabilities } from '../api/client'
import type { CaseFixture } from '../types'
import { CaseTable } from './CaseTable'
import { ModalitySelector } from './ModalitySelector'
import { UploadPanel } from './UploadPanel'

// `cases` se conserva en la firma pública; la tabla usa el catálogo permitido (ALLOWED_CASE_IDS).
export function NewAnalysis({
  selectedCaseId, invalidMessage, capabilities, onSelectCase, onAnalyzeUpload,
}: {
  cases?: CaseFixture[]
  selectedCaseId?: string
  invalidMessage?: string
  capabilities: HealthCapabilities
  onSelectCase: (caseId: string) => void
  onAnalyzeUpload: (files: File[]) => void
}) {
  return <section className="journey-page intake-page" aria-labelledby="new-analysis-title">
    <header className="page-head">
      <h1 id="new-analysis-title">Nuevo análisis</h1>
      <p className="page-lead">Elige la modalidad y carga un examen permitido, o abre un caso de demostración.</p>
    </header>
    {invalidMessage && <p className="journey-message error" role="alert">{invalidMessage}</p>}
    <ModalitySelector />
    <div className="intake-grid">
      <UploadPanel uploadEnabled={capabilities.upload !== 'off'} onAnalyzeUpload={onAnalyzeUpload} />
      <CaseTable selectedCaseId={selectedCaseId} onSelectCase={onSelectCase} />
    </div>
    <p className="journey-footnote">Solo datos públicos o sintéticos; sin datos personales. Los archivos no se persisten en la interfaz.</p>
  </section>
}
