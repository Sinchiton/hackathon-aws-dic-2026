import { ALLOWED_CASE_IDS, ALLOWED_CASE_LABELS } from '../api/client'

const SOURCE = 'PhysioNet/CinC 2017'

export function CaseTable({ selectedCaseId, onSelectCase }: { selectedCaseId?: string; onSelectCase: (caseId: string) => void }) {
  return <section className="panel" aria-labelledby="demo-title">
    <h2 id="demo-title" className="section-label">B · Caso de demostración</h2>
    <p className="panel-note">Registros públicos autorizados. Fuente: PhysioNet/Computing in Cardiology Challenge 2017, licencia ODC-By 1.0 (atribución obligatoria).</p>
    <table className="case-table">
      <thead><tr><th scope="col">Caso</th><th scope="col">ID</th><th scope="col">Examen</th><th scope="col">Fuente</th><th scope="col"><span className="sr-only">Acción</span></th></tr></thead>
      <tbody>
        {ALLOWED_CASE_IDS.map(id => <tr key={id} className={id === selectedCaseId ? 'is-selected' : undefined}>
          <th scope="row" data-label="Caso">{ALLOWED_CASE_LABELS[id]}</th>
          <td data-label="ID" className="mono">{id}</td>
          <td data-label="Examen">ECG</td>
          <td data-label="Fuente">{SOURCE}</td>
          <td className="case-action"><button className="journey-button secondary compact" type="button" onClick={() => onSelectCase(id)} aria-label={`Analizar ${ALLOWED_CASE_LABELS[id]}`}>Analizar</button></td>
        </tr>)}
      </tbody>
    </table>
  </section>
}
