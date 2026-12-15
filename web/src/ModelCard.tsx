import { useState } from 'react'
import type { CaseData, ModelProvenance } from './types'

export function ModelCard({ data, source, healthProvenance }: { data: CaseData; source: 'api' | 'fixture'; healthProvenance?: ModelProvenance }) {
  const prediction = data.prediction
  const [expandedHash, setExpandedHash] = useState(false)
  const provenance = source === 'api' ? data.model_provenance ?? healthProvenance : undefined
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
      {provenance?.provider === 'amazon_sagemaker'
        ? <div className="model-provenance model-training">
          <strong>Entrenado en Amazon SageMaker</strong>
          {provenance.training_job_arn && <p>ARN del job <code>{provenance.training_job_arn}</code></p>}
          {hash && <p>SHA-256 <code>{shortHash}</code> <button type="button" onClick={() => setExpandedHash(value => !value)}>{expandedHash ? 'Contraer' : 'Expandir'}</button> <button type="button" onClick={() => void navigator.clipboard?.writeText(hash)}>Copiar</button></p>}
        </div>
        : <p className="model-provenance">La respuesta no declara el origen del entrenamiento.</p>}
      <div className="model-limits"><h3>Límites de interpretación</h3><ul><li>Una clasificación negativa no excluye patología.</li><li>La interfaz es de investigación y no emite diagnóstico ni tratamiento.</li></ul></div>
    </div>
  </details>
}
