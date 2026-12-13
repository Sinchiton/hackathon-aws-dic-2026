model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r004-api
Rama: feature/r004-api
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
Crates vitalgraph-api y vitalgraph-aws-adapter. API Lambda con lambda_http (ya declarado) + tokio. Rutas: GET /health y GET /cases/{id}. SOLO IDs de una allowlist cerrada (casos reservados); cualquier otro ID -> 404 sin pistas; método distinto -> 405; sin uploads ni body. Respuesta JSON con el contrato de vitalgraph-core (Exam, Observation con Locator, Prediction, EvidenceItem, Source, Recommendation, abstain_reason) más la narración del Narrator inyectado (TemplateNarrator de vitalgraph-evidence) y un campo disclaimer 'Solo investigación; no es diagnóstico'. Arquitectura: en aws-adapter definí traits CaseRepository (devuelve señal + fs_hz + id) y ObjectStore (get bytes por clave) con implementaciones LOCALES (en memoria y filesystem); NO implementes S3 real (se agrega al final). Casos de ejemplo: generalos en código con señales sintéticas determinísticas (regular, irregular, ruidosa) rotuladas 'synthetic_fixture' en provenance; un artefacto de modelo sintético etiquetado como tal cargado vía ModelArtifact. El handler orquesta: repositorio -> EvidenceEngine::analyze -> Narrator -> JSON. Seguridad (security-baseline): validar id con patrón estricto y longitud máxima, CORS con origen configurable por env (default cerrado), cabeceras de seguridad básicas, errores genéricos sin detalles internos ni stack, tracing SIN señales/prompts/features en logs, concurrencia/timeout razonables. main.rs: arranca con lambda_http::run; además un modo local de pruebas (feature o bin auxiliar o test de handler) para correr sin AWS. Tests: ID válido (respuesta completa y coherente), ID inválido/desconocido, método no permitido, caso ruidoso -> abstención con recomendación REACQUIRE_FOR_REVIEW, y que la respuesta no contenga la señal cruda salvo lo que el contrato defina.

Alcance (único conjunto de archivos que podés tocar):
crates/api/** y crates/aws-adapter/** (incluidos sus Cargo.toml; dependencias ya declaradas; si falta alguna, BLOCKED)

Antes de crear algo: buscá su nombre y alias en TODO el árbol. Si ya existe, reportalo.

No tocar: aws-emulator-main/, Cargo.toml raíz, Cargo.lock, archivos fuera del alcance, ramas ajenas.

Nota de sandbox: si cargo test choca con el target compartido por permisos, pedí permiso para
correr el MISMO comando; no cambies CARGO_TARGET_DIR.

Salida esperada: archivos modificados con wc -l (tope 300 líneas por archivo; partí en módulos),
evidencia, validaciones con salida real, BLOCKED si algo no se pudo, riesgos y supuestos.

Validación mínima:
cargo fmt -p vitalgraph-aws-adapter -- --check ; cargo clippy -p vitalgraph-aws-adapter --all-targets -- -D warnings ; cargo test -p vitalgraph-aws-adapter ; cargo fmt -p vitalgraph-api -- --check ; cargo clippy -p vitalgraph-api --all-targets -- -D warnings ; cargo test -p vitalgraph-api

Regla: no hagas git add ni git commit, ni merge ni rebase. No afirmes éxito sin pegar la salida real.
