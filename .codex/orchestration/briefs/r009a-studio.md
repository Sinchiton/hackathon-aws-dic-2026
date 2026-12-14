model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r009a-studio
Rama: feature/r009a-studio
Tipo: feature

Reglas compartidas (ruta absoluta, léelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\specs\MVP.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\ecg-evidence-contracts\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md

Crates ya mergeados que podés LEER (no editar fuera de tu alcance): core, exam-ecg, model, evidence, train, aws-adapter, api.
No dupliques tipos que ya existen. Tope 300 líneas por archivo; partí en módulos.
No tocar: aws-emulator-main/, Cargo.toml raíz, Cargo.lock, archivos fuera del alcance, ramas ajenas.
Nota de sandbox: si cargo choca con el target compartido por permisos, pedí permiso para el MISMO comando; no cambies CARGO_TARGET_DIR.
Salida esperada: archivos modificados con wc -l, validaciones con salida real, BLOCKED si algo no se pudo, riesgos y supuestos.
Regla: no hagas git add/commit/merge/rebase. No afirmes éxito sin pegar la salida real. Constantes y umbrales: "valor de ingeniería, no clínico".

Hito: H3. Sin red salvo `pnpm install --frozen-lockfile`; SIN dependencias nuevas (SVG propio, sin librerías de gráficos).
Leé primero docs/design/UI_STUDIO.md (la spec manda) y web/src/types.ts. Alcance ÚNICO: web/** y docs/audit/ui-studio-*.png.
Objetivo (parte A de 2): tokens + layout + resultado + visor ECG. NO toques inspector de evidencias, fuentes ni ficha del modelo más allá de lo mínimo para que sigan compilando y funcionando (la parte B los rehace).
Entregables:
 1) Estilos legibles y partidos: web/src/styles/tokens.css (paleta EXACTA: background #0B111B, surface #142131, border #304358, primary #78DBC5, warning #F0BD75, error #E58A8A, information #8FBFE8, foreground #EEF4FA, muted #AABBCD; más --space-*, --radius-*, --font-*), layout.css, components.css. Ningún color literal fuera de tokens.css. Formato normal (un selector/regla por línea), <=120 columnas, <300 líneas por archivo. Reemplazá el styles.css denso. Oscuro por defecto; tokens listos para un tema claro (no lo implementes).
 2) AppShell: header compacto (marca, selector de caso con etiquetas en español, estado "API"/"Datos de ejemplo") y grilla de escritorio >=1280px: columna principal (resumen + visor) y columna lateral 380px para lo que ya existe (evidencia, ficha) con scroll propio; <900px una columna SIN desborde horizontal. Foco visible en todo elemento interactivo; skip-link "Saltar al contenido".
 2b) Banner de fallback "Datos de ejemplo: la API no respondió" visible mientras source==='fixture' (no ocultable).
 3) AnalysisSummary (reemplaza/rehace RecommendationCard) con 6 estados exactos de la spec: Señalado (REVIEW), No señalado (ROUTINE_REVIEW), Indeterminado, Abstención (abstain_reason o REACQUIRE_FOR_REVIEW), Error (fallback por API caída), Cargando. Cada estado con ícono + texto (no solo color) y la "siguiente acción" de la spec. El puntaje se rotula "puntaje del modelo (no calibrado)", sin % ni "confianza"; en abstención NO se muestra puntaje. Incluí "No detectado no equivale a sano." cuando no hay señalamiento. Estado Cargando: mientras loadCase está pendiente (agregá estado loading en App).
 4) ExamRenderer + registro (web/src/exam/registry.ts): elige el renderer por exam.modality.name; ECG funcional; 'imagen', 'tabla' y 'texto' listados como "Modalidad futura" sin simular nada. Mostrá el aviso solo si se elige una modalidad no implementada (agregá un test de registro).
 5) EcgViewer (web/src/exam/EcgViewer.tsx y archivos auxiliares <300 líneas): SVG propio. Usa las muestras reales y exam.modality.sampling_hz; eje X en segundos, eje Y en mV (la señal viene en mV, ganancia WFDB 1000/mV). Zoom temporal (rueda del mouse, botones +/-, teclas + y -), paneo (arrastre y flechas izquierda/derecha), reset (botón y tecla 0), cursor/crosshair con lectura de tiempo y amplitud reales, capas activables con checkboxes etiquetados (Picos R · Intervalos RR · Ventana de evidencia). Picos R = observaciones code 'r_peak' (value = índice de muestra); intervalos = observaciones 'rr_interval' con locator signal (start_sample..end_sample). Ventana de evidencia = el locator de la evidencia seleccionada, rotulada "Intervalo usado en la medición" (NO "zona anómala"). Submuestreo min/max por ventana visible (conserva extremos; nunca más de ~2*ancho_px puntos). NO inventes regiones de calidad ni amplitudes. role="img" con aria-label y un resumen textual (duración, frecuencia, nº de picos R). Los controles deben ser operables por teclado.
 6) Todo local: zoom/paneo/capas/selección NO hacen peticiones. Mantené el flujo existente de selección de evidencia (botón "Ubicar") moviendo la vista del visor a esa ventana (con margen) usando locators reales.
 7) Tests: adaptá Vitest existentes y agregá tests para (a) mapeo de estados del resultado, (b) submuestreo min/max conserva extremos, (c) conversión muestra<->tiempo/zoom/paneo con límites, (d) registro de renderers. Actualizá web/e2e/vitalgraph.spec.ts: los 3 casos, abstención sin puntaje, selección mueve la ventana del visor, zoom y reset, fallback visible con API caída (el estado "API" aparece en modo real), y CONTAR peticiones de red con page.on('request'): una por cambio de caso y CERO por zoom/paneo/capas/selección. Capturas a 1366x768, 1920x1080 y 390x844 en docs/audit/ui-studio-<ancho>.png (case-irregular) y verificá scrollWidth<=clientWidth en las tres.
Validación (salida real): cd web ; pnpm install --frozen-lockfile ; pnpm typecheck ; pnpm test ; pnpm build ; pnpm e2e. Reportá el tamaño del bundle (dist) antes/después si lo podés comparar. Verificá que no queden procesos tuyos vivos.
