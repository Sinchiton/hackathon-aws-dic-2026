model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r011c-workspace
Rama: feature/r011c-workspace
Tipo: feature

Reglas compartidas (ruta absoluta, léelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\specs\MVP.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\docs\design\UI_FOCUS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\specs\UX_ACCEPTANCE.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\vitalgraph-frontend\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md

No tocar: aws-emulator-main/, crates/, Cargo.*, infra/, scripts/, archivos fuera del alcance, ramas ajenas. Tope 300 líneas por archivo (CSS incluido); partí en módulos.
Nota de sandbox: si cargo choca con el target compartido por permisos, pedí permiso para el MISMO comando; no cambies CARGO_TARGET_DIR.
Salida esperada: archivos modificados con wc -l, validaciones con salida real, BLOCKED si algo no se pudo, riesgos y supuestos.
Regla: no hagas git add/commit/merge/rebase. No afirmes éxito sin pegar la salida real. Constantes y umbrales: "valor de ingeniería, no clínico".
Hito: H3. Sin red salvo `pnpm install --frozen-lockfile`; SIN dependencias nuevas. Nada inventado: solo datos de la respuesta de la API. Todo en español.

Leé primero docs/design/UI_FOCUS.md (secciones Workspace y Literatura), web/src/App.tsx (componente ResultWorkspace), AnalysisSummary.tsx, EvidenceInspector.tsx, ClinicalSources.tsx, ModelCard.tsx, web/src/styles/{layout,inspector,components}.css y web/e2e/vitalgraph.spec.ts.
ALCANCE ÚNICO: web/src/App.tsx (solo ResultWorkspace; mové ResultWorkspace a web/src/ResultWorkspace.tsx si hace falta para no pasar 300 líneas), AnalysisSummary.tsx, EvidenceInspector.tsx, evidence.ts, ClinicalSources.tsx, ModelCard.tsx, nuevo web/src/InspectorTabs.tsx, web/src/styles/{layout,inspector,components,feedback}.css, nuevo web/src/styles/tabs.css (importarlo desde styles.css), web/e2e/vitalgraph.spec.ts y sus tests Vitest. NO toques web/src/exam/**, web/src/journey/**, crates/.
Estado actual: el recorrido (home → intake → validación → análisis → resultado) y el Focus Viewer ya están integrados. Falta pulir el WORKSPACE de resultado.
Entregables:
 1) Franja de resultado COMPACTA (AnalysisSummary): una banda horizontal con ícono + título + "Siguiente acción" + calidad + "puntaje del modelo (no calibrado)" en una fila (en móvil apila). La "Explicación automática" pasa a un <details> plegado con su origen (narrative_source). Conserva los 6 estados, que abstención/error/carga no muestren puntaje, "No detectado no equivale a sano." y los textos que los tests/e2e usan (heading h1 con el título). El h1 sigue recibiendo foco al terminar el análisis.
 2) Inspector con PESTAÑAS accesibles (InspectorTabs.tsx): "Hallazgos" y "Literatura" (WAI-ARIA tabs: role tablist/tab/tabpanel, aria-selected, aria-controls, flechas ←/→/Inicio/Fin, foco visible). NO muestres "Copiloto" (no existe). La pestaña Literatura monta ClinicalSources solo cuando se abre (carga bajo demanda). La ficha del modelo (ModelCard) queda plegada al pie, fuera de las pestañas.
 3) Literatura ENLAZADA: en cada tarjeta de evidencia, "Fuente(s)" mantiene el enlace DOI, y agregá un botón "Ver en Literatura" por fuente que cambia a la pestaña Literatura y resalta (borde + scrollIntoView sin animación forzada; respetar prefers-reduced-motion) la fuente `source_ids` correspondiente. En Literatura distinguí con una etiqueta "Dataset" vs "Guía clínica" (según el id/URL de la fuente del catálogo: PhysioNet = Dataset; ACC/AHA y ESC = Guía clínica) y conserva "DOI verificado · contenido y sección no revisados" y "Contexto del hallazgo; no valida este modelo." Sin cambiar catalog.rs ni el contenido de las fuentes.
 4) UN SOLO SCROLL: la página no debe mostrar dos barras de desplazamiento. En escritorio (≥1100 px) el inspector NO tiene overflow interno ni altura máxima propia: la columna usa position: sticky solo si cabe en el viewport, si no fluye con la página. Probalo a 1366×768 y 1920×1080 (en Playwright: ningún elemento del workspace con scrollHeight > clientHeight y overflow auto/scroll, salvo el contenido del propio visor si lo hubiera). Sin desborde horizontal a 390 px.
 5) ModelCard: agregá una línea de procedencia con una constante exportada `TRAINING_PROVENANCE = 'Entrenamiento local (CPU); sin job de SageMaker registrado'` (la podrán cambiar cuando exista evidencia). No afirmes SageMaker. Mantené las métricas y definiciones tal cual.
 6) Tests: Vitest (estado de pestañas y navegación por teclado como función pura o con testing sin dependencias nuevas; clasificación Dataset vs Guía). E2E: pestañas por teclado, "Ver en Literatura" abre la pestaña y resalta la fuente, un solo scroll a 1366×768 y 1920×1080, la franja compacta (la altura del resumen a 1366 es < 30 % del viewport), no hay peticiones locales al usar pestañas/zoom (la cuenta de peticiones existente debe seguir pasando). Los tests actuales deben seguir pasando; actualizá solo lo que cambia por diseño. Capturas docs/audit/ui-focus-workspace-{1366,1920,390}.png.
Validación (salida real): cd web ; pnpm install --frozen-lockfile ; pnpm typecheck ; pnpm test ; pnpm build ; node scripts/contrast.mjs ; pnpm e2e. Reportá bundle y wc -l de cada archivo tocado. Verificá que no queden procesos tuyos vivos (api 9000 / vite 5173).
