# MCP.md — Flujo Codex para HackathonAws

```text
aws-emulator-main/ = lectura (emulador AWS local, no se edita)
src/               = implementación real
docs/audit/        = decisiones, gaps del emulador, evidencia
docs/context/      = bases y reglas de la hackathon, idea elegida
```

## Objetivo

Entregar una web app funcional publicada en AWS (URL pública) para la hackathon AWS de
Código Facilito (11 al 14-dic-2026, UTC-6), construida en paralelo por minions Codex
orquestados por Claude. El reto se decide en `docs/context/CHALLENGE.md`; hasta que su
sección "Decisión" esté completa, no se escribe código de producto. Hitos: skill
`hackathon-hitos`.

## Entorno objetivo

```text
Emulador AWS: HTTPS 127.0.0.1:9297 (cert autofirmado), vía Docker en Windows
Stack app:    backend Rust (cargo workspace, Lambda arm64, SAM) · frontend TS + React + Vite (pnpm)
Laptop:       16 GB RAM y poco disco -> máximo 3 minions (docs/context/ENTORNO_LAPTOP.md)
```

## Reglas permanentes

1. No modificar `aws-emulator-main/`, salvo salidas generadas en carpetas preparadas.
2. No copiar código del emulador como fuente viva del proyecto.
3. **La documentación oficial de AWS es la fuente de verdad.** El emulador es el entorno de
   prueba, con fidelidad parcial.
4. El comportamiento del emulador es solo guía; ante contradicción con AWS gana AWS.
5. Escribir todo lo compilable dentro de `src/`.
6. Documentar cada gap/decisión del emulador en `docs/audit/`.
7. No mezclar subsistemas grandes en una sola ronda.
8. No anunciar compatibilidad, compilación ni paridad sin verificación.
9. Sin credenciales en el repo ni en el brief (`secrets-env`); emulador con
   `EMULATOR_TELEMETRY=off`.
10. Emulador = test; AWS real = deploy, que lo hace solo el orquestador (`aws-deploy`). Un
    minion nunca crea recursos en AWS real.
11. Todo diff cumple `security-baseline` y `aws-cost-guard`.

## Orquestador y presupuesto

```text
orquestador:  Claude, reasoning medium
minions:      Codex, reasoning medium (implementar) / high (auditar)
```

`--approve-for-me` ya implica sandbox `workspace-write`; **no** se combina con `-s`.
Escalar reasoning solo con motivo: migración ambigua, error de build no trivial, tres
bloqueos seguidos, o autorización explícita del usuario.

Subagentes solo para tareas paralelas, acotadas y no bloqueantes. Nunca varios minions
sobre los mismos archivos.

## GitFlow

`main` hitos estables · `develop` integración · `feature/*` `bugfix/*` `audit/*`.
Ver skill `gitflow-worktrees`.

## Orquestación FIFO

Hasta **tres** slots (límite de RAM de la laptop). Cuando uno termina: verificar → commit → merge `--no-ff` → verificar
`develop` → retirar worktree/rama → lanzar otra tarea en ese slot. Los minions no hacen
`add`/`commit`/`merge`/`rebase`. Ver skill `minion-orchestrator`.

Los worktrees NO contienen lo gitignoreado: `aws-emulator-main/` va gitignoreado, así que
el brief pasa su ruta absoluta (`E:\PROYECTOS\PORTAFOLIO\HackathonAws\aws-emulator-main`).

## Validación mínima

```text
Nivel 1: git diff --check · gitleaks detect · sam validate --lint (si toca infra/template.yaml)
Nivel 2: cargo fmt --check · cargo clippy -D warnings · cargo test --locked (un cargo a la vez) · web: pnpm typecheck && pnpm test
Nivel 3: lo corre solo el orquestador (deploy + smoke test, skill aws-deploy)
```

Si necesita descargar dependencias, pedir autorización antes de usar red.

## Formato de entrega

Ramas usadas · commits · archivos modificados · validaciones con resultado real ·
pendientes o riesgos concretos.
