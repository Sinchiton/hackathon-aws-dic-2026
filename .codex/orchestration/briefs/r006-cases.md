model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r006-cases
Rama: feature/r006-cases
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

Hito: H3. Sin AWS real, sin red.
Contexto: `data/cases/case-regular.json`, `case-irregular.json`, `case-noisy.json` ya existen (casos REALES públicos de Challenge 2017, ODC-By) con campos
`id, source_record, reference_class, sampling_hz, gain_per_mv, attribution, signal_mv` (señal en mV, 5.6k-9k muestras a 300 Hz). `artifacts/model.json` es el modelo real entrenado (schema 1.1, 5 features RR).
Objetivo (crates/aws-adapter y crates/api):
1) `ObjectStoreCaseRepository<S: ObjectStore>`: implementa CaseRepository leyendo `<prefix><id>.json` (prefijo p. ej. `cases/`) vía ObjectStore (sirve para FileSystemObjectStore y S3ObjectStore). Valida el ID con la allowlist ANTES de tocar el store, parsea con serde y valida (longitud máx. 100.000 muestras, sampling_hz finito > 0, valores finitos, id del JSON == id pedido); errores sin detalles internos. CaseRecord gana `attribution: Option<String>`, `source_record: Option<String>`, `reference_class: Option<String>` sin romper las fixtures.
2) Allowlist: sigue siendo exactamente case-regular, case-irregular, case-noisy.
3) api: `AppState::local()` conserva fixtures sintéticas por defecto; si existen las env VITALGRAPH_CASES_DIR y VITALGRAPH_MODEL_PATH, carga casos con FileSystemObjectStore+ObjectStoreCaseRepository y el modelo con ArtifactLoader (verificado). Con feature `aws`, `from_env()` usa S3ObjectStore (prefijo `cases/`) también para los casos (hoy usa fixture_repository: eso es lo que hay que arreglar). La respuesta JSON añade `attribution`, `source_record`, `reference_class` (null en fixtures) y `signal` sigue incluido. IMPORTANTE: `reference_class` es la etiqueta del dataset, solo para mostrar; el motor NUNCA la usa para decidir.
4) Tests: repositorio con store en memoria (válido, id distinto, traversal, JSON corrupto, señal con NaN, demasiado larga); handler con un caso real pequeño embebido; test `#[ignore]` que lea `data/cases` y `artifacts/model.json` reales y compruebe que case-noisy se abstiene (REACQUIRE_FOR_REVIEW) y case-irregular produce REVIEW; pegá la salida de correrlo con --ignored.
5) Tope 300 líneas por archivo: partí en módulos (no engordes handler.rs).
Alcance (único conjunto de archivos que podés tocar): crates/aws-adapter/** y crates/api/** (sus Cargo.toml incluidos). No toques data/ ni artifacts/.
Validación mínima (salida real): cargo fmt --all -- --check ; cargo clippy --workspace --all-targets -- -D warnings ; cargo clippy -p vitalgraph-api -p vitalgraph-aws-adapter --all-targets --features vitalgraph-api/aws -- -D warnings ; cargo test --workspace --locked ; cargo test -p vitalgraph-api -- --ignored.
