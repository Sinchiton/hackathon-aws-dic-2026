import { isImplementedModality, rendererForModality } from '../exam/registry'
import type { CaseFixture } from '../types'

const modalities = [
  { name: 'ECG', registryName: 'ECG' },
  { name: 'Imagen', registryName: 'imagen' },
  { name: 'Tabla', registryName: 'tabla' },
  { name: 'Texto', registryName: 'texto' },
]

export function NewAnalysis({ cases, selectedCaseId, invalidMessage, onSelectCase }: { cases: CaseFixture[]; selectedCaseId?: string; invalidMessage?: string; onSelectCase: (caseId: string) => void }) {
  return <section className="journey-page" aria-labelledby="new-analysis-title">
    <div className="journey-content">
      <p className="journey-kicker">Recorrido · 01</p>
      <h1 id="new-analysis-title">Nuevo análisis</h1>
      <p className="journey-lead">Elegí una modalidad implementada y un caso público para revisar sus datos trazables.</p>
      {invalidMessage && <p className="journey-message error" role="alert">{invalidMessage}</p>}
      <div className="journey-section">
        <h2>Modalidad</h2>
        <div className="modality-grid">
          {modalities.map(modality => {
            const available = isImplementedModality(modality.registryName) && rendererForModality(modality.registryName) === 'ecg'
            return <button className="modality-option" type="button" key={modality.name} disabled={!available} aria-disabled={!available}>
              <span>{modality.name}</span><small>{available ? 'Disponible' : 'Expansión prevista'}</small>
            </button>
          })}
        </div>
      </div>
      <div className="journey-section">
        <h2>Casos públicos de demostración</h2>
        <div className="case-grid">
          {cases.map(item => <button className={`case-option${item.id === selectedCaseId ? ' selected' : ''}`} type="button" key={item.id} onClick={() => onSelectCase(item.id)}>
            <span className="case-option-title">{item.label}</span>
            <span>ECG · derivación única</span>
            <span>Origen público: PhysioNet/CinC 2017</span>
          </button>)}
        </div>
      </div>
      <p className="journey-footnote">No hay carga de archivos: la API pública acepta solo estos casos públicos. La frecuencia, la duración y el registro de origen se informan en la respuesta del análisis.</p>
    </div>
  </section>
}
