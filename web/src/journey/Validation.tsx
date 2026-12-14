import type { CaseData } from '../types'

export function Validation({ data, onAnalyze }: { data: CaseData; onAnalyze: () => void }) {
  return <section className="journey-page" aria-labelledby="validation-title">
    <div className="journey-content narrow-content">
      <p className="journey-kicker">Recorrido · 02</p>
      <h1 id="validation-title">Validar examen</h1>
      <p className="journey-lead">Confirmá el caso público elegido antes de solicitar el análisis. Los metadatos de la señal se informan en la respuesta.</p>
      <dl className="validation-list">
        <div><dt>ID del caso</dt><dd>{data.id}</dd></div>
        <div><dt>Modalidad</dt><dd>{data.exam.modality.name}</dd></div>
        <div><dt>Origen</dt><dd>Registro público PhysioNet/CinC 2017 (ODC-By 1.0)</dd></div>
        <div><dt>Unidad de la señal</dt><dd>mV</dd></div>
        <div><dt>Frecuencia y duración</dt><dd>Se informan al recibir el análisis</dd></div>
      </dl>
      <p className="journey-message info">Solo datos públicos o sintéticos; sin datos personales.</p>
      <button className="journey-button primary" type="button" onClick={onAnalyze}>Analizar examen</button>
    </div>
  </section>
}
