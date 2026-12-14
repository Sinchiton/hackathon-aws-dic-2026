import type { CaseData } from './types'

export function ModelCard({ data }: { data: CaseData }) {
  const prediction = data.prediction
  return <details className="model-card">
    <summary>Ficha del modelo</summary>
    <div className="model-content" aria-labelledby="model-title">
      <h2 id="model-title">Ficha del modelo</h2>
      {prediction ? <dl className="model-metrics">
        <div><dt>Modelo declarado</dt><dd>{prediction.model_id}</dd></div>
        <div><dt>Versión</dt><dd>{prediction.model_version}</dd></div>
        <div><dt>Calidad declarada</dt><dd>{prediction.quality}</dd></div>
      </dl> : <p className="model-detail">La respuesta no declara un modelo con puntaje.</p>}
      <p className="model-provenance">Los identificadores y la calidad se muestran tal como los entregó la API. No se agregan métricas ni procedencia no declaradas.</p>
      <div className="model-limits"><h3>Límites de interpretación</h3><ul><li>Una clasificación negativa no excluye patología.</li><li>La interfaz es de investigación y no emite diagnóstico ni tratamiento.</li></ul></div>
    </div>
  </details>
}
