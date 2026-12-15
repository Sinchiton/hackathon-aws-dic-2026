type Icon = 'ecg' | 'lab' | 'imaging' | 'docs'

const ICON_PATHS: Record<Icon, string> = {
  ecg: 'M3 12h4l2-6 4 12 2-6h6',
  lab: 'M9 3h6M10 3v6l-5 9a2 2 0 0 0 2 3h10a2 2 0 0 0 2-3l-5-9V3',
  imaging: 'M4 5h16v14H4zM8 15l3-4 3 3 2-2 2 3',
  docs: 'M7 3h7l4 4v14H7zM14 3v4h4M10 12h5M10 16h5',
}

const MODALITIES: Array<{ id: Icon; name: string; description: string; available: boolean }> = [
  { id: 'ecg', name: 'ECG', description: 'Registro de una derivación', available: true },
  { id: 'lab', name: 'Laboratorio', description: 'Resultados y series', available: false },
  { id: 'imaging', name: 'Radiología', description: 'Imágenes y regiones', available: false },
  { id: 'docs', name: 'Documentos', description: 'Informes y notas', available: false },
]

export function ModalitySelector() {
  return <section className="modality-section" aria-labelledby="modality-title">
    <h2 id="modality-title" className="section-label">1 · Modalidad del examen</h2>
    <ul className="modality-list">
      {MODALITIES.map(item => <li key={item.id}>
        <button className={`modality-card${item.available ? ' is-active' : ''}`} type="button" disabled={!item.available} aria-pressed={item.available}>
          <svg className="modality-icon" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d={ICON_PATHS[item.id]} /></svg>
          <span className="modality-text"><strong>{item.name}</strong><small>{item.description}</small></span>
        </button>
      </li>)}
    </ul>
    <p className="modality-note">Laboratorio, Radiología y Documentos: próximamente.</p>
  </section>
}
