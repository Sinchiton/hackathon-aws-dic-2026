const BEAT = 'l14 0 l5 -5 l5 5 l12 0 l4 6 l4 -52 l5 62 l5 -16 l14 0 l8 -9 l10 9'

function HeroSignal() {
  const path = `M0 70 ${Array.from({ length: 7 }, () => BEAT).join(' l12 0 ')} l20 0`
  return <figure className="hero-signal">
    <svg viewBox="0 0 560 140" preserveAspectRatio="xMinYMid slice" role="img" aria-label="Trazo ilustrativo de un electrocardiograma">
      <g className="hero-grid" aria-hidden="true">{Array.from({ length: 13 }, (_, i) => <line key={i} x1={i * 46.7} x2={i * 46.7} y1="0" y2="140" />)}{Array.from({ length: 4 }, (_, i) => <line key={`h${i}`} x1="0" x2="560" y1={i * 46.7} y2={i * 46.7} />)}</g>
      <path className="hero-trace" d={path} />
    </svg>
    <figcaption>Trazo ilustrativo, no es un registro real.</figcaption>
  </figure>
}

const CAPABILITIES = [
  { name: 'ECG', note: 'Disponible', available: true },
  { name: 'Laboratorio', note: 'Próximamente', available: false },
  { name: 'Radiología', note: 'Próximamente', available: false },
  { name: 'Documentos', note: 'Próximamente', available: false },
]

export function Home({ onNewAnalysis, onExplore }: { onNewAnalysis: () => void; onExplore: () => void }) {
  return <section className="journey-page home-page" aria-labelledby="home-title">
    <div className="hero">
      <div className="hero-copy">
        <p className="hero-kicker">VitalGraph AI · copiloto de evidencia</p>
        <h1 id="home-title">Del trazado a una revisión auditable.</h1>
        <p className="hero-lead">Analizá exámenes públicos o de prueba y revisá cada medición con su evidencia. El resultado separa lo matemático de la revisión humana y se abstiene cuando la señal no alcanza.</p>
        <div className="journey-actions">
          <button className="journey-button primary" type="button" onClick={onNewAnalysis}>Nuevo análisis</button>
          <button className="journey-button secondary" type="button" onClick={onExplore}>Explorar casos de demostración</button>
        </div>
      </div>
      <HeroSignal />
    </div>
    <ul className="capability-row" aria-label="Modalidades de la plataforma">
      {CAPABILITIES.map(item => <li key={item.name} className={item.available ? 'is-available' : undefined}><strong>{item.name}</strong><span>{item.note}</span></li>)}
    </ul>
    <p className="research-notice">Solo investigación; no es diagnóstico.</p>
  </section>
}
