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

const publicSamples = [
  { id: 'A02231', label: 'Ritmo normal', reference: 'N · normal' },
  { id: 'A02446', label: 'Otro ritmo', reference: 'O · otro ritmo' },
  { id: 'A03081', label: 'Ritmo irregular', reference: 'A · irregular; abstención' },
  { id: 'A07028', label: 'FA limpia · ejemplo 1', reference: 'A · FA' },
  { id: 'A07042', label: 'FA limpia · ejemplo 2', reference: 'A · FA' },
] as const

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
  const [loadingSample, setLoadingSample] = useState<string>()
  const [sampleError, setSampleError] = useState<string>()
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
  const loadSample = async (id: string) => {
    if (!uploadEnabled) return
    setLoadingSample(id)
    setSampleError(undefined)
    try {
      const responses = await Promise.all(['hea', 'mat'].map(extension => fetch(`/samples/${id}.${extension}`)))
      const failed = responses.find(response => !response.ok)
      if (failed) throw new Error(`No se pudo descargar ${id} (${failed.status}).`)
      const files = await Promise.all(responses.map(async (response, index) => {
        const extension = index === 0 ? 'hea' : 'mat'
        return new File([await response.blob()], `${id}.${extension}`)
      }))
      setSummary(await inspectUploadPair(files))
    } catch (error) {
      setSampleError(error instanceof Error ? error.message : `No se pudo cargar el ejemplo ${id}.`)
    } finally { setLoadingSample(undefined) }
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

      <div className="journey-section sample-section">
        <div className="section-heading-inline"><div><h2>Ejemplos para probar la carga</h2><p>Pares públicos servidos por esta aplicación; solo investigación.</p></div><span className="attribution-badge">5 pares</span></div>
        <div className="sample-grid">
          {publicSamples.map(sample => <article className="sample-card" key={sample.id}>
            <div><h3>{sample.label}</h3><p className="sample-id">{sample.id}</p><p>Clase de referencia: <strong>{sample.reference}</strong></p></div>
            <div className="sample-actions">
              {uploadEnabled && <button className="journey-button secondary" type="button" onClick={() => void loadSample(sample.id)} disabled={Boolean(loadingSample)}>{loadingSample === sample.id ? 'Cargando…' : 'Cargar ejemplo'}</button>}
              <a href={`/samples/${sample.id}.hea`} download>Descargar .hea</a><a href={`/samples/${sample.id}.mat`} download>Descargar .mat</a>
            </div>
          </article>)}
        </div>
        {!uploadEnabled && <p className="upload-disabled-message">La carga está deshabilitada; los archivos siguen disponibles para descarga.</p>}
        {sampleError && <p className="journey-message error" role="alert">{sampleError}</p>}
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
