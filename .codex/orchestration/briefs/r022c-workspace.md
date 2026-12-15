model: gpt-5.6-luna
reasoning_effort: medium

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r022c-workspace
Rama: feature/r022c-workspace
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

OBJETIVO: workspace del resultado e inspector derecho de 3 pestañas, compacto y sin desbordes.

ALCANCE ÚNICO: web/src/ResultWorkspace.tsx, AnalysisSummary.tsx, CaseHeader.tsx, AbstentionBanner.tsx, RecommendationCard.tsx, InspectorTabs.tsx, EvidenceInspector.tsx, SectionDetail.tsx, ClinicalSources.tsx, SourceAttribution.tsx, ModelCard.tsx, web/src/copilot/**, web/src/styles/components.css, inspector.css, inspector-evidence.css, inspector-sources.css, inspector-model.css, copilot.css, tabs.css, feedback.css, y SOLO las reglas .workspace/.primary-column/.inspector-column de web/src/styles/layout.css; más los tests de estos archivos. NO toques exam/ (visor) ni viewer.css/focus.css, journey/**, App.tsx, AppShell, tokens.css, shell.css, crates/, infra/. Las props públicas de ExamRenderer/EcgViewer (selectedSection, onSelectSection, focus, etc.) NO cambian: otro minion trabaja el visor.

1) Resumen de resultado compacto (una franja, patrón .result del prototipo HTML, borde izquierdo warning cuando hay señalamiento): QUÉ encontró (titular legible), SIGUIENTE ACCIÓN, CALIDAD, una limitación esencial. RawScore, REACQUIRE_FOR_REVIEW, enums, ids y términos de ingeniería salen de la vista principal y van a un "Detalle técnico" colapsable secundario (junto con la ficha del modelo/procedencia SageMaker, que se conserva). La explicación determinista va en lenguaje claro y NO se rotula "Bedrock" (solo narrative_source==='bedrock' lleva esa etiqueta). Mantené la abstención: si abstiene, el resumen lo dice y no muestra puntaje.
2) Layout: columna principal minmax(0,1fr) + inspector de ancho 320–380 px; el inspector no es más alto que el viewport inútilmente (scroll interno con min-height:0 solo si hace falta, evitá scrolls anidados); en <900 px se apila (visor arriba, inspector abajo). Sin vacío grande en el centro.
3) Inspector con TRES pestañas accesibles (role tablist/tab/tabpanel, flechas de teclado, aria-selected): "Hallazgos", "Literatura", "Copiloto". Hallazgos: una evidencia seleccionada (o el tramo de SectionDetail) con título, medición real (--font-mono solo para el número), significado en lenguaje claro y botón "Localizar en el visor", más lista compacta de las demás; separá visualmente Medición / Contribución / Literatura / Limitaciones; "contribución del modelo ≠ confirmación diagnóstica"; no repitas la advertencia ni las fuentes en cada tarjeta. Literatura: título a ancho completo, tipo de fuente y estado de revisión en una línea secundaria que envuelve (flex-wrap), URLs con overflow-wrap:anywhere; elimina el layout título+badges en fila (hoy .source-badges se sale ~20 px a 1920 px con la literatura abierta: ese desborde DEBE desaparecer); atribución del dataset una vez. Copiloto: conversación + entrada SOLO si capabilities.chat; si no está habilitado, un mensaje compacto sin formulario ni textarea. El chat sigue anclado al tramo/evidencia (sectionContext, focus_evidence_id) y onViewSource abre Literatura resaltando la fuente.
4) Transición suave entre pestañas/tramos con .panel-swap (global); sin llamadas de red al cambiar de pestaña.
5) Verificá a mano en el DOM que ningún texto largo (título de fuente, URL de 150 caracteres, pregunta larga en el textarea) crea scroll horizontal.
