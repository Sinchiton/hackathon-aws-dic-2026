export function ErrorState({ message, onRetry, onCases, onExample, showExample = true }: { message: string; onRetry: () => void; onCases: () => void; onExample: () => void; showExample?: boolean }) {
  return <section className="journey-page" aria-labelledby="error-title">
    <div className="journey-content narrow-content">
      <p className="journey-kicker">Recorrido · error recuperable</p>
      <h1 id="error-title">No se pudo completar el análisis</h1>
      <p className="journey-message error" role="alert">{message}</p>
      <div className="journey-actions">
        <button className="journey-button primary" type="button" onClick={onRetry}>Reintentar</button>
        <button className="journey-button secondary" type="button" onClick={onCases}>Volver a casos</button>
        {showExample && <button className="journey-button tertiary" type="button" onClick={onExample}>Ver datos de ejemplo</button>}
      </div>
    </div>
  </section>
}
