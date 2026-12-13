model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r005-ingest
Rama: feature/r005-ingest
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

Hito: H2. Sin red, sin descargas, sin AWS. Dataset real ya descargado FUERA del repo (solo lectura):
F:\datasets\challenge2017\training2017  (8.528 pares A00001.mat/.hea + REFERENCE.csv con "registro,clase", clases N/A/O/~).

Objetivo: crate `vitalgraph-ingest` (ya existe esqueleto en crates/ingest, member del workspace, depende de exam-ecg/serde/serde_json/thiserror).
1) Lector MATLAB Level 4 (formato real verificado): tipo de dato 30 en cabecera de 20 bytes + nombre "val\0"; int16 little-endian, matriz 1xN, ~18.024 bytes por registro (N=9000 típico). Valida cabecera, tipo, dimensiones y tamaño; errores claros ante archivo truncado o inválido (nunca panic, nunca slices sin comprobar).
2) Parser de `.hea` WFDB: frecuencia (300 Hz), nº de muestras y ganancia (1000 por mV) -> señal f32 en mV.
3) Lector de REFERENCE.csv (clases N,A,O,~; rechaza otras).
4) CLI binario `vitalgraph-ingest extract --dir <ruta> --out <carpeta> [--limit N]` (la ruta también puede venir de env CHALLENGE2017_DIR). Para cada registro: llama a vitalgraph_exam_ecg::analyze. Escribe en <out>:
   - `features.csv`: cabecera `group_id,label,mean_rr_seconds,sdnn_seconds,rmssd_seconds,coefficient_of_variation,pnn50` (solo registros analizables; group_id=nombre de registro; label=1 si clase A, 0 si no). El orden de columnas es contrato con el crate train.
   - `classes.csv`: cabecera `group_id,class,quality_score,fit_for_analysis,abstain_reason` para TODOS los registros (los no analizables o con ruido van aquí con fit_for_analysis=false y sin fila en features.csv).
   - `summary.json`: conteos por clase leídos vs analizados vs abstenidos, y totales.
   El CLI imprime progreso mínimo, procesa en streaming (no carga 8.528 señales a la vez) y es determinista.
5) Tests con bytes `.mat` y `.hea` construidos en memoria (sin depender del dataset real): válido, truncado, tipo incorrecto, clase desconocida, CSV de salida con orden de columnas. Un test opcional `#[ignore]` que recorra los primeros 50 registros reales si CHALLENGE2017_DIR existe.
Datos brutos nunca se copian al repo.

Alcance (único conjunto de archivos que podés tocar): crates/ingest/** (incluido su Cargo.toml; sin agregar dependencias nuevas fuera de las del workspace salvo `csv`-free: parseá a mano).
Validación mínima (pegá la salida real): cargo fmt -p vitalgraph-ingest -- --check ; cargo clippy -p vitalgraph-ingest --all-targets -- -D warnings ; cargo test -p vitalgraph-ingest ; y UNA corrida real con --limit 200 contra el dataset, pegando summary.json.
