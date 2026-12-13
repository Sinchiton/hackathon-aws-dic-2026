model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r001-core
Rama: feature/r001-core
Tipo: feature

Reglas compartidas (ruta absoluta, léelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\specs\MVP.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\ecg-evidence-contracts\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md

Hito actual: H1 (ver hackathon-hitos). No implementes nada de un hito posterior.

Objetivo:
Crate vitalgraph-core (SIN dependencias de AWS ni de ECG): tipos Exam, Observation, Locator (unión etiquetada con serde tag: signal, table, image, text, time_window), Prediction, EvidenceItem (direction: support/against/uncertain), Source, Recommendation (action: REVIEW, ROUTINE_REVIEW, REACQUIRE_FOR_REVIEW, INDETERMINATE) tal como en specs/MVP.md, con serde. Reglas de abstención (ruido, variables faltantes, fuera de dominio, error) que devuelvan un abstain_reason, y validación de que todo evidence_id/source_id referenciado exista. Módulos pequeños (mod por tipo, lib.rs solo reexporta). Tests: round-trip serde de cada tipo (incluida cada variante de Locator), abstención y validación de IDs.

Alcance (único conjunto de archivos que podés tocar):
crates/core/** (incluido su Cargo.toml)

Antes de crear algo: buscá su nombre y alias en TODO el árbol. Si ya existe, reportalo.

No tocar: aws-emulator-main/, Cargo.toml raíz, Cargo.lock, otros crates, ramas ajenas.

Salida esperada: archivos modificados con wc -l (tope 300 líneas por archivo), evidencia,
validaciones con salida real, BLOCKED si algo no se pudo, riesgos y supuestos.

Validación mínima:
cargo fmt -p vitalgraph-core -- --check ; cargo clippy -p vitalgraph-core --all-targets -- -D warnings ; cargo test -p vitalgraph-core

Regla: no hagas git add ni git commit, ni merge ni rebase. No afirmes éxito sin pegar la salida real.
