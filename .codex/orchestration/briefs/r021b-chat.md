model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r021b-chat
Rama: feature/r021b-chat
Tipo: feature

Reglas compartidas (rutas absolutas, leelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\docs\audit\ADR-0002-fase2.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\ecg-evidence-contracts\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\vitalgraph-frontend\SKILL.md

Objetivo: chat del copiloto ANCLADO a una evidencia/tramo del ECG, con hilo de mensajes.

ALCANCE ÚNICO: crates/api/src/chat.rs, chat_protocol.rs, chat_answer.rs, chat_tests.rs (y chat_*.rs existentes); web/src/copilot/** ; web/src/styles/copilot.css; web/src/api/client.ts y su test client.test.ts. Sin dependencias nuevas, sin tocar Cargo.toml/Cargo.lock/package.json/infra.

BACKEND (Rust):
 - `ChatRequestBody` (deny_unknown_fields) gana `#[serde(default)] focus_evidence_id: Option<String>`.
 - En chat::handle: si viene, debe existir en facts.evidence[].id del token; si no ⇒ 400 invalid_request (mismo cuerpo genérico). Longitud máx. razonable del id (p. ej. 64).
 - `prompt_for` agrega al contexto una clave `evidencia_en_foco` (la EvidenceFact completa) cuando hay foco, y el system prompt indica: priorizá esa evidencia, pero podés citar otras; sigue sin diagnosticar ni inventar. La pregunta sigue siendo dato no confiable.
 - Si hay foco y el modelo devuelve evidence_ids que no contienen el foco, no lo fuerces: solo validás ids contra los facts como hoy.
 - Tests en chat_tests.rs: foco válido llega al prompt del fake; foco inexistente ⇒ 400; sin foco ⇒ comportamiento actual intacto; cuerpo con campo desconocido sigue rechazado.
 - Validá con `cargo fmt -p vitalgraph-api -- --check`, `cargo clippy -p vitalgraph-api --all-targets -- -D warnings`, `cargo test -p vitalgraph-api` (un solo cargo a la vez; pegá salida).

FRONTEND:
 - client.ts: `askCopilot(analysisToken, question, signal?, focusEvidenceId?)` (orden compatible con llamadas actuales: el parámetro nuevo va AL FINAL) y envía `focus_evidence_id` solo si existe. Test que verifique el body con y sin foco. Agregá además el tipo opcional `model_provenance?: { provider: string; training_job_arn?: string; artifact_sha256?: string }` a `HealthResponse` y exportalo (lo consume otro slot).
 - Reemplazá CopilotPanel por un componente de hilo `CopilotThread` (archivo nuevo en web/src/copilot/, p. ej. CopilotThread.tsx + MessageBubble.tsx + useCopilotThread.ts + copilotSuggestions.ts; ningún archivo >300 líneas): props `{ data: CaseData; focus?: EvidenceItem; onLocate; onViewSource; enabled: boolean }`. Hilo de mensajes (usuario/Bedrock), cada pregunta independiente (NO se manda historial), el hilo se reinicia o se separa visualmente cuando cambia `focus`. Chips de evidencia/fuente con `validCopilotIds` (existente), "Ubicar evidencia sugerida", limitaciones colapsables, estado "pensando", errores con reintentar, contador 300, Enter envía y Shift+Enter nueva línea, aria-live en respuestas, scroll al último mensaje. Sugerencias contextuales al foco (p. ej. "¿Por qué este tramo empuja hacia FA?", "¿Qué limita esta medición?"; sin foco: las actuales). Si `enabled` es false: bloque claro "El copiloto no está habilitado en este despliegue" sin romper nada. Mantené CopilotPanel.tsx como re-export delgado de CopilotThread SOLO si algo lo importa (InspectorTabs lo importa: dejá ese import funcionando, otro slot lo cableará después; NO edites InspectorTabs).
 - Estilos en copilot.css con las variables existentes (--color-*, --font-data para el texto del hilo; si --font-data aún no existe usá var(--font-data, var(--font-sans))). Sobrio, burbujas con borde fino, sin neón. Transiciones con var(--motion-base, 240ms) y var(--ease-out, ease-out), anuladas con prefers-reduced-motion.
 - Tests Vitest: lógica pura (reducer/hook helpers, sugerencias por foco, validación de ids). Validá `pnpm typecheck` y `pnpm test` en el worktree (si falta node_modules ⇒ BLOCKED, el orquestador instala).
Salida: archivos con wc -l, salida real de validaciones, BLOCKED, riesgos. No hagas git add/commit/merge/rebase. Todo UTF-8, español.
