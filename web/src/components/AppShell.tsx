import { useState, type ReactNode } from 'react'
import type { FlowState } from '../journey/useAnalysisFlow'

const CRUMBS: Record<FlowState, string> = {
  home: 'Inicio',
  intake: 'Nuevo análisis',
  validating: 'Validar examen',
  analyzing: 'Procesando',
  error: 'No se pudo completar',
  result: 'Workspace · Electrocardiograma',
}

type IconName = 'home' | 'plus' | 'pulse' | 'menu'

function Icon({ name }: { name: IconName }) {
  const paths: Record<IconName, string> = {
    home: 'M3 11l9-7 9 7M5 10v9h5v-5h4v5h5v-9',
    plus: 'M12 5v14M5 12h14',
    pulse: 'M3 12h4l2-6 4 12 2-6h6',
    menu: 'M4 7h16M4 12h16M4 17h16',
  }
  return <svg className="nav-icon" viewBox="0 0 24 24" aria-hidden="true" focusable="false"><path d={paths[name]} /></svg>
}

type Props = {
  state: FlowState
  workspaceHref?: string
  onNewAnalysis: () => void
  children: ReactNode
}

export function AppShell({ state, workspaceHref, onNewAnalysis, children }: Props) {
  const [collapsed, setCollapsed] = useState(false)
  const nav = (active: boolean) => (active ? { 'aria-current': 'page' as const } : {})
  return <div className={`shell${collapsed ? ' is-collapsed' : ''}`}>
    <a className="skip-link" href="#main-content">Saltar al contenido</a>
    <aside className="side" aria-label="Navegación principal">
      <a className="brand" href="#/" aria-label="VitalGraph, ir al inicio"><span className="brand-mark">V</span><strong className="nav-label">VitalGraph</strong></a>
      <nav className="side-nav" aria-label="Secciones">
        <a href="#/" className="nav-link" {...nav(state === 'home')}><Icon name="home" /><span className="nav-label">Inicio</span></a>
        <button type="button" className="nav-link" onClick={onNewAnalysis} {...nav(state === 'intake' || state === 'validating' || state === 'analyzing' || state === 'error')}><Icon name="plus" /><span className="nav-label">Nuevo análisis</span></button>
        {workspaceHref && <a href={workspaceHref} className="nav-link" {...nav(state === 'result')}><Icon name="pulse" /><span className="nav-label">Workspace</span></a>}
      </nav>
      <button type="button" className="side-toggle" aria-expanded={!collapsed} onClick={() => setCollapsed(value => !value)}>
        <Icon name="menu" /><span className="nav-label">{collapsed ? 'Expandir' : 'Plegar menú'}</span>
      </button>
      <p className="side-foot nav-label">Solo investigación.<br />Datos públicos o de prueba.</p>
    </aside>
    <div className="app">
      <header className="top">
        <nav className="crumbs" aria-label="Ubicación"><a href="#/">VitalGraph</a><span aria-hidden="true">/</span><span aria-current="page">{CRUMBS[state]}</span></nav>
        <button className="topbar-action" type="button" onClick={onNewAnalysis}>Nuevo análisis</button>
      </header>
      <main id="main-content">{children}</main>
    </div>
  </div>
}
