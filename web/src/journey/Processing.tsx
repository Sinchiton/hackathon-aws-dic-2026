export function Processing({ caseId, onCancel }: { caseId?: string; onCancel: () => void }) {
  return <section className="journey-page narrow-page" aria-labelledby="processing-title">
    <header className="page-head"><h1 id="processing-title">Analizando examen</h1></header>
    <div className="panel">
      <div className="processing-status" role="status" aria-live="polite">
        <span className="indeterminate-indicator" aria-hidden="true" />
        <span>Esperando la respuesta del análisis para <span className="mono">{caseId}</span>.</span>
      </div>
      <div className="journey-skeleton" aria-label="Cargando caso e inspector" role="status"><span /><span /><span /></div>
      <p className="panel-note">La API responde de forma atómica; no mostramos porcentajes ni etapas que no estén confirmadas.</p>
      <button className="journey-button secondary" type="button" onClick={onCancel}>Cancelar espera</button>
    </div>
  </section>
}
