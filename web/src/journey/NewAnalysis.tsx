import { useState, type ChangeEvent, type DragEvent } from 'react'
import { ALLOWED_CASE_IDS, ALLOWED_CASE_LABELS, type HealthCapabilities } from '../api/client'
import { inspectUploadPair, type UploadSummary } from '../api/upload'
import type { CaseFixture } from '../types'

const modalities = [
  { name: 'ECG', description: 'Registro de una derivación', available: true },
  { name: 'Laboratorio', description: 'Expansión prevista', available: false },
  { name: 'Radiología', description: 'Expansión prevista', available: false },
  { name: 'Documentos', description: 'Expansión prevista', available: false },
]

function bytesLabel(bytes: number) {
  if (bytes < 1024) return `${bytes} B`
  return `${(bytes / 1024).toFixed(1)} KB`
}

function UploadSummaryView({ summary }: { summary: UploadSummary }) {
  return <div className="upload-summary" aria-live="polite">
    <h3>Resumen verificable</h3>
    {[summary.hea, summary.mat].filter((file): file is File => Boolean(file)).map(file => <p key={file.name}>
      <strong>{file.name}</strong> · {bytesLabel(file.size)} · .{file.name.toLowerCase().split('.').pop()}
    </p>)}
    <p>Cuerpo estimado tras base64: <strong>{bytesLabel(summary.bodyBytes)}</strong> · máximo 96 KB</p>
    {summary.header.samplingHz !== undefined && <p>Frecuencia declarada: <strong>{summary.header.samplingHz} Hz</strong></p>}
    {summary.header.durationSeconds !== undefined && <p>Duración declarada: <strong>{summary.header.durationSeconds.toFixed(2)} s</strong></p>}
    {summary.errors.length > 0 && <ul className="upload-errors" role="alert">{summary.errors.map(error => <li key={error}>{error}</li>)}</ul>}
    {summary.errors.length === 0 && <p className="upload-valid">Par listo: hay exactamente un .hea y un .mat.</p>}
  </div>
}

export function NewAnalysis({
  cases, selectedCaseId, invalidMessage, capabilities, onSelectCase, onAnalyzeUpload,
}: {
  cases: CaseFixture[]
  selectedCaseId?: string
  invalidMessage?: string
  capabilities: HealthCapabilities
  onSelectCase: (caseId: string) => void
  onAnalyzeUpload: (files: File[]) => void
}) {
  const [summary, setSummary] = useState<UploadSummary>()
  const [dragging, setDragging] = useState(false)
  const uploadEnabled = capabilities.upload !== 'off'

  const inspectFiles = async (files: File[]) => {
    if (!uploadEnabled) return
    setSummary(await inspectUploadPair(files))
  }
  const onInput = (event: ChangeEvent<HTMLInputElement>) => { void inspectFiles(Array.from(event.target.files ?? [])) }
  const onDrop = (event: DragEvent<HTMLDivElement>) => {
    event.preventDefault(); setDragging(false)
    void inspectFiles(Array.from(event.dataTransfer.files))
  }

  return <section className="journey-page" aria-labelledby="new-analysis-title">
    <div className="journey-content">
      <p className="journey-kicker">Recorrido · 01</p>
      <h1 id="new-analysis-title">Nuevo análisis</h1>
      <p className="journey-lead">Elegí un caso público o cargá un par permitido para revisar datos ECG trazables.</p>
      {invalidMessage && <p className="journey-message error" role="alert">{invalidMessage}</p>}

      <div className="journey-section">
        <h2>Modalidad</h2>
        <div className="modality-grid">
          {modalities.map(modality => <button className={`modality-option${modality.available ? ' modality-available' : ' modality-unavailable'}`} type="button" key={modality.name} disabled={!modality.available} aria-disabled={!modality.available}>
            <span className="modality-name">{modality.name}</span>
            <small>{modality.available ? 'Disponible para revisión' : 'No disponible'}</small>
            {!modality.available && <span className="availability-badge">No disponible</span>}
          </button>)}
        </div>
      </div>

      <div className="journey-section">
        <div className="section-heading-inline"><div><h2>Biblioteca de casos</h2><p>Casos públicos autorizados para esta demo.</p></div><span className="attribution-badge">ODC-By</span></div>
        <div className="case-grid">
          {ALLOWED_CASE_IDS.map(id => {
            const item = cases.find(candidate => candidate.id === id)
            if (!item) return null
            return <button className={`case-option${id === selectedCaseId ? ' selected' : ''}`} type="button" key={id} onClick={() => onSelectCase(id)}>
              <span className="case-option-title">{ALLOWED_CASE_LABELS[id] ?? id}</span>
              <span>ECG · {item.exam.modality.leads.join(', ') || 'derivación no declarada'}</span>
              {item.reference_class && <span>Clase de referencia: {item.reference_class}</span>}
              {item.attribution && <span>Atribución: {item.attribution}</span>}
            </button>
          })}
        </div>
      </div>

      <div className={`journey-section upload-section${!uploadEnabled ? ' upload-disabled' : ''}`}>
        <h2>Cargar un par ECG</h2>
        {!uploadEnabled && <p className="upload-disabled-message">La carga de archivos no está habilitada en este despliegue</p>}
        {uploadEnabled && <>
          <div className={`upload-dropzone${dragging ? ' is-dragging' : ''}`} onDragOver={event => { event.preventDefault(); setDragging(true) }} onDragLeave={() => setDragging(false)} onDrop={onDrop}>
            <p><strong>Arrastrá el .hea y el .mat juntos</strong></p>
            <p>o elegí el par desde tu equipo.</p>
            <label className="journey-button secondary upload-picker">Elegir archivos<input type="file" accept=".hea,.mat" multiple onChange={onInput} /></label>
          </div>
          {summary && <UploadSummaryView summary={summary} />}
          <button className="journey-button primary" type="button" disabled={!summary || summary.errors.length > 0} onClick={() => summary && onAnalyzeUpload([summary.hea, summary.mat].filter((file): file is File => Boolean(file)))}>Analizar examen</button>
        </>}
      </div>
      <p className="journey-footnote">Solo datos públicos o sintéticos; sin datos personales. Los archivos no se persisten en la interfaz.</p>
    </div>
  </section>
}
