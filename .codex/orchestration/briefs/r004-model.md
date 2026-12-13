model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r004-model
Rama: feature/r004-model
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
Deuda técnica de model/train (ver TASK_BOARD, sección Deuda generada). (a) ModelArtifact gana decision_threshold: f64 en [0,1], incluido en el checksum, schema_version a '1.1', carga de artefactos '1.0' sin threshold con default 0.5 documentado; verify rechaza fuera de rango/NaN. (b) Rendimiento: ModelArtifact::predict ya NO debe re-verificar el checksum en cada llamada; ofrecé un tipo/constructor verificado (p.ej. VerifiedModel o predict_verified) y que from_json/load_verified verifique una sola vez; mantené la API existente compatible o migrá train/evidence-lectores dentro de tu alcance. select_threshold en train debe ser O(n log n) (ordenar scores y barrer) sin llamar predict n^2 veces. (c) Métricas indefinidas: en SetMetrics, sensitivity/specificity/precision/f1 pasan a Option<f64> (null en JSON) cuando el denominador es 0, con tests; (d) split estratificado por clase manteniendo grupos juntos (cada conjunto debe tener ambas clases si el dataset lo permite; si no, error claro o aviso en metrics). train escribe decision_threshold en model.json (el umbral elegido en valid). Actualizá tests existentes y agregá los nuevos (checksum cubre threshold, compat 1.0, métrica null, split con ambas clases, rendimiento no cuadrático con un dataset sintético grande). NO toques crates/evidence: el orquestador lo ajusta al integrar; si tu cambio rompe su compilación, dejalo documentado en BLOCKED/riesgos con el error exacto.

Alcance (único conjunto de archivos que podés tocar):
crates/model/** y crates/train/** (incluidos sus Cargo.toml)
NOTA: crates/evidence depende de model; no lo edites (verificá que `cargo check -p vitalgraph-evidence` y reportá si se rompe).

Antes de crear algo: buscá su nombre y alias en TODO el árbol. Si ya existe, reportalo.

No tocar: aws-emulator-main/, Cargo.toml raíz, Cargo.lock, archivos fuera del alcance, ramas ajenas.

Nota de sandbox: si cargo test choca con el target compartido por permisos, pedí permiso para
correr el MISMO comando; no cambies CARGO_TARGET_DIR.

Salida esperada: archivos modificados con wc -l (tope 300 líneas por archivo; partí en módulos),
evidencia, validaciones con salida real, BLOCKED si algo no se pudo, riesgos y supuestos.

Validación mínima:
cargo fmt -p vitalgraph-model -- --check ; cargo clippy -p vitalgraph-model --all-targets -- -D warnings ; cargo test -p vitalgraph-model ; cargo fmt -p vitalgraph-train -- --check ; cargo clippy -p vitalgraph-train --all-targets -- -D warnings ; cargo test -p vitalgraph-train

Regla: no hagas git add ni git commit, ni merge ni rebase. No afirmes éxito sin pegar la salida real.
