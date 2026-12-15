model: gpt-5.6-luna
reasoning_effort: medium

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r022d-lens
Rama: feature/r022d-lens
Tipo: feature

Reglas compartidas (rutas absolutas, leelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\vitalgraph-frontend\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md
Referencia visual de composición (solo lectura, NO copiar su JS ni sus datos sintéticos): E:\PROYECTOS\PORTAFOLIO\HackathonAws\VitalGraph_UI_Light.html y E:\PROYECTOS\PORTAFOLIO\HackathonAws\vitalgraph_light_workspace.png

CONTEXTO CP UI-04 (rediseño Clinical Light). El tema ya está migrado (commit base de esta rama): tokens claros en web/src/styles/tokens.css (--color-background #F4F7FA, --color-surface #FFF, --color-surface-secondary #EEF3F7, --color-border, --color-primary #087E78, --color-primary-strong, --color-primary-soft #E0F3EF, --color-on-primary, --color-foreground, --color-muted, --color-warning(-soft), --color-error, --color-information), fuente única del sistema (--font-sans; --font-mono SOLO para ids y mediciones), AppShell en web/src/components/AppShell.tsx + styles/shell.css (NO los toques). Sin serif, sin marrón, sin colores hardcodeados: usá solo tokens. Sin librerías nuevas, sin iconos externos, sin animaciones pesadas. No cambies contratos de API ni datos clínicos; no inventes resultados.

REGLAS ANTI-DESBORDE (criterio de aceptación DURO; yo mido scrollWidth<=clientWidth en 1920,1536,1366,1024,768,390,320 px):
 - prohibido overflow-x:hidden para esconder un desborde; arreglá la causa.
 - hijos de grid/flex con min-width:0; grids con minmax(0,1fr); paneles con scroll con min-height:0; max-width:100% en visores/imágenes/svg/canvas; overflow-wrap:anywhere en URLs/ids/títulos largos; toolbars con flex-wrap; sin anchos fijos en px que superen 320px de viewport; evitá scrolls anidados.
 - todo debe verse bien desde 320 px hasta 1920 px.

Tope de líneas: ningún archivo de código supera 300 líneas (css incluido); partí en módulos. UTF-8, español. Rutas siempre absolutas.
Validación (pegá salida real): en web/ de tu worktree: node node_modules/typescript/bin/tsc --noEmit ; node node_modules/vitest/vitest.mjs run ; wc -l de cada archivo tocado. NO uses pnpm, NO npm, NO vite build, NO red. Actualizá los tests que cambien por la nueva estructura, no los borres ni los debilites.
No hagas git add/commit/merge/rebase. No afirmes éxito sin salida real. Si algo del alcance no se puede hacer, decilo en BLOCKED con el motivo.

OBJETIVO: refinar el Focus Lens (visor ECG) en tema claro, responsive y sin desbordes. NO reescribas la lógica de viewport.

ALCANCE ÚNICO: web/src/exam/** (EcgViewer, EcgDetail, SectionStrip, FocusOverview, sections, useViewport, viewport y sus tests), web/src/styles/viewer.css y focus.css. NO toques ResultWorkspace/Inspector*/copilot/journey/App/AppShell/tokens/layout/shell/components.css, crates/, infra/. Las props públicas de ExamRenderer y EcgViewer NO cambian (otro minion trabaja el inspector). viewport.ts/useViewport.ts y sus tests deben seguir verdes sin debilitarlos.

1) Selector de ventana integrado sobre la vista general: borde fino, relleno translúcido (color-mix con --color-primary), agarraderas discretas, área de arrastre amplia, rango temporal visible ("a – b s"), señal general atenuada, ventana activa destacada. Detalle de alta resolución debajo. Ventanas 2 s / 4 s / 8 s / Todo, zoom, desplazamiento, teclado (+ - 0 flechas) y Restablecer conservados. Quitá controles redundantes (si arrastrar el selector y las ventanas ya cubren el zoom, no dupliques botones sin necesidad; mantené accesibilidad por teclado).
2) Tema claro: papel milimetrado sutil (líneas finas, no invasivas), traza teal (--color-trace), picos R y ventanas RR legibles, barra de tramos (SectionStrip) sin números apretados: a ancho chico los 24 segmentos NO pueden recortar ni solapar sus etiquetas (ocultá la etiqueta numérica por debajo de cierto ancho o mostrala cada n segmentos, pero conservá aria-label y teclado). Leyenda tipo/ más largo-corto/ sin medición legible en claro.
3) Responsive: el SVG/canvas usa viewBox/ancho 100% y alto con clamp (el detalle a 390 px hoy queda como un bloque enorme y vacío: alto proporcionado ~clamp(200px, 32vh, 360px)); toolbars con flex-wrap; checkboxes de capas (Picos R / Intervalos RR / Ventana de evidencia) en una fila que envuelva; ningún elemento más ancho que el contenedor a 320 px.
4) Seleccionar un hallazgo o tramo enfoca su rango (ya existe focusRange): conservalo; NO inventes regiones de anomalía (las evidencias son globales; no dibujes zonas "anómalas"). No agregues comparación por opacidad (no hay registros comparables).
5) Rendimiento: actualizaciones de alta frecuencia (arrastre del selector, zoom) con requestAnimationFrame; sin re-render innecesario; sin llamadas de red; respetá prefers-reduced-motion en la animación de focusRange.
