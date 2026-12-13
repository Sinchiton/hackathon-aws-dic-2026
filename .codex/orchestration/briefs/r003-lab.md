model: gpt-5.6-luna
reasoning_effort: medium

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r003-lab
Rama: feature/r003-lab
Tipo: feature

Reglas compartidas (ruta absoluta, léelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\specs\MVP.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\ecg-evidence-contracts\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md

Crates ya mergeados que podés LEER y usar (no editar): crates/core, crates/exam-ecg, crates/model.
Leé su API pública (lib.rs) antes de escribir nada. No dupliques tipos que ya existen.

Hito actual: H1/H2 (ver hackathon-hitos). Sin AWS, sin red, sin descargas.

Objetivo:
Crate vitalgraph-exam-lab: adaptador de laboratorio SINTÉTICO para demostrar la extensibilidad del contrato (requisito P0: prueba de contrato, NO predicción médica). Un adaptador con las operaciones validate / normalize / features / locate sobre una tabla (filas de analitos ficticios: id, código, valor, unidad, rango de referencia ficticio). Produce core::Exam (kind lab, provenance 'synthetic'), core::Observation (code, value, unit, reference_range, quality) con core::Locator::Table{row,field} y EvidenceItem enlazado a la observación (direction Uncertain o según salga del rango ficticio, method 'range_check', limitations: 'rango ficticio, sin significado clínico'). Normalización de unidades simple y explícita (rechazar unidad desconocida; no inventar conversiones). Validación de entradas ruidosas, faltantes y límites. Debe poder pasar por core::validate_references. Un test de contrato que arme Exam+Observations+Evidence y verifique serialización serde, locators y referencias. Sin ML, sin AWS, sin datos reales; todo marcado sintético.

Alcance (único conjunto de archivos que podés tocar):
crates/exam-lab/** (incluido su Cargo.toml; sus dependencias ya están declaradas)

Antes de crear algo: buscá su nombre y alias en TODO el árbol. Si ya existe, reportalo.

No tocar: aws-emulator-main/, Cargo.toml raíz, Cargo.lock, otros crates, ramas ajenas.

Nota de sandbox: si cargo test choca con el target compartido por permisos, pedí permiso para
correr el MISMO comando; no cambies CARGO_TARGET_DIR.

Salida esperada: archivos modificados con wc -l (tope 300 líneas por archivo; partí en módulos),
evidencia, validaciones con salida real, BLOCKED si algo no se pudo, riesgos y supuestos.

Validación mínima:
cargo fmt -p vitalgraph-exam-lab -- --check ; cargo clippy -p vitalgraph-exam-lab --all-targets -- -D warnings ; cargo test -p vitalgraph-exam-lab

Regla: no hagas git add ni git commit, ni merge ni rebase. No afirmes éxito sin pegar la salida real.
