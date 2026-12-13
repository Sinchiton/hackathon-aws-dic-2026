model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r002-model
Rama: feature/r002-model
Tipo: feature

Reglas compartidas (ruta absoluta, léelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\specs\MVP.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\ecg-evidence-contracts\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md

Hito actual: H1 (ver hackathon-hitos). No implementes nada de un hito posterior.

Objetivo:
Crate vitalgraph-model: regresión logística de INFERENCIA, sin AWS. Artefacto JSON versionado: schema_version, model_id, model_version, feature_order, clases/target, medias y desvíos de normalización (de train), coeficientes, intercepto, checksum SHA-256 (crate sha2 ya declarado). Cargar y verificar: rechazar checksum incorrecto, feature_order distinto, longitud inconsistente, NaN. Predicción: estandarizar, logit = intercepto + suma(w_i * x_i_estandarizado), score por sigmoide marcado como score_no_calibrado (no probabilidad clínica). Contribuciones exactas por feature (w_i * x_i_estandarizado) en escala logit con el intercepto aparte; función de reconstrucción del logit y TEST NUMÉRICO que verifique que intercepto + suma(contribuciones) == logit con tolerancia explícita. Soporte binario; multiclase solo si cabe sin complicar. Datos y coeficientes de los tests: inventados y etiquetados como fixture sintético. Prohibido presentar el score como probabilidad calibrada.

Alcance (único conjunto de archivos que podés tocar):
crates/model/** (incluido su Cargo.toml)

Antes de crear algo: buscá su nombre y alias en TODO el árbol. Si ya existe, reportalo.

No tocar: aws-emulator-main/, Cargo.toml raíz, Cargo.lock, otros crates, ramas ajenas.

Salida esperada: archivos modificados con wc -l (tope 300 líneas por archivo), evidencia,
validaciones con salida real, BLOCKED si algo no se pudo, riesgos y supuestos.

Validación mínima:
cargo fmt -p vitalgraph-model -- --check ; cargo clippy -p vitalgraph-model --all-targets -- -D warnings ; cargo test -p vitalgraph-model

Regla: no hagas git add ni git commit, ni merge ni rebase. No afirmes éxito sin pegar la salida real.
