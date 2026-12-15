model: gpt-5.6-luna
reasoning_effort: medium

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r022b-journey
Rama: feature/r022b-journey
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

OBJETIVO: Inicio, Nuevo análisis, Validación, Procesamiento y Error con composición Clinical Light, distinta por ruta.

ALCANCE ÚNICO: web/src/journey/** (Home, NewAnalysis, Validation, Processing, ErrorState, Finish y componentes nuevos de journey), web/src/styles/journey.css (podés crear web/src/styles/journey-*.css y agregarles su @import SOLO en un comentario al final de tu reporte; yo edito styles.css), web/src/fixtures.ts, web/src/api/upload.ts solo si hace falta para un mensaje (preferible no), y los tests de esos archivos. NO toques App.tsx, components/AppShell.tsx, tokens.css, layout.css, shell.css, exam/, copilot/, ResultWorkspace/Inspector*, crates/, infra/.
Los .journey-content/.journey-page actuales envuelven todo en una caja gigante: reemplazalo por composiciones propias por ruta (ancho útil, sin tarjetas que envuelvan pantallas enteras).

1) Home: fondo claro, hero minimalista: marca, titular breve, 1–2 líneas que expliquen el producto (copiloto de evidencia sobre exámenes; hoy ECG), botón primario "Nuevo análisis" y secundario "Explorar casos de demostración". Gráfico ligero a la derecha (SVG de un trazo de ECG en un panel con borde, responsive, apilado en móvil, SIN curvas cruzando texto ni botones, sin 3D, sin carga falsa). Quitá .home-backdrop (hoy se sale 20 px del viewport). Una fila de capacidades que comunique plataforma multimodal: ECG disponible; Laboratorio, Radiología y Documentos "Próximamente" (una sola vez). Aviso "Solo investigación; no es diagnóstico".
2) Nuevo análisis: (a) selector de modalidad primero: ECG activo en teal con icono simple (SVG inline) y descripción; Laboratorio/Radiología/Documentos atenuados con un único "Próximamente" (no repetir "No disponible" en cada tarjeta); (b) debajo, DOS columnas (1 en <900 px): A "Cargar un examen permitido": dropzone compacta + selección de archivo + los 5 ejemplos públicos como lista compacta DENTRO de la misma tarjeta (nombre, id, clase de referencia, botón "Cargar ejemplo", enlaces .hea/.mat) que sigue pasando por inspectUploadPair existente; si capabilities.upload==='off' mostrar un estado compacto (una línea + ejemplos solo como descarga), sin ocupar media pantalla; B "Caso de demostración": tabla/lista compacta con columnas nombre, id, tipo de examen, fuente, y botón "Analizar" por fila (en <700 px cada fila se apila sin desbordar). La carga NUNCA va después de cinco tarjetas grandes. Props públicas de NewAnalysis sin cambios.
3) BUG a corregir: web/src/fixtures.ts línea ~44 pone reference_class: 'ODC-By 1.0 (atribución obligatoria)', o sea una licencia en el campo de clase, y NewAnalysis la muestra como "Clase de referencia". Verificá los valores reales en E:\PROYECTOS\PORTAFOLIO\HackathonAws\data\cases\*.json (campos reference_class, attribution) y en E:\PROYECTOS\PORTAFOLIO\HackathonAws\crates\evidence\src\catalog.rs. Regla: "etiqueta del dataset (solo referencia, no la usa el modelo)" y "licencia/atribución" son campos distintos y se muestran por separado; la atribución ODC-By se muestra UNA vez, centralizada, en el encabezado de la sección (no repetida por fila). Si un caso de fixture no tiene clase real, no muestres clase.
4) Validación: pantalla compacta: archivo o caso, modalidad, formato, solo metadatos realmente conocidos (los desconocidos se informan como "se informan al recibir el análisis", nunca como verificados), estado, botones "Analizar examen" y "Volver". Procesamiento: estados reales con skeleton liviano, sin porcentajes ni retardos inventados; botón cancelar. Error: mensaje claro, reintentar, volver a casos, ver ejemplo (comportamiento actual) en una tarjeta compacta.
5) Mantené las transiciones existentes (.view-enter es de layout.css) y respetá prefers-reduced-motion; foco/teclado intactos; títulos h1 por pantalla.
