model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r011b-focus
Rama: feature/r011b-focus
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

Leé primero docs/design/UI_FOCUS.md (sección Focus Viewer y Aviso de latidos), docs/audit/R_PEAK_AUDIT.md, web/src/exam/EcgViewer.tsx, web/src/exam/viewport.ts y web/src/styles/viewer.css.
ALCANCE ÚNICO (solo estos): web/src/exam/** , web/src/styles/viewer.css y web/src/styles/focus.css (nuevo; importarlo desde web/src/styles.css). NO toques App.tsx, e2e ni otros componentes (otro slot trabaja el recorrido; el e2e lo integro yo).
Objetivo: el FOCUS VIEWER (vista general + ventana de foco + detalle) conservando TODO lo que ya funciona del visor actual (zoom con rueda no pasiva, botones, teclas + − 0 ← →, paneo por arrastre, reset, cursor con t y mV, capas picos R / intervalos RR / ventana de evidencia, selección que ubica el intervalo, clipPath, aria-label del SVG).
Entregables:
 1) viewport.ts: añadí `envelope(signal, buckets): {min:number;max:number}[]` (min/max por cubo sobre las muestras originales, determinista, conserva picos) y `resizeRange(range, edge:'start'|'end', sample, length, minWidth)`; con Vitest (extremos preservados, un pico de 1 muestra sobrevive, rangos límite, señal vacía).
 2) exam/FocusOverview.tsx (SVG): registro completo como envolvente atenuada (opacity 0,35–0,45 vía clase/token), rectángulo de ventana = rango activo del detalle. Interacción: arrastrar el rectángulo = paneo, arrastrar sus bordes = redimensionar (zoom), clic fuera = centrar la ventana allí, teclado en el rectángulo (role="slider", tabIndex=0, aria-valuetext "desde X s hasta Y s"; ←/→ mueve, +/− cambia el ancho, Inicio/Fin). Etiquetas con segundos reales. Una sola fuente de verdad: el `range` del visor (el detalle y la vista general se sincronizan; mover uno mueve el otro). Las interacciones usan requestAnimationFrame para no re-renderizar de más; ninguna llama a la API.
 3) EcgViewer.tsx: refactor para quedar <300 líneas (extraé un hook exam/useViewport.ts y subcomponentes). Layout: vista general arriba (alta ~56–72 px), detalle debajo. Rótulos "Vista general" y "Detalle" (la reducción es solo visual; las mediciones usan las muestras originales: dilo en un título/aria, no en prosa larga). Texto de ayuda de teclas conciso.
    Seleccionar evidencia con locator de señal mueve la ventana (como hoy). Evidencia SIN locator de señal: nota "Medida global: no tiene un intervalo único" y NO dibujar ninguna región. Mantené `data-testid`/roles/nombres accesibles que usa web/e2e/vitalgraph.spec.ts (los tests existentes deben seguir pasando sin editarlos).
 4) exam/beatQuality.ts (pura): `beatQuality(peaks:number[], totalSamples:number, samplingHz:number)` → {density, lastPeakShare, warn:boolean, reasons:string[]}. Aviso si densidad < 0,3 picos/s o si TODOS los picos caen en el último 20 % del registro (umbrales de ingeniería, no clínicos, constantes con nombre y comentario). Mostralo en el visor como nota "Pocos latidos detectados: el puntaje puede no ser representativo." con texto en el pie y detalle de las razones; NO cambia predicción ni abstención. Vitest: caso A03081 real (picos 5118,5303,5462; 5634 muestras; 300 Hz → warn por ambas razones), un registro regular con ~20 picos (sin aviso), 0 y 1 picos, señal vacía.
 5) Rendimiento: memoizá envolvente y submuestreo por caso/ancho; sin re-render del workspace al arrastrar (estado local al visor); sin dependencias nuevas. Medí y reportá con Playwright o con un script de Vitest el tiempo de 20 arrastres/zooms seguidos sobre 5.634 y sobre ~18.000 muestras (si no podés medir, decilo).
 6) Estilos con tokens (sin colores literales nuevos); foco visible; `prefers-reduced-motion` anula transiciones; sin desborde horizontal a 390 px; contraste ≥ 4,5:1 texto / 3:1 UI (corré node scripts/contrast.mjs si agregás colores).
Validación (salida real): cd web ; pnpm install --frozen-lockfile ; pnpm typecheck ; pnpm test ; pnpm build ; pnpm e2e (los 7 existentes deben pasar sin cambios). Reportá bundle y wc -l de cada archivo tocado. Verificá que no queden procesos tuyos vivos (api 9000 / vite 5173).
