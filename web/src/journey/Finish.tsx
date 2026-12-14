export function Finish({ onNewAnalysis, onCases }: { onNewAnalysis: () => void; onCases: () => void }) {
  return <section className="journey-finish" aria-label="Siguiente paso">
    <p>El caso queda disponible para revisión humana y trazabilidad de sus mediciones.</p>
    <div className="journey-actions">
      <button className="journey-button primary" type="button" onClick={onNewAnalysis}>Nuevo análisis</button>
      <button className="journey-button secondary" type="button" onClick={onCases}>Volver a casos</button>
    </div>
  </section>
}
