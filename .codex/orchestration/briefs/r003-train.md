model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r003-train
Rama: feature/r003-train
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
Crate vitalgraph-train (binario + lib): entrenamiento local reproducible de regresión logística binaria que produce el artefacto de vitalgraph-model (usá ModelArtifact::new, que calcula el checksum) y un metrics.json. Datos: CSV con columnas group_id, label (0/1), y las features en feature_order. Proceso: split train/valid/test POR group_id (determinista con semilla fija, sin que un grupo caiga en dos conjuntos), media/desvío calculados SOLO con train, descenso de gradiente con regularización L2 (sin crates nuevos: implementá un PRNG simple propio), umbral de decisión elegido con valid, test intacto y evaluado una sola vez. Métricas: sensibilidad, especificidad, precisión, F1 por clase, matriz de confusión, cobertura/abstención si aplica, y conteo por conjunto. Rutas configurables por argumentos y por variables de entorno para correr igual dentro de SageMaker: entrada /opt/ml/input/data/train, salida /opt/ml/model (defaults), más --channel y --output. Incluí un generador de dataset SINTÉTICO etiquetado (función + subcomando) solo para probar el pipeline; las métricas sobre datos sintéticos son prueba de pipeline, no resultado clínico: escribilo en metrics.json (campo data_provenance). Sin red, sin AWS. Tests: split sin fuga por grupo, normalización solo con train, artefacto cargable y verificable con ModelArtifact::from_json, reconstrucción de logit sobre una muestra entrenada, reproducibilidad (misma semilla, mismo artefacto).

Alcance (único conjunto de archivos que podés tocar):
crates/train/** (incluido su Cargo.toml; sus dependencias ya están declaradas)

Antes de crear algo: buscá su nombre y alias en TODO el árbol. Si ya existe, reportalo.

No tocar: aws-emulator-main/, Cargo.toml raíz, Cargo.lock, otros crates, ramas ajenas.

Nota de sandbox: si cargo test choca con el target compartido por permisos, pedí permiso para
correr el MISMO comando; no cambies CARGO_TARGET_DIR.

Salida esperada: archivos modificados con wc -l (tope 300 líneas por archivo; partí en módulos),
evidencia, validaciones con salida real, BLOCKED si algo no se pudo, riesgos y supuestos.

Validación mínima:
cargo fmt -p vitalgraph-train -- --check ; cargo clippy -p vitalgraph-train --all-targets -- -D warnings ; cargo test -p vitalgraph-train

Regla: no hagas git add ni git commit, ni merge ni rebase. No afirmes éxito sin pegar la salida real.
