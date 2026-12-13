model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r005-train
Rama: feature/r005-train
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

Hito: H2/H3. Sin red, sin AWS. Lee crates/train y crates/model completos antes de escribir.

Contrato de entrada (lo produce otro slot, r005-ingest; NO esperes a que exista, usá fixtures en tests):
  features.csv: `group_id,label,mean_rr_seconds,sdnn_seconds,rmssd_seconds,coefficient_of_variation,pnn50` (label 1=FA, 0=resto)
  classes.csv (opcional): `group_id,class,quality_score,fit_for_analysis,abstain_reason` con class en N/A/O/~; incluye registros no analizables (sin fila en features.csv).
Objetivo: (a) `train` acepta `--classes <classes.csv>` (o lo busca junto al CSV de features); (b) metrics.json añade: métricas por clase real (N,A,O,~: cuántos del test se marcan positivos), matriz de confusión binaria, sensibilidad/especificidad/precisión/F1 como Option (ya existen), AUC aproximada (rank-based, O(n log n)), y COBERTURA: fracción de registros con respuesta (los no analizables/ruido cuentan como abstención), con la métrica "sobre cubiertos" y la "con abstenciones contadas" por separado, más una curva simple umbral->(sensibilidad, especificidad) con ~20 puntos; (c) el split sigue siendo por grupo estratificado y el test nunca se usa para umbral ni normalización (añadí test que lo pruebe); (d) `class_weight` o ponderación simple para el desbalance (FA ~8,7 %), documentada y con test; (e) `data_provenance` leído de env/flag; si las filas provienen de classes.csv, marca "challenge2017_public" solo cuando se lo pasen, nunca por defecto. Todo con la leyenda "no clínico; split por registro sin ID de paciente; el test oficial del Challenge es privado".
Alcance (único conjunto de archivos que podés tocar): crates/train/** (incluido su Cargo.toml). No toques model/evidence.
Validación mínima (salida real): cargo fmt -p vitalgraph-train -- --check ; cargo clippy -p vitalgraph-train --all-targets -- -D warnings ; cargo test -p vitalgraph-train. Con un CSV sintético grande (>=8000 filas generado por `synthetic`) mostrá el metrics.json resultante.
