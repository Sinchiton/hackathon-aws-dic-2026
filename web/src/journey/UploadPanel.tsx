import { useState, type ChangeEvent, type DragEvent } from 'react'
import { inspectUploadPair, type UploadSummary } from '../api/upload'

const publicSamples = [
  { id: 'A02231', label: 'Ritmo normal', reference: 'N · normal' },
  { id: 'A02446', label: 'Otro ritmo', reference: 'O · otro ritmo' },
  { id: 'A03081', label: 'Ritmo irregular', reference: 'A · irregular; abstención' },
  { id: 'A07028', label: 'FA limpia · ejemplo 1', reference: 'A · FA' },
  { id: 'A07042', label: 'FA limpia · ejemplo 2', reference: 'A · FA' },
] as const

function bytesLabel(bytes: number) {
  return bytes < 1024 ? `${bytes} B` : `${(bytes / 1024).toFixed(1)} KB`
}

function UploadSummaryView({ summary }: { summary: UploadSummary }) {
  const files = [summary.hea, summary.mat].filter((file): file is File => Boolean(file))
  return <div className="upload-summary" aria-live="polite">
    <h3>Resumen verificable</h3>
    {files.map(file => <p key={file.name}><strong>{file.name}</strong> · {bytesLabel(file.size)}</p>)}
    <p>Cuerpo estimado tras base64: <strong>{bytesLabel(summary.bodyBytes)}</strong> · máximo 96 KB</p>
    {summary.header.samplingHz !== undefined && <p>Frecuencia declarada: <strong>{summary.header.samplingHz} Hz</strong></p>}
    {summary.header.durationSeconds !== undefined && <p>Duración declarada: <strong>{summary.header.durationSeconds.toFixed(2)} s</strong></p>}
    {summary.errors.length > 0 && <ul className="upload-errors" role="alert">{summary.errors.map(error => <li key={error}>{error}</li>)}</ul>}
    {summary.errors.length === 0 && <p className="upload-valid">Par listo: hay exactamente un .hea y un .mat.</p>}
  </div>
}

export function UploadPanel({ uploadEnabled, onAnalyzeUpload }: { uploadEnabled: boolean; onAnalyzeUpload: (files: File[]) => void }) {
  const [summary, setSummary] = useState<UploadSummary>()
  const [dragging, setDragging] = useState(false)
  const [loadingSample, setLoadingSample] = useState<string>()
  const [sampleError, setSampleError] = useState<string>()

  const inspectFiles = async (files: File[]) => { if (uploadEnabled) setSummary(await inspectUploadPair(files)) }
  const onInput = (event: ChangeEvent<HTMLInputElement>) => { void inspectFiles(Array.from(event.target.files ?? [])) }
  const onDrop = (event: DragEvent<HTMLDivElement>) => { event.preventDefault(); setDragging(false); void inspectFiles(Array.from(event.dataTransfer.files)) }
  const loadSample = async (id: string) => {
    if (!uploadEnabled) return
    setLoadingSample(id)
    setSampleError(undefined)
    try {
      const responses = await Promise.all(['hea', 'mat'].map(extension => fetch(`/samples/${id}.${extension}`)))
      const failed = responses.find(response => !response.ok)
      if (failed) throw new Error(`No se pudo descargar ${id} (${failed.status}).`)
      const files = await Promise.all(responses.map(async (response, index) => new File([await response.blob()], `${id}.${index === 0 ? 'hea' : 'mat'}`)))
      setSummary(await inspectUploadPair(files))
    } catch (error) {
      setSampleError(error instanceof Error ? error.message : `No se pudo cargar el ejemplo ${id}.`)
    } finally { setLoadingSample(undefined) }
  }

  return <section className="panel" aria-labelledby="upload-title">
    <h2 id="upload-title" className="section-label">A · Cargar un examen permitido</h2>
    {uploadEnabled
      ? <div className={`upload-dropzone${dragging ? ' is-dragging' : ''}`} onDragOver={event => { event.preventDefault(); setDragging(true) }} onDragLeave={() => setDragging(false)} onDrop={onDrop}>
        <p><strong>Arrastrá el .hea y el .mat juntos</strong> o</p>
        <label className="journey-button secondary compact upload-picker">Elegir archivos<input type="file" accept=".hea,.mat" multiple onChange={onInput} /></label>
      </div>
      : <p className="upload-disabled-message">La carga no está habilitada en este despliegue. Los ejemplos siguen disponibles para descarga.</p>}
    {summary && <UploadSummaryView summary={summary} />}
    {uploadEnabled && <button className="journey-button primary" type="button" disabled={!summary || summary.errors.length > 0} onClick={() => summary && onAnalyzeUpload([summary.hea, summary.mat].filter((file): file is File => Boolean(file)))}>Analizar examen</button>}
    <h3 className="subsection">Ejemplos públicos (par .hea + .mat)</h3>
    <ul className="sample-list">
      {publicSamples.map(sample => <li className="sample-row" key={sample.id}>
        <div className="sample-meta"><strong>{sample.label}</strong> <span className="mono">{sample.id}</span><small>Etiqueta del dataset (solo referencia): {sample.reference}</small></div>
        <div className="sample-actions">
          {uploadEnabled && <button className="journey-button secondary compact" type="button" onClick={() => void loadSample(sample.id)} disabled={Boolean(loadingSample)}>{loadingSample === sample.id ? 'Cargando…' : 'Cargar'}</button>}
          <a href={`/samples/${sample.id}.hea`} download>.hea</a><a href={`/samples/${sample.id}.mat`} download>.mat</a>
        </div>
      </li>)}
    </ul>
    {sampleError && <p className="journey-message error" role="alert">{sampleError}</p>}
  </section>
}
