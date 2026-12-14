# Skills: base compartida y overlay personal

Las skills son Markdown (`SKILL.md` con frontmatter `name` y `description`), así que cualquier LLM puede leerlas. Este documento define
**qué es base (de todos), qué es personal, y cómo se promueve una mejora** sin pisar el trabajo del otro.

## Capas

| Capa | Dónde | Versionada | Quién la cambia |
| --- | --- | --- | --- |
| **Base** | `.claude/skills/*`, `.codex/skills/*`, `.claude/CLAUDE.md`, `AGENTS.md`, `.claude/settings.json` | sí | rama `feature/*` + revisión del otro + merge `--no-ff` |
| **Overlay personal** | `.local/skills/*`, `.local/instructions.md`, `CLAUDE.local.md`, `.claude/settings.local.json` | **no** (ignorada) | cada persona, libremente |
| **Generada** | `.skills-build/`, `.cursor/`, `GEMINI.md`, `.github/copilot-instructions.md` | **no** (ignorada) | `scripts/sync-skills.ps1`; no se edita a mano |

Reglas:

1. **Nunca se edita la base directo en `develop`.** Un cambio a la base va en una rama `feature/skill-<nombre>`, el otro lo revisa y se mergea.
2. **Lo personal vive en `.local/`** y no se commitea (`git check-ignore .local/x` debe confirmarlo).
3. **Si una skill local tiene el mismo nombre que una base, gana la local, solo en tu máquina.** El repo no cambia.
4. `AGENTS.md` es el punto de entrada común: muchas herramientas lo leen sin configuración.
5. El `~/.claude/CLAUDE.md` global de cada persona no forma parte del repo.

## Cómo trabaja quien usa otro LLM

```powershell
git clone <repo> ; cd <repo>
mkdir .local\skills                      # tus variantes o skills nuevas, mismo formato SKILL.md
scripts\sync-skills.ps1 -Target cursor    # cursor | gemini | copilot | agents
```

El script junta base + overlay (la local pisa por nombre) y escribe el formato de tu herramienta en rutas ignoradas. Se vuelve a correr cada
vez que cambies skills locales o hagas `git pull`. Con `-WhatIf` solo lista qué generaría.

Cuidado: las skills base asumen nuestro flujo (PowerShell, minions Codex headless, worktrees GitFlow). Leé `AGENTS.md` y
`.claude/CLAUDE.md` antes de reutilizarlas; si tu flujo difiere, copiá la skill a `.local/skills/` y adaptala ahí.

## Promover una mejora a la base

1. `git worktree add ..\worktrees-hackathonaws\skill-<nombre> -b feature/skill-<nombre> develop`
2. Copiá la skill de `.local/skills/<nombre>/` a `.claude/skills/<nombre>/` (sin rutas ni datos personales ni credenciales).
3. Tope de 400 líneas por skill; `scripts\verify-line-limit.ps1` debe pasar.
4. Commit convencional sin atribución de IA; el otro revisa; merge `--no-ff` a `develop`.

## Índice de skills base

| Skill | Carpeta | Para qué |
| --- | --- | --- |
| `aws-cost-guard` | claude | Mantener el costo de AWS al mínimo y evitar facturas sorpresa (budgets, free plan, recursos sin always-on, denial of wallet, teardown) |
| `aws-deploy` | claude | Flujo de despliegue - probar primero contra el AWS Emulator local, después desplegar en AWS real (S3 privado + CloudFront, Lambda Rust arm64, API Gateway) y hacer smoke test sobre la URL pública |
| `aws-emulator-dev` | claude | Levantar y usar el AWS Emulator local como entorno de prueba, con AWS real como fuente de verdad y registro honesto de gaps de fidelidad |
| `ecg-evidence-contracts` | claude | Contratos v1 de VitalGraph (Exam, Observation, Locator, Prediction, EvidenceItem, Source, Recommendation), reglas de abstención, contribuciones del modelo y uso permitido de Bedrock |
| `vitalgraph-frontend` | claude | Diseño, recorrido, Focus Viewer y rendimiento del frontend de VitalGraph; contrato en `docs/design/UI_FOCUS.md`. |
| `gitflow-worktrees` | claude | GitFlow con worktrees aislados, commits convencionales sin atribución de IA y merges --no-ff |
| `hackathon-hitos` | claude | Hitos H0-H5 de VitalGraph AI en horas efectivas, con gates G0-G4 y límite duro de entrega 14-dic-2026 23:59 UTC-6 |
| `honest-progress` | claude | Reportar el avance real de un proyecto sin confundir archivos copiados o scaffolding con comportamiento implementado |
| `minion-orchestrator` | claude | Orquestar rondas de hasta 3 minions Codex headless sobre worktrees aislados, verificar cada diff de forma independiente e integrar con GitFlow en modo FIFO continuo |
| `rust-aws-stack` | claude | Cómo usar aws-sdk-rust, lambda_http, cargo-lambda y SAM para el backend Rust de VitalGraph, más los repos de referencia (rust-anything, RustAPI) y sus límites |
| `sagemaker-rust-training` | claude | Entrenar el modelo de VitalGraph en SageMaker (contenedor Rust en ECR o algoritmo integrado), producir un artefacto JSON verificable y registrar G0/G2 con evidencia real |
| `secrets-env` | claude | Manejo de secretos y configuración - todo en .env nunca commiteado, .env.example versionado, roles IAM en AWS, escaneo con gitleaks y respuesta ante una filtración |
| `security-baseline` | claude | Línea base de seguridad del proyecto - 23 amenazas con su control concreto para una web app serverless en AWS con IA generativa |
| `session-handoff` | claude | Continuidad entre sesiones y compactaciones de contexto mediante una nota de handoff en el repo |
| `verify-gates` | claude | Gates de verificación por niveles antes de commitear o mergear un diff, separando siempre lo verificado de lo no corrido |
| `pair-programming` | codex | Modos de pair programming estructurado para Codex |
| `review-quality` | codex | Gates de verificación y calidad para Codex |
