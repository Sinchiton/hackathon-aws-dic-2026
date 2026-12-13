model: gpt-5.6-luna
reasoning_effort: medium

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r006-web
Rama: feature/r006-web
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

Hito: H3. Sin red salvo `pnpm install --frozen-lockfile` (lockfile ya existe; no agregues dependencias).
Contexto: la API devuelve ahora casos REALES (Challenge 2017, 300 Hz, hasta ~9000 muestras) con campos nuevos `attribution`, `source_record`, `reference_class` (pueden ser null en fixtures). IDs fijos: case-regular, case-irregular, case-noisy (ya alineados).
Objetivo (solo web/**):
1) Partir `src/App.tsx` (líneas larguísimas) en componentes legibles: SignalChart, CaseHeader/selector, AbstentionBanner, RecommendationCard, Footer, etc., en archivos < 300 líneas con formato normal (prettier-like, líneas <= 120 col). Sin cambiar el comportamiento ni romper tests.
2) El visor debe manejar 9000 muestras a 300 Hz: submuestreo para dibujar (p. ej. min/max por columna de píxel) sin perder los marcadores de Locator::Signal (índices de muestra originales) y con eje en segundos.
3) Mostrar atribución ODC-B de la fuente (texto de `attribution`, `source_record`) en un pie visible, y `reference_class` como "Etiqueta del dataset (solo referencia, no la usa el modelo)" cuando exista. Mantener el fallback "Datos de ejemplo" con fixtures.
4) Panel "Ficha del modelo" estático (componente + constantes en un archivo) con las cifras REALES de docs/audit/METRICS.md (AUC test 0,893; sensibilidad 0,817; especificidad 0,829; precisión 0,335; cobertura 80,4 %; split por registro sin ID de paciente; test oficial privado) y el aviso "Solo investigación; no es diagnóstico". Leé METRICS.md; no inventes cifras.
5) Tests Vitest de los componentes nuevos (atribución, abstención, submuestreo conserva extremos y marcadores). `pnpm typecheck && pnpm test && pnpm build` deben pasar (build real a dist/, que está ignorado por git).
Alcance (único conjunto de archivos que podés tocar): web/** (sin tocar pnpm-lock.yaml ni package.json salvo scripts si hiciera falta).
Validación mínima (salida real): cd web ; pnpm install --frozen-lockfile ; pnpm typecheck ; pnpm test ; pnpm build.
