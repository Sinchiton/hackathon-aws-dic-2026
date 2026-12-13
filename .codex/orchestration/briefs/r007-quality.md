model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r007-quality
Rama: feature/r007-quality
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

Hito: H3. Sin red, sin AWS. Datos reales ya extraídos FUERA del repo: F:\artifacts\challenge2017\{features.csv,classes.csv,summary.json,model\} (solo lectura); registros brutos en F:\datasets\challenge2017\training2017 (solo lectura).
Contexto: docs/audit/METRICS.md declara una deuda: `train` abstiene todo registro con clase real `~` (usa la etiqueta, que en inferencia no existe). La abstención real viene del gate de calidad de `exam-ecg` (quality.fit_for_analysis / score) y de errores de entrada, y solo atrapó 102 de 284 `~` (36 %).
Objetivo: medir el gate SIN usar la etiqueta para decidir.
1) crates/train: `metrics.json` pasa a distinguir `abstention_source`: "quality_gate" (según classes.csv fit_for_analysis=false) vs "label_assisted" (la etiqueta `~`); la métrica principal "con abstención" debe usar SOLO el gate (sin etiqueta) y la vista asistida por etiqueta queda aparte y rotulada como tal. Añadí a metrics.json un bloque `quality_gate_eval` con, por clase real (N,A,O,~): total, abstenidos por el gate, tasa; y para el test split: sensibilidad/especificidad/cobertura sin ayuda de etiqueta; incluir cuántos `~` NO abstenidos terminan marcados como positivos de FA (falsas alarmas por ruido). Tests con fixtures que prueben que cambiar la etiqueta `~` no cambia la decisión de abstención del gate.
2) crates/ingest: sin cambiar el CSV de features (contrato), añadí a classes.csv una columna opcional al FINAL `noise_ratio` (si el análisis la trae) — mantené compatibilidad: train debe aceptar classes.csv con o sin esa columna (header 5 o 6 columnas) y los tests existentes deben seguir pasando.
3) Corré (pegá salida real): ingest extract sobre los 8.528 registros a una carpeta NUEVA fuera del repo (F:\artifacts\challenge2017-r007), luego train con provenance challenge2017_public, y entregá el nuevo metrics.json resumido (quality_gate_eval completo) en tu out.md. NO modifiques umbrales de exam-ecg ni crates/exam-ecg (fuera de alcance): si el gate es débil, solo reportalo.
Alcance (único conjunto de archivos que podés tocar): crates/train/** y crates/ingest/** (Cargo.toml incluidos). No toques model/evidence/exam-ecg.
Validación mínima (salida real): cargo fmt --all -- --check ; cargo clippy -p vitalgraph-train -p vitalgraph-ingest --all-targets -- -D warnings ; cargo test -p vitalgraph-train -p vitalgraph-ingest.
