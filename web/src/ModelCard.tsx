import { useEffect, useState } from 'react'
import { fetchHealth, type ModelProvenance } from './api/client'
import type { CaseData } from './types'

export function ModelCard({ data }: { data: CaseData }) {
  const prediction = data.prediction
  const [provenance, setProvenance] = useState<ModelProvenance>()
  const [expandedHash, setExpandedHash] = useState(false)
  useEffect(() => {
    const controller = new AbortController()
    void fetchHealth(controller.signal).then(health => setProvenance(health.model_provenance)).catch(() => undefined)
    return () => controller.abort()
  }, [])
  const hash = provenance?.artifact_sha256
  const shortHash = hash && !expandedHash ? `${hash.slice(0, 12)}…` : hash
  return <details className="model-card">
    <summary>Ficha del modelo</summary>
    <div className="model-content" aria-labelledby="model-title">
      <h2 id="model-title">Ficha del modelo</h2>
      {prediction ? <dl className="model-metrics">
        <div><dt>Modelo declarado</dt><dd>{prediction.model_id}</dd></div>
        <div><dt>Versión</dt><dd>{prediction.model_version}</dd></div>
        <div><dt>Calidad declarada</dt><dd>{prediction.quality}</dd></div>
      </dl> : <p className="model-detail">La respuesta no declara un modelo con puntaje.</p>}
      {provenance && <div className="model-provenance model-training"><strong>Entrenado en Amazon SageMaker</strong>{provenance.training_job_arn && <p>ARN del job: <code>{provenance.training_job_arn}</code></p>}{hash && <p>SHA-256: <code>{shortHash}</code> <button type="button" onClick={() => setExpandedHash(value => !value)}>{expandedHash ? 'Contraer' : 'Expandir'}</button> <button type="button" onClick={() => void navigator.clipboard?.writeText(hash)}>Copiar</button></p>}</div>}
      <p className="model-provenance">Los identificadores y la calidad se muestran tal como los entregó la API. No se agregan métricas ni procedencia no declaradas.</p>
      <div className="model-limits"><h3>Límites de interpretación</h3><ul><li>Una clasificación negativa no excluye patología.</li><li>La interfaz es de investigación y no emite diagnóstico ni tratamiento.</li></ul></div>
    </div>
  </details>
}
