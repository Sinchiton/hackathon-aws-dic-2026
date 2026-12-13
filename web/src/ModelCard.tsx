const MODEL_METRICS = [
  ['AUC test', '0,886'], ['Sensibilidad', '0,534'], ['Especificidad', '0,911'],
  ['Precisión', '0,383'], ['Cobertura', '82,1 %'],
] as const

export function ModelCard() {
  return <section className="model-card" aria-labelledby="model-title">
    <div className="section-heading"><div><p className="eyebrow">Modelo</p><h2 id="model-title">Ficha del modelo</h2></div>
      <span className="badge">baseline</span></div>
    <dl>{MODEL_METRICS.map(([label, value]) => <div key={label}><dt>{label}</dt><dd>{value}</dd></div>)}</dl>
    <p className="model-detail">Split por registro sin ID de paciente · test oficial privado.</p>
    <p className="model-warning">Solo investigación; no es diagnóstico.</p>
  </section>
}
