export function Processing({ caseId, onCancel }: { caseId?: string; onCancel: () => void }) {
  return <section className="journey-page" aria-labelledby="processing-title">
    <div className="journey-content narrow-content">
      <p className="journey-kicker">Recorrido · 03</p>
      <h1 id="processing-title">Analizando examen</h1>
      <div className="processing-status" role="status" aria-live="polite">
        <span className="indeterminate-indicator" aria-hidden="true" />
        <span>Esperando la respuesta del análisis para {caseId}.</span>
      </div>
      <div className="journey-skeleton" aria-label="Cargando caso e inspector" role="status"><span /><span /><span /></div>
      <p className="journey-lead">La API responde de forma atómica; no mostramos porcentajes ni etapas que no estén confirmadas.</p>
      <button className="journey-button secondary" type="button" onClick={onCancel}>Cancelar espera</button>
    </div>
  </section>
}
