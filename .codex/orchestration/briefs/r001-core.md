model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r001-core
Rama: feature/r001-core
Tipo: feature

Reglas compartidas (ruta absoluta, léelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\ecg-evidence-contracts\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\secrets-env\SKILL.md

Hito actual: H0/H1 (ver hackathon-hitos). No implementes nada de un hito posterior.

Objetivo:
Crate Rust crates/core (SIN dependencias de AWS ni de ECG): tipos Exam, Observation, Locator (unión etiquetada), Prediction, EvidenceItem, Source, Recommendation de specs/MVP.md con serde; reglas de abstención (ruido, variables faltantes, fuera de dominio, error); validación de IDs de evidencia. Tests unitarios, incluida la serialización de Locator. BLOQUEADO hasta que el orquestador cree el workspace Rust (Cargo.toml raíz) y rustup esté instalado: no lanzar antes.

Alcance (único conjunto de archivos que podés tocar):
crates/core/** (módulos pequeños; mod.rs solo reexporta)

Antes de crear algo: buscá su nombre y alias en TODO el árbol. Si ya existe, reportalo.

No tocar: aws-emulator-main/, ramas y cambios ajenos, archivos fuera del alcance.

Salida esperada: archivos modificados con wc -l, evidencia, validaciones con salida real,
BLOCKED si algo no se pudo, riesgos.

Validación mínima:
cargo check -p vitalgraph-core && cargo test -p vitalgraph-core --locked

Regla: no hagas git add ni git commit, ni merge ni rebase. No afirmes éxito sin pegar la salida real.
