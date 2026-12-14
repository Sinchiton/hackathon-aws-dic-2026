model: gpt-5.6-luna
reasoning_effort: medium

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r021a-foundation
Rama: feature/r021a-foundation
Tipo: feature

Reglas compartidas (rutas absolutas, leelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\vitalgraph-frontend\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md

Objetivo: fundación visual sobria de la web (paleta, tipografía, movimiento). SOLO tokens y base; los componentes los rediseñan otros slots.

ALCANCE ÚNICO: web/src/styles/tokens.css, web/src/styles/layout.css (solo reglas globales/tipografía base y wrapper de vista), web/src/styles.css, web/index.html, web/vite.config.ts, web/src/App.tsx, web/src/main.tsx, web/scripts/contrast.mjs, web/package.json (NO pnpm-lock a mano: el orquestador corre pnpm). NO toques otros .css ni componentes.

1) Paleta (reemplaza los tokens en tokens.css, MANTENIENDO los nombres actuales --color-background, --color-surface, --color-border, --color-primary, --color-warning, --color-error, --color-information, --color-foreground, --color-muted para no romper el resto; podés agregar --color-surface-raised, --color-primary-soft, --color-against-fill, --color-trace):
   fondo #191516 (Coffee Bean); superficie/borde derivados más claros del mismo matiz cálido; foreground #C9DAEA (Pale Sky); muted atenuado de Pale Sky; primario #00B295 (Seaweed); "en contra" relleno #AB2346 (Cherry Rose) con un --color-error claro (tinte) para TEXTO; --color-trace #03F7EB solo para traza del ECG y tramo seleccionado (no como color de UI general). Tema oscuro sobrio, nada neón en la UI.
   Actualizá web/scripts/contrast.mjs para validar los pares reales (texto/fondo, texto/superficie, primario sobre fondo, error claro sobre fondo, trace sobre fondo) con WCAG AA (4.5 texto, 3 gráficos/UI) y pegá su salida. Si un par falla, ajustá el tinte, no la regla.
2) Tipografía: auto-hospedada, SIN CDN (CSP default-src 'self'). Agregá a web/package.json dependencies: @fontsource/cormorant-garamond, @fontsource/aleo, @fontsource/ibm-plex-sans (versiones sin ^ si podés; el orquestador instala). Importalos en main.tsx con solo los pesos/subsets latinos necesarios (400/600 y 400/500/600; subset latin y latin-ext solo si hace falta para español). Tokens: --font-display = Cormorant Garamond (títulos h1-h3, brand), --font-body = Aleo (texto general/UI), --font-data = IBM Plex Sans (mediciones, tablas, chat, respuestas), --font-mono sin cambios. Aplicá en la base (body y h1-h3). Cormorant es fina: usá peso 600 y tamaños algo mayores en títulos.
3) vite.config.ts: build.assetsInlineLimit: 0 (los woff2 NO pueden inlinearse como data: por la CSP). Dejá el resto igual.
4) Movimiento: tokens --motion-fast: 140ms; --motion-base: 240ms; --ease-out: cubic-bezier(.2,.8,.2,1). Clases globales .view-enter (fade + translateY(8px)→0) y utilidades reutilizables .fade-in y .panel-swap (crossfade corto) en layout.css. @media (prefers-reduced-motion: reduce) debe anularlas todas.
5) App.tsx: transición entre pantallas del recorrido (home/intake/validating/analyzing/error/result): envolvé el contenido de <main> en un contenedor con key=flow.state que aplique .view-enter; si existe document.startViewTransition úsalo al cambiar de estado (con feature-detect y tipos seguros, sin `any`), si no, el fallback CSS. No cambies la lógica del flujo ni las props de los componentes. Mantené el foco al h1 del resultado como hoy.
6) Tema: sacá `color-scheme` claro/oscuro contradictorio: el tema es oscuro fijo.

Validación (pegá salida real): `pnpm typecheck` y `pnpm test` en E:\...\worktrees-hackathonaws\r021a-foundation\web (si no hay node_modules, avisá BLOCKED: el orquestador instala; NO uses npm ni red); `node scripts/contrast.mjs`; `wc -l` de cada archivo tocado (tope 300). No hagas `vite build`.
No hagas git add/commit/merge/rebase. No afirmes éxito sin salida real. Todo UTF-8, español.
