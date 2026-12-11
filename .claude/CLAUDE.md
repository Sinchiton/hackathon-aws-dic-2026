# CLAUDE.md — HackathonAws

Claude actúa como **orquestador**: reparte el trabajo en minions Codex headless (cada uno
en su worktree GitFlow), verifica cada diff por su cuenta y mergea. No escribe el grueso a
mano salvo fixes chicos. El humano dirige.

## Qué es esto

Proyecto para la hackathon AWS de Código Facilito: **11-dic-2026 17:00 → 14-dic-2026
23:59 (UTC-6)**. Entregable: web app publicada en AWS con URL pública + repo público +
video ≤ 5 min. Retos: 1 Copilotos (SageMaker + Bedrock) · 2 Inteligencia de Datos ·
3 Impacto Social. Kiro **no es obligatorio** (no figura en las bases).
**Reto y stack: sin elegir todavía.** Bases, fichas de los retos y decisión en
`docs/context/CHALLENGE.md`. Hitos con fecha: skill `hackathon-hitos`.

## Mapa del repo

```text
src/                   implementación viva (se crea al decidir el stack)
aws-emulator-main/     solo lectura — AWS Emulator local, nunca se edita
docs/audit/            decisiones, discrepancias con el emulador, evidencia
docs/context/          contexto de la hackathon: bases, reglas, criterios, idea elegida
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

## Entorno verificado

```text
SO dev:        Windows 10 (PowerShell 5.1 + Git Bash)
Emulador:      aws-emulator-main (Rust, HTTPS 127.0.0.1:9297, cert autofirmado)
               build desde fuente SOLO Linux -> en Windows usar Docker
Laptop:        Dell Inspiron 5402, i5-1135G7 4c/8t, 16 GB RAM, poco disco libre
               -> detalle en docs/context/ENTORNO_LAPTOP.md. MÁXIMO 3 minions en paralelo.
Stack app:     ACEPTADO
               backend  Python 3.13, una Lambda con rutas (arm64), API Gateway HTTP API, AWS SAM
               frontend TypeScript + React + Vite (SPA estática), pnpm, Amplify Hosting
               tests    pytest (+ moto o emulador) · Vitest · Playwright
Cuenta AWS:    nueva en H0 con Free plan. SIN créditos de la hackathon (confirmado).
               Objetivo US$0 de plata propia; máximo absoluto ~US$10, último recurso.
               Crédito agotado = cuenta suspendida: revisar al cerrar cada hito (aws-cost-guard).
Instalado:     Python 3.13.1, Node 22.13.1, git 2.47, codex-cli 0.177.1
Falta:         AWS CLI >= 2.35, SAM CLI, gitleaks, gh, pnpm (Docker no, salvo pedido)
```

## Política de build

- Gate **nivel 1** (verificadores sin build + `git diff --check`): corre siempre.
- Si el diff toca código fuente: compilar/testear el paquete tocado sin pedir permiso
  (comando concreto: ver `verify-gates`, se completa al elegir stack).
- Build completo, descargas de red e imágenes Docker: OK explícito del usuario.
- El build del emulador desde fuente pide ~100 GB libres: **no lo hacemos**. Emulador con
  timebox de 30 min en H0 (WSL primero); fallback `moto` (`aws-emulator-dev`).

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
| Reportar % de avance | `honest-progress` |
| Cortar o retomar una sesión | `session-handoff` |

## MCPs

Ver `docs/context/MCP_PLAN.md`.

## Reporte de cierre de ronda

Siempre: ramas usadas · commits · archivos modificados · validaciones ejecutadas con
resultado real · pendientes y riesgos concretos.
