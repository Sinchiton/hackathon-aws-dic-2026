model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r003-evidence
Rama: feature/r003-evidence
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
Crate vitalgraph-evidence: el motor que une exam-ecg + model + core. Entrada: señal &[f32] + fs_hz + ModelArtifact + id de caso. Pipeline: analizar señal (exam-ecg: picos R, RR, features, calidad) -> si la calidad no es apta, ABSTENERSE (core::AbstainReason::Noise; features faltantes -> MissingVariables) y devolver Recommendation REACQUIRE_FOR_REVIEW o INDETERMINATE sin predicción; si es apta, ordenar features según artifact.feature_order, predecir con model, y construir con tipos de core: Exam, Observation (cada una con Locator::Signal con índices de muestra REALES de los picos/intervalos medidos), Prediction (adaptador desde model::Prediction, score_kind no calibrado) y EvidenceItem por contribución: direction Support si contribution>0, Against si <0, Uncertain si ~0 (tolerancia como parámetro); incluir method y method_version, limitations (no afirmar ausencia de onda P, una derivación, sin validación clínica) y source_ids. Recommendation: REVIEW si el score supera un umbral parametrizado, ROUTINE_REVIEW si no, siempre con caveat 'no detectado no equivale a sano' y sin tratamiento. Al final correr core::validate_references y fallar si algún ID no existe. Catálogo de fuentes: módulo con Source (id, título, URL/DOI, año, sección, review_status, license/reuse_status) SOLO con enlaces y metadatos de docs/RESOURCES.md; sin copiar texto de guías ni inventar DOIs: lo no verificado va 'PENDIENTE'. Trait Narrator { fn narrate(&self, facts) -> String } con TemplateNarrator determinista que redacta SOLO desde los hechos (sin Bedrock; el impl real se agrega al final). Tests: caso con patrón positivo (señal sintética irregular), caso regular, ruido->abstención, feature faltante->abstención, y un test de integración exam-ecg->model->evidence. El artefacto de test es sintético y etiquetado como tal.

Alcance (único conjunto de archivos que podés tocar):
crates/evidence/** (incluido su Cargo.toml; sus dependencias path ya están declaradas)

Antes de crear algo: buscá su nombre y alias en TODO el árbol. Si ya existe, reportalo.

No tocar: aws-emulator-main/, Cargo.toml raíz, Cargo.lock, otros crates, ramas ajenas.

Nota de sandbox: si cargo test choca con el target compartido por permisos, pedí permiso para
correr el MISMO comando; no cambies CARGO_TARGET_DIR.

Salida esperada: archivos modificados con wc -l (tope 300 líneas por archivo; partí en módulos),
evidencia, validaciones con salida real, BLOCKED si algo no se pudo, riesgos y supuestos.

Validación mínima:
cargo fmt -p vitalgraph-evidence -- --check ; cargo clippy -p vitalgraph-evidence --all-targets -- -D warnings ; cargo test -p vitalgraph-evidence

Regla: no hagas git add ni git commit, ni merge ni rebase. No afirmes éxito sin pegar la salida real.
