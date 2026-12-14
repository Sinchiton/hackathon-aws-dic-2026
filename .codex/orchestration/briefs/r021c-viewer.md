model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r021c-viewer
Rama: feature/r021c-viewer
Tipo: feature

Reglas compartidas (rutas absolutas, leelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\vitalgraph-frontend\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\ecg-evidence-contracts\SKILL.md

Objetivo: visor ECG profesional con la señal dividida en SECCIONES dentro de la misma barra del ECG.

ALCANCE ÚNICO: web/src/exam/** , web/src/styles/viewer.css, web/src/styles/focus.css, web/src/SignalChart.tsx(+test) si no lo usa nadie más (buscá antes), tests nuevos dentro de web/src/exam/. NO toques tokens.css, App.tsx, InspectorTabs, EvidenceInspector, copilot/, api/, journey/ (otros slots). Sin dependencias nuevas.

Paleta/tipografía ya definidas en tokens.css: --color-trace (#03F7EB, SOLO traza y tramo seleccionado), --color-primary, --color-against-fill, --color-warning, --color-surface-raised, --font-data (cifras/ejes), --motion-fast/--motion-base/--ease-out. Usá solo estas variables.

1) Gráfico (EcgDetail.tsx; reusá downsampleVisible/useViewport/viewport.ts, NO cambies su lógica ni rompas sus tests): papel milimetrado real (cuadrícula menor y mayor sutil, color de borde con baja opacidad), ejes con ticks y etiquetas legibles en segundos (abajo) y mV (izquierda) con --font-data, traza de 1.5 px con stroke-linejoin round en --color-trace, picos R como marcas discretas pequeñas (no círculos grandes), tooltip/crosshair legible, sin los 4 renglones de grilla actuales. Altura mayor y responsiva. Mantené aria-label y teclado (+ - 0 flechas).
2) Barra de secciones DENTRO del visor, pegada bajo la traza y alineada al eje de tiempo (mismo x que el gráfico): archivo nuevo exam/sections.ts (lógica pura + tests Vitest) que deriva secciones desde observations: cada observación code==='rr_interval' con locator.kind==='signal' es un tramo [start_sample,end_sample]; asociá la evidencia correspondiente (data.evidence por observation_id) y su dirección (support/against/uncertain). Si no hay RR, caé a ventanas fijas de ~2 s etiquetadas "Tramo n". Componente exam/SectionStrip.tsx: segmentos clicables/teclado (role="listbox"/"option" o botones con aria-pressed), color por dirección (apoya: primario; en contra: --color-against-fill; incierto: warning; sin evidencia: borde), indicador del tramo seleccionado con transición suave (deslizante, var(--motion-base)). Al elegir un tramo: llama onSelectSection(evidencia asociada o undefined) y hace zoom suave al tramo (interpolá el rango con requestAnimationFrame ~240 ms; con prefers-reduced-motion salto directo). Tooltip/etiqueta con duración RR y dirección en español.
3) EcgViewer: integra gráfico + SectionStrip + mini-mapa existente (FocusOverview), simplificá la barra de controles (zoom, restablecer, capas) con estilo sobrio. Nueva prop opcional `onSelectEvidence?: (item: EvidenceItem | undefined) => void` en EcgViewer y ExamRenderer (ExamRenderer solo la reenvía) para que ResultWorkspace la cablee después; `selected` sigue controlando el tramo resaltado desde afuera.
4) Estilos en viewer.css y focus.css con variables; títulos h2/h3 ya usan Cormorant. Sobrio: sin neón fuera de traza/selección. Animaciones anuladas con prefers-reduced-motion.
5) Tests Vitest de sections.ts (derivación con RR, fallback sin RR, asociación de evidencia, solapes) y que los tests existentes de exam/ sigan pasando.

Validación (pegá salida real): `pnpm typecheck` y `pnpm test` en web/ del worktree (node_modules ya instalado; NO uses npm ni red; si pnpm intenta instalar, usá `pnpm exec tsc --noEmit` y `pnpm exec vitest run`). `wc -l` de cada archivo (tope 300; partí en módulos). Sin `vite build`.
No hagas git add/commit/merge/rebase. No afirmes éxito sin salida real. UTF-8, español.
