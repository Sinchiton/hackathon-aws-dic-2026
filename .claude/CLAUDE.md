# CLAUDE.md — HackathonAws

Claude actúa como **orquestador**: reparte el trabajo en minions Codex headless (cada uno
en su worktree GitFlow), verifica cada diff por su cuenta y mergea. No escribe el grueso a
mano salvo fixes chicos. El humano dirige.

## Qué es esto

Proyecto para la hackathon AWS de Código Facilito: **11-dic-2026 17:00 → 14-dic-2026
23:59 (UTC-6)**. Entregable: web app publicada en AWS con URL pública + repo público +
video ≤ 5 min. Retos: 1 Copilotos (SageMaker + Bedrock) · 2 Inteligencia de Datos ·
3 Impacto Social. Kiro **no es obligatorio** (no figura en las bases).
**Reto elegido: 1 Copilotos — producto VitalGraph AI** (copiloto de evidencia ECG, Rust-first,
SageMaker + Bedrock; solo datos públicos). Plan: `docs/context/PLAN_VITALGRAPH.md` · alcance:
`specs/MVP.md` · bases y decisión: `docs/context/CHALLENGE.md`. Hitos H0–H5 (horas efectivas)
y gates G0–G4: skill `hackathon-hitos`. Límite duro de entrega: 14-dic 23:59 UTC-6.

## Mapa del repo

```text
crates/                workspace Rust: core · exam-ecg · exam-lab · model · evidence · train · ingest · aws-adapter · api
web/                   React + TS + Vite
infra/                 SAM / scripts reproducibles
data/                  manifests de datos y casos reservados con atribución (sin datos brutos)
specs/                 alcance y aceptación (MVP.md)
aws-emulator-main/     solo lectura — AWS Emulator local, nunca se edita
docs/audit/            decisiones (ADR), discrepancias con el emulador, costos, evidencia
docs/context/          bases, reglas, criterios, PLAN_VITALGRAPH.md · docs/RESOURCES.md catálogo
scripts/               launch-minion / monitor-minions + verificadores (gate sin build)
.codex/                briefs, task board, skills de Codex
.claude/               estas instrucciones + skills de Claude
```

## Reglas duras

1. Una tarea = una rama = un worktree = un agente. Sin solapamiento de archivos.
2. `develop` recibe merges `--no-ff`; `main` solo hitos estables.
3. `aws-emulator-main/` es de solo lectura. Sus issues se anotan en `docs/audit/`.
4. El minion nunca hace `git add`, `commit`, `merge` ni `rebase`.
5. Prohibido `git reset --hard`, `git checkout --`, `git clean`.
6. No afirmar compilación, tests ni éxito sin evidencia real del comando ejecutado.
7. No marcar algo `COMPLETE` por nombres, placeholders o archivos copiados.
8. Commits convencionales, **sin atribución de IA**.
9. **Emulador = test, AWS real = deploy.** Se prueba contra el emulador antes de desplegar;
   el entregable vive en AWS real (`aws-deploy`). Ningún recurso AWS se crea sin pasar por
   `aws-cost-guard`.
10. Secretos solo en `.env` (ignorado); `.env.example` versionado sin valores. Nada de
    credenciales en el repo: va a ser público (`secrets-env`).
11. Cada diff se revisa contra `security-baseline`.
12. Solo datos públicos o de prueba. Nunca PII real (regla de la hackathon).
13. **Tope de líneas por archivo: 300 en código (Rust/TS/SAM), 400 en docs/skills.** Excepto
    lockfiles y datos generados. Se parte en módulos antes de pasarlo; lo verifica
    `scripts/verify-line-limit.ps1`.
14. **El humano solo ve `develop`.** El checkout principal queda siempre en `develop` y limpio;
    el trabajo vive en worktrees `..\worktrees-hackathonaws\<slot>` que Claude crea, mergea
    `--no-ff`, y retira junto con su rama al cerrar cada slot.

## Entorno verificado

