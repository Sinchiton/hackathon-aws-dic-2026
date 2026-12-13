model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r005-aws
Rama: feature/r005-aws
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

Hito: H3. NO crees recursos ni llames a AWS real; sin credenciales; nada de red en tests. Las dependencias aws-config/aws-sdk-s3/aws-sdk-bedrockruntime ya están en crates/aws-adapter/Cargo.toml detrás de la feature `aws` (no agregues otras; la feature debe seguir apagada por defecto para `cargo test --workspace`). Leé skills rust-aws-stack, aws-cost-guard y security-baseline.
Objetivo, en crates/aws-adapter (módulos nuevos bajo feature `aws`):
1) `S3ObjectStore` implementa ObjectStore (bucket y prefijo por parámetro, validación de keys contra traversal igual que FileSystemObjectStore, límite de tamaño de objeto, errores sin detalles internos).
2) `BedrockNarrator` implementa vitalgraph_evidence::Narrator (trait SÍNCRONO `fn narrate(&self,&EvidenceReport)->String`): usa Converse con modelo por parámetro, `max_tokens` acotado (por defecto 300), temperatura baja, timeout corto; el prompt contiene SOLO hechos del EvidenceReport (score, calidad, evidencias con direcciones, limitaciones) y la instrucción de no diagnosticar ni inventar; trata el texto devuelto como no confiable (sin HTML, longitud máxima, descarta si menciona diagnóstico/tratamiento); ANTE CUALQUIER ERROR o timeout devuelve el texto del TemplateNarrator (fallback). Como el trait es síncrono y el runtime es tokio multi-thread, usá tokio::task::block_in_place + Handle::block_on con timeout; documentalo.
3) `ArtifactLoader`: carga ModelArtifact verificado desde bytes (ObjectStore) con la verificación de checksum existente de vitalgraph-model (VerifiedModel/load_verified).
4) En crates/api: `AppState::from_env()` (feature `aws` opcional en su Cargo.toml que activa vitalgraph-aws-adapter/aws): variables VITALGRAPH_CASES_BUCKET, VITALGRAPH_ARTIFACT_KEY, BEDROCK_MODEL_ID (vacío = TemplateNarrator), BEDROCK_MAX_TOKENS, AWS_REGION; `AppState::local()` sigue funcionando sin red. main.rs usa from_env si la feature aws está activa. Mantené tests existentes verdes (cargo test --workspace --locked sin feature aws) y agregá tests con dobles (narrador que falla -> fallback; salida con "diagnóstico" -> descartada; key con traversal -> error).
5) Un test/ejemplo opcional `#[ignore]` que documente cómo probar contra el emulador local (https://127.0.0.1:9297, cert autofirmado) sin afirmar fidelidad.
Alcance (único conjunto de archivos que podés tocar): crates/aws-adapter/** y crates/api/** (incluidos sus Cargo.toml).
Validación mínima (salida real): cargo fmt --all -- --check ; cargo clippy -p vitalgraph-aws-adapter -p vitalgraph-api --all-targets -- -D warnings ; cargo clippy -p vitalgraph-aws-adapter -p vitalgraph-api --all-targets --features vitalgraph-aws-adapter/aws -- -D warnings ; cargo test --workspace --locked.
