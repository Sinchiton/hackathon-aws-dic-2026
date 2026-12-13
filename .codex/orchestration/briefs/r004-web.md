model: gpt-5.6-luna
reasoning_effort: medium

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r004-web
Rama: feature/r004-web
Tipo: feature

Reglas compartidas (ruta absoluta, léelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\specs\MVP.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\ecg-evidence-contracts\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\TASK_BOARD.md  (sección Deuda generada: contexto de lo pendiente)

Crates y web ya mergeados que podés LEER (no editar fuera de tu alcance): core, exam-ecg, model, evidence, train, exam-lab, web.
Leé su API pública antes de escribir nada. No dupliques tipos que ya existen.

Hito actual: H2/H3. Sin AWS real, sin red, sin descargas.

Objetivo:
Conectar web/ al backend real. Cliente tipado (src/api/) con fetch hacia VITE_API_BASE_URL (leer de import.meta.env; documentar en el README de web y NO commitear .env), tipos TS que espejen los contratos de crates/core (Locator unión etiquetada con kind, EvidenceItem con direction support/against/uncertain, Recommendation con action REVIEW/ROUTINE_REVIEW/REACQUIRE_FOR_REVIEW/INDETERMINATE, abstain_reason). Selector de casos con la lista de IDs permitidos; al elegir, GET /cases/{id}; visor ECG que marca los Locator::Signal reales (start_sample/end_sample, sampling_hz) sobre el trazado; panel de evidencia a favor / en contra / incierta con fuentes, limitaciones y contribuciones; banner de abstención con la razón; recomendación sin lenguaje de diagnóstico ni tratamiento y con el disclaimer del backend; estados de carga y error accesibles (aria, contraste). Si la API no responde, caer a las fixtures sintéticas existentes mostrando un aviso claro de 'datos de ejemplo'. NUNCA claves ni secretos en el bundle. Vitest: cliente (éxito, 404, error de red -> fallback), parseo de Locator y agrupación de evidencia. Mantener cada archivo <=300 líneas (styles.css no minificado).

Alcance (único conjunto de archivos que podés tocar):
web/** (incluye package.json si hace falta una dependencia de test ya presente; NO agregues paquetes nuevos sin reportarlo como BLOCKED)

Antes de crear algo: buscá su nombre y alias en TODO el árbol. Si ya existe, reportalo.

No tocar: aws-emulator-main/, Cargo.toml raíz, Cargo.lock, archivos fuera del alcance, ramas ajenas.

Nota de sandbox: si cargo test choca con el target compartido por permisos, pedí permiso para
correr el MISMO comando; no cambies CARGO_TARGET_DIR.

Salida esperada: archivos modificados con wc -l (tope 300 líneas por archivo; partí en módulos),
evidencia, validaciones con salida real, BLOCKED si algo no se pudo, riesgos y supuestos.

Validación mínima:
cd web && pnpm install && pnpm typecheck && pnpm test

Regla: no hagas git add ni git commit, ni merge ni rebase. No afirmes éxito sin pegar la salida real.
