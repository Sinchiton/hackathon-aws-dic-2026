model: gpt-5.6-luna
reasoning_effort: medium

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r021d-intake
Rama: feature/r021d-intake
Tipo: feature

Reglas compartidas (rutas absolutas, leelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\vitalgraph-frontend\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md

Objetivo: pantalla de ingreso con ejemplos cargables, panel derecho legible por sección y procedencia del modelo.

ALCANCE ÚNICO: web/src/journey/** (NewAnalysis, Home, etc.), web/src/styles/journey.css, components.css, inspector*.css, tabs.css, layout.css (solo reglas del workspace/columnas, NO la base tipográfica ni .view-enter), web/src/InspectorTabs.tsx, EvidenceInspector.tsx, ModelCard.tsx, ClinicalSources.tsx, ResultWorkspace.tsx, CaseHeader.tsx, AnalysisSummary.tsx, AbstentionBanner.tsx, RecommendationCard.tsx (+ sus tests), web/public/samples/README.md. NO toques exam/, copilot/, api/client.ts (ya tiene el tipo ModelProvenance y askCopilot con foco), tokens.css, App.tsx, crates/, infra/.

Tokens disponibles: --color-*, --color-surface-raised, --color-primary-soft, --color-against-fill, --font-display (títulos), --font-body, --font-data (mediciones/datos), --motion-*. Sobrio.

1) NewAnalysis: sección "Ejemplos para probar la carga": los 5 pares reales de web/public/samples (A02231, A02446, A03081, A07028, A07042; leé samples/README.md para etiquetas) servidos en /samples/<id>.hea|.mat. Cada ejemplo: título, clase de referencia si la sabés del README, botón "Cargar ejemplo" (fetch same-origin de .hea y .mat → new File([...]) → pasa por inspectUploadPair EXISTENTE y deja el resumen listo para "Analizar examen"; no dupliques la validación) y enlaces "Descargar .hea / .mat". Funciona solo si capabilities.upload !== 'off'; si está 'off' mostralos como descarga sin cargar. Errores de fetch con mensaje claro. Rediseñá la dropzone y la grilla de casos (más aire, jerarquía clara, tarjetas sobrias) sin cambiar props públicas de NewAnalysis.
2) Panel derecho por secciones: el inspector deja de ser tabs largos. Nueva estructura en InspectorTabs/ResultWorkspace: (a) "Tramo seleccionado" arriba: si `selected` (EvidenceItem) existe muestra título legible, medición con --font-data, dirección, contribución (reusá DivergingBar/EvidenceRow lógica de EvidenceInspector), fuentes y limitaciones en acordeón; si no hay selección, un estado vacío claro "Elegí un tramo en la barra del ECG"; (b) debajo "Todos los hallazgos" colapsado (lista actual, compacta); (c) Literatura en un acordeón/pestaña simple. El Copiloto ya NO es pestaña: dejá en ResultWorkspace un punto de montaje `<CopilotPanel data focus={selected} onLocate onViewSource enabled={capabilities.chat} />` importando `CopilotPanel` desde './copilot/CopilotPanel' (existe; acepta props {data, focus?, onLocate, onViewSource, enabled?}); onViewSource debe abrir Literatura con la fuente resaltada. Transición al cambiar de tramo: crossfade con la clase global .panel-swap (key por id del tramo). Mantené los tests de InspectorTabs/EvidenceInspector verdes (actualizalos si cambia INSPECTOR_TABS; no los borres).
3) ModelCard: leé `model_provenance` de /api/health (usa fetchHealth de api/client.ts, ya existe; hacelo vía useCapabilities si conviene SIN editar api/): si existe, mostrá "Entrenado en Amazon SageMaker", ARN del job y SHA-256 (truncado con copiar/expandir). Si no existe, comportamiento actual. No inventes datos: solo lo que devuelva la API.
4) Estilos sobrios, legibles, contraste AA; sin neón. Transiciones con var(--motion-base)/var(--ease-out), anuladas por prefers-reduced-motion.

Validación (pegá salida real): `pnpm exec tsc --noEmit` y `pnpm exec vitest run` en web/ del worktree (node_modules instalado; NO red, NO npm). `wc -l` de cada archivo (tope 300). Sin `vite build`.
No hagas git add/commit/merge/rebase. No afirmes éxito sin salida real. UTF-8, español.
