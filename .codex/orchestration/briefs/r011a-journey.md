model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r011a-journey
Rama: feature/r011a-journey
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

Leé primero docs/design/UI_FOCUS.md (la spec manda), web/src/App.tsx, web/src/api/client.ts, web/src/exam/registry.ts, web/src/CaseHeader.tsx y web/e2e/vitalgraph.spec.ts.
ALCANCE ÚNICO (solo estos): web/src/App.tsx, web/src/journey/** (nuevo), web/src/styles/journey.css (nuevo; importarlo desde web/src/styles.css), web/src/styles/layout.css (solo la topbar/shell), web/src/AppFooter.tsx, web/src/CaseHeader.tsx, web/e2e/vitalgraph.spec.ts.
NO TOQUES web/src/exam/**, AnalysisSummary.tsx, EvidenceInspector.tsx, ClinicalSources.tsx, ModelCard.tsx (otro slot trabaja el visor; después se integran).
Objetivo: el RECORRIDO completo de la sección "Recorrido" de la spec, sin librería de rutas.
Entregables:
 1) web/src/journey/useAnalysisFlow.ts: hook con la máquina de estados home | intake | validating | analyzing | result | error. Id de petición incremental + AbortController: una respuesta de un caso anterior NUNCA sobrescribe el activo (UX-05); cancelar espera aborta el fetch y vuelve a validating; reintentar relanza. Usa loadCase/fetchCase existentes de web/src/api/client.ts sin cambiar su firma.
    Fallo de API: estado `error` con mensaje real, botón "Reintentar", "Volver a casos" y un secundario "Ver datos de ejemplo" que carga la fixture rotulada "Datos de ejemplo: la API no respondió" (conserva el banner actual; sin resultado de modelo inventado).
 2) Ruteo por location.hash: `#/` home, `#/nuevo` intake, `#/caso/<id>` análisis+resultado (deep link válido solo para ALLOWED_CASE_IDS; otro id → intake con error claro). Atrás/adelante del navegador funcionan.
 3) Pantallas (archivos separados <300 líneas): Home.tsx (propósito en 1–2 líneas, CTA "Nuevo análisis" primario sólido, "Explorar casos de demostración" secundario delineado, aviso "Solo investigación; no es diagnóstico." con tamaño legible, fondo estático CSS/SVG muy ligero, SIN animación obligatoria),
    NewAnalysis.tsx (modalidades desde exam/registry: ECG "Disponible"; el resto "Expansión prevista", deshabilitadas y sin simular; lista de los 3 casos públicos con etiqueta, registro de origen y Hz si están en FIXTURES; NO input de archivos), Validation.tsx (id, modalidad, derivación, Hz, unidad mV, duración, atribución, aviso sin datos personales, botón "Analizar examen"), Processing.tsx (indicador INDETERMINADO con role="status", texto honesto, "Cancelar espera"; sin porcentajes ni etapas inventadas), Finish dentro del workspace: botones "Nuevo análisis" y "Volver a casos".
 4) App.tsx: topbar compacta (marca como enlace a home, "Nuevo análisis"); en `result` renderiza EXACTAMENTE el workspace actual (AnalysisSummary + ExamRenderer + inspector) sin rediseñarlo; al terminar el análisis mover el foco al <h1> del resultado (tabIndex=-1). Mantener el selector de casos (CaseHeader) en el workspace; cambiar de caso relanza el análisis con protección contra obsoletos.
 5) Estilos en journey.css con los tokens de web/src/styles/tokens.css (sin colores literales nuevos). Botones: primario sólido, secundario delineado, foco visible. Transiciones 150–220 ms con `@media (prefers-reduced-motion: reduce)` que las anula. Móvil 390 px sin desborde horizontal.
 6) Vitest: la lógica del hook/ruteo como funciones puras (parseo del hash, transiciones, descarte de respuesta obsoleta). E2E (actualizá el archivo existente, no borres cobertura): helper para abrir un caso por `#/caso/<id>`; los tests actuales deben seguir validando lo mismo; agregá pruebas: home→nuevo análisis→elegir caso→validación→resultado; cambiar de caso durante la petición no deja el resultado anterior (usar page.route con retraso); API caída muestra error con Reintentar y que "Ver datos de ejemplo" rotula la fixture; Cancelar espera; atrás del navegador; teclado (Tab/Enter) recorre el flujo; con reducedMotion no hay animaciones; sin desborde a 390 px; capturas docs/audit/ui-focus-{home,intake,result}-1366.png y ui-focus-home-390.png.
Validación (salida real): cd web ; pnpm install --frozen-lockfile ; pnpm typecheck ; pnpm test ; pnpm build ; pnpm e2e. Reportá bundle y wc -l de cada archivo tocado. Verificá que no queden procesos tuyos vivos (api 9000 / vite 5173).
