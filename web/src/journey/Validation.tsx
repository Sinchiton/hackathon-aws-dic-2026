import type { CaseData } from '../types'

export function Validation({ data, onAnalyze, onBack }: { data: CaseData; onAnalyze: () => void; onBack?: () => void }) {
  return <section className="journey-page narrow-page" aria-labelledby="validation-title">
    <header className="page-head">
      <h1 id="validation-title">Validar examen</h1>
      <p className="page-lead">Confirmá el caso elegido antes de solicitar el análisis.</p>
    </header>
    <div className="panel">
      <dl className="validation-list">
        <div><dt>Caso</dt><dd className="mono">{data.id}</dd></div>
        <div><dt>Modalidad</dt><dd>{data.exam.modality.name}</dd></div>
        <div><dt>Formato</dt><dd>Señal de una derivación en mV</dd></div>
        <div><dt>Origen</dt><dd>Registro público PhysioNet/CinC 2017</dd></div>
        <div><dt>Licencia</dt><dd>ODC-By 1.0 (atribución obligatoria)</dd></div>
        <div><dt>Frecuencia y duración</dt><dd>Se informan al recibir el análisis</dd></div>
        <div><dt>Estado</dt><dd>Listo para analizar</dd></div>
      </dl>
      <div className="journey-actions">
        <button className="journey-button primary" type="button" onClick={onAnalyze}>Analizar examen</button>
        {onBack && <button className="journey-button secondary" type="button" onClick={onBack}>Volver</button>}
      </div>
    </div>
    <p className="journey-message info">Solo datos públicos o sintéticos; sin datos personales.</p>
  </section>
}
