import type { CaseData } from './types'
import { SourceAttribution } from './SourceAttribution'

const MODEL_METRICS = [
  ['AUC', '0,886'], ['Sensibilidad', '0,534'], ['Especificidad', '0,911'],
  ['Precisión', '0,383'], ['Cobertura', '82,1 %'],
] as const

export function ModelCard({ data }: { data: CaseData }) {
  return <details className="model-card">
    <summary>Acerca del modelo y la fuente</summary>
    <div className="model-content" aria-labelledby="model-title">
      <h2 id="model-title">Ficha del modelo</h2>
      <dl>{MODEL_METRICS.map(([label, value]) => <div key={label}>
        <dt>{label}</dt><dd>{value}</dd>
      </div>)}</dl>
      <p className="model-detail">Modelo baseline · split por registro sin ID de paciente.</p>
      <SourceAttribution data={data} />
    </div>
  </details>
}