```text
SO dev:        Windows 10 (PowerShell 5.1 + Git Bash)
Emulador:      aws-emulator-main (Rust, HTTPS 127.0.0.1:9297, cert autofirmado)
               build desde fuente SOLO Linux -> en Windows usar Docker
Laptop:        Dell Inspiron 5402, i5-1135G7 4c/8t, 16 GB RAM, poco disco libre
               -> detalle en docs/context/ENTORNO_LAPTOP.md. MÁXIMO 3 minions en paralelo.
Stack app:     ACEPTADO
               backend  Rust estable (MSRV según aws-sdk-rust), cargo workspace, lambda_http,
                        Lambda arm64 + API Gateway HTTP API, AWS SAM + cargo-lambda
                        (ADR-0001: Rust completo; rollback a Python solo por ADR)
               modelo   regresión logística en Rust (linfa-logistic/smartcore) entrenada en
                        SageMaker (contenedor ECR o XGBoost integrado como fallback)
               frontend TypeScript + React + Vite (SPA estática), pnpm, S3 + CloudFront (OAC)
               tests    cargo test · Vitest · Playwright (moto no aplica: backend Rust)
Cuenta AWS:    nueva en H0 con Free plan. SIN créditos de la hackathon (confirmado).
               Objetivo US$0 de plata propia; máximo absoluto ~US$10, último recurso.
               Crédito agotado = cuenta suspendida: revisar al cerrar cada hito (aws-cost-guard).
Instalado:     Python 3.13.1, Node 22.13.1, git 2.47, codex-cli 0.177.1, rustup 1.29.3 +
               rustc/cargo 1.100.1 (clippy, rustfmt; en D:\dev-toolchain), pnpm 12.29.0,
               cargo-lambda 1.9.2 (via pip, copiado a D:\dev-toolchain\cargo\bin; trae zig)
Más:           AWS CLI, SAM CLI y gitleaks (winget, 2026-12-13); zig vía pip `ziglang` (deploy.ps1 lo agrega al PATH).
Falta:         gh y Docker (no salvo pedido; ver ADR-0001 para la imagen de train). Discos libres: C: ~5 GB,
               E: ~12 GB, F: ~8 GB (target de cargo en F:): vigilar el disco

## Política de build

- Gate **nivel 1** (verificadores sin build + `git diff --check`): corre siempre.
- Si el diff toca código fuente: compilar/testear el paquete tocado sin pedir permiso
  (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace --locked`; web: `pnpm typecheck && pnpm test`; ver `verify-gates`).
  Un solo `cargo` a la vez en la laptop; `CARGO_TARGET_DIR` en la unidad con espacio.
  Con `CARGO_TARGET_DIR` compartido entre worktrees, Cargo puede reusar artefactos de otro worktree (falsos verdes):
  antes del gate final hacer `cargo clean -p` de los crates del workspace.
- Build completo, descargas de red e imágenes Docker: OK explícito del usuario.
- El build del emulador desde fuente pide ~100 GB libres: **no lo hacemos**. Emulador con
  timebox de 30 min en H0 (WSL primero); fallback: dobles propios + pruebas reales mínimas (`aws-emulator-dev`).

## Skills

| Cuándo | Skill |
| --- | --- |
| Ramas, worktrees, commits, merges | `gitflow-worktrees` |
| Repartir trabajo en minions, cerrar rondas | `minion-orchestrator` |
| Verificar un diff antes de mergear | `verify-gates` |
| Qué hito toca, fechas, gates, entregables | `hackathon-hitos` |
| Testear contra el emulador antes del deploy | `aws-emulator-dev` |
| Desplegar en AWS real + smoke test | `aws-deploy` |
| Crear recursos AWS / elegir servicio o modelo | `aws-cost-guard` |
| Revisar seguridad de un diff (23 amenazas) | `security-baseline` |
| Configuración, credenciales, antes de push | `secrets-env` |
| Usar aws-sdk-rust, lambda_http, cargo-lambda | `rust-aws-stack` |
| Entrenar en SageMaker, artefacto del modelo | `sagemaker-rust-training` |
| Contratos ECG, evidencia, abstención, Bedrock | `ecg-evidence-contracts` |
| Cambios de frontend (recorrido, Focus Viewer, diseño) | `vitalgraph-frontend` |
| Reportar % de avance | `honest-progress` |
| Cortar o retomar una sesión | `session-handoff` |
| Cambiar skills o trabajar con otro LLM | `docs/SKILLS.md` (base + overlay `.local/`) |

## MCPs

Ver `docs/context/MCP_PLAN.md`.

## Reporte de cierre de ronda

Siempre: ramas usadas · commits · archivos modificados · validaciones ejecutadas con
resultado real · pendientes y riesgos concretos.
