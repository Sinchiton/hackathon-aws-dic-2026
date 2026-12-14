export function Home({ onNewAnalysis, onExplore }: { onNewAnalysis: () => void; onExplore: () => void }) {
  return <section className="journey-page home-page" aria-labelledby="home-title">
    <div className="home-backdrop" aria-hidden="true">
      <svg viewBox="0 0 720 240" focusable="false"><path d="M0 144 C72 78 108 210 180 132 S288 78 360 132 S468 210 540 132 S648 78 720 132" /><path d="M0 178 C72 112 108 244 180 166 S288 112 360 166 S468 244 540 166 S648 112 720 166" /></svg>
    </div>
    <div className="journey-content home-content">
      <p className="journey-kicker">VitalGraph AI · evidencia sobre ECG</p>
      <h1 id="home-title">Del trazado a una revisión auditable.</h1>
      <p className="journey-lead">Explorá señales públicas o sintéticas, sus mediciones y la evidencia que las respalda. El resultado mantiene separado lo matemático de la revisión humana.</p>
      <div className="journey-actions">
        <button className="journey-button primary" type="button" onClick={onNewAnalysis}>Nuevo análisis</button>
        <button className="journey-button secondary" type="button" onClick={onExplore}>Explorar casos de demostración</button>
      </div>
      <p className="research-notice">Solo investigación; no es diagnóstico.</p>
    </div>
  </section>
}
