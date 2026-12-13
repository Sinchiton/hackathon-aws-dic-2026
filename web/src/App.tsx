import { useMemo, useState } from 'react'
import { EvidencePanel } from './EvidencePanel'
import { FIXTURES } from './fixtures'
import type { EvidenceItem } from './types'
import './styles.css'

function SignalChart({ signal, selected }: { signal: number[]; selected?: EvidenceItem }) {
  const points = useMemo(() => signal.map((value, index) => `${30 + index * 4.8},${105 - value * 70}`).join(' '), [signal])
  const marker = selected?.locator?.kind === 'signal' ? selected.locator : undefined
  return <div className="chart-wrap"><svg viewBox="0 0 910 150" role="img" aria-label="Synthetic ECG trace with sample locator markers">
    <g className="grid">{[25, 55, 85, 115].map(y => <line key={y} x1="30" x2="890" y1={y} y2={y} />)}{[30, 270, 510, 750].map(x => <line key={x} x1={x} x2={x} y1="12" y2="136" />)}</g>
    {marker && <rect className="selection" x={30 + marker.start_sample * 4.8} width={(marker.end_sample - marker.start_sample) * 4.8} y="12" height="124" rx="4" />}
    <polyline className="trace" points={points} />
    <line className="axis" x1="30" x2="890" y1="136" y2="136" />
  </svg><div className="axis-labels"><span>0 samples</span><span>500 ms · 250 Hz</span><span>179 samples</span></div></div>
}

export default function App() {
  const [caseId, setCaseId] = useState(FIXTURES[0].id)
  const [selected, setSelected] = useState<EvidenceItem>()
  const fixture = FIXTURES.find(item => item.id === caseId) ?? FIXTURES[0]
  const abstained = Boolean(fixture.prediction.abstain_reason)
  return <div className="app-shell">
    <header className="topbar"><div className="brand"><span className="brand-mark">V</span><div><strong>VitalGraph</strong><span>AI / evidence workspace</span></div></div><div className="topbar-meta"><span className="status-dot" />Local fixture mode <span className="divider" /> schema {fixture.exam.schema_version}</div></header>
    <main>
      <div className="intro"><div><p className="eyebrow">ECG copilot · research edition</p><h1>Make the signal<br /><em>auditable.</em></h1><p className="lede">A transparent view of model score, localized observations, and the limits around them.</p></div><div className="research-note"><span>◎</span><div><strong>Research only</strong><br />Synthetic fixtures · no clinical use</div></div></div>
      <section className="case-bar"><div><label htmlFor="case-select">CASE SELECTOR</label><select id="case-select" value={caseId} onChange={event => { setCaseId(event.target.value); setSelected(undefined) }}>{FIXTURES.map(item => <option key={item.id} value={item.id}>{item.label} · {item.id.replace('synthetic-', '')}</option>)}</select></div><div className="case-meta"><span className="synthetic-pill">SYNTHETIC</span><span>{fixture.exam.id}</span><span>•</span><span>Lead I / 250 Hz</span></div></section>
      {abstained && <div className="abstain-banner"><span className="alert-icon">!</span><div><strong>Abstention active</strong><p>{fixture.prediction.abstain_reason} No pattern conclusion is presented.</p></div><span className="abstain-action">INDETERMINATE</span></div>}
      <div className="workspace-grid"><div className="left-column"><section className="signal-panel"><div className="section-heading"><div><p className="eyebrow">Signal viewer</p><h2>Lead I <span>/ {fixture.summary}</span></h2></div><span className="quality"><i className={fixture.prediction.quality} /> quality: {fixture.prediction.quality}</span></div><SignalChart signal={fixture.signal} selected={selected} /><div className="signal-foot"><span>Source <strong>{fixture.exam.payload_ref}</strong></span><span>Markers are original sample indices</span></div></section><section className="score-card"><div><p className="eyebrow">Model output</p><h2>{abstained ? 'Score withheld' : fixture.prediction.target.replace('_', ' ')}</h2><p>Raw score · not a calibrated probability</p></div><strong className="score-value">{abstained ? '—' : `${fixture.prediction.score > 0 ? '+' : ''}${fixture.prediction.score.toFixed(2)}`}</strong></section></div><EvidencePanel fixture={fixture} onLocate={setSelected} /></div>
      <footer className="app-footer"><span>VitalGraph AI <b>·</b> schema v1</span><span>No network requests · no uploads · all data synthetic</span><span>Human review required</span></footer>
    </main>
  </div>
}
