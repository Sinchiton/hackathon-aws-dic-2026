const MODEL_METRICS = [
  ['AUC', '0,886', 'Área bajo la curva ROC en los registros cubiertos.'],
  ['Sensibilidad', '0,534', 'FA es la clase positiva; 70 de 131 FA cubiertas.'],
  ['Especificidad', '0,911', 'Proporción de negativos cubiertos correctamente.'],
  ['Precisión', '0,383', '70 verdaderos positivos de 183 alertas.'],
  ['Cobertura', '82,1 %', '1.401 de 1.707 registros no abstendidos; los abstendidos quedan fuera de las otras métricas.'],
] as const

const LIMITS = [
  'Sin identificador de paciente: puede haber fuga entre entrenamiento y prueba.',
  'Las clases O (otros ritmos) y ~ (ruido) cuentan como negativas.',
  'No comparable con el ranking del Challenge (test privado).',
  'Investigación; no es un dispositivo médico validado.',
]

export const TRAINING_PROVENANCE = 'Entrenamiento local (CPU); sin job de SageMaker registrado'

export function ModelCard() {
  return <details className="model-card">
    <summary>Ficha del modelo</summary>
    <div className="model-content" aria-labelledby="model-title">
      <h2 id="model-title">Ficha del modelo</h2>
      <dl className="model-metrics">{MODEL_METRICS.map(([label, value, definition]) => <div key={label}>
        <dt>{label}</dt><dd>{value}</dd><p>{definition}</p>
      </div>)}</dl>
      <p className="threshold"><strong>Umbral de decisión:</strong> 0,753, elegido en validación, no en test.</p>
      <p className="model-provenance"><strong>Procedencia:</strong> {TRAINING_PROVENANCE}</p>
      <div className="model-limits"><h3>Límites de interpretación</h3><ul>{LIMITS.map(limit => <li key={limit}>{limit}</li>)}</ul></div>
      <p className="model-detail">Modelo baseline de regresión logística; split por registro sin ID de paciente.</p>
    </div>
  </details>
}
