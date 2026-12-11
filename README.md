# HackathonAws

Proyecto para la **Hackathon AWS desde Cero** de [Código Facilito](https://codigofacilito.com/aws/hackathon)
y AWS (11 al 14 de diciembre de 2026).

> **Estado:** H0 (setup). Reto todavía sin elegir. Este README se completa en H5 con la
> descripción del producto, la URL de la demo, el diagrama de arquitectura y el video.

## El producto

_Por definir al elegir el reto. Ver [`docs/context/CHALLENGE.md`](docs/context/CHALLENGE.md)._

- **Demo en línea:** _pendiente_
- **Video (≤ 5 min):** _pendiente_

## Cómo usamos AWS

_Se completa al cerrar H2-H3. Por cada servicio: qué hace en la solución y por qué ese
servicio._

| Servicio | Rol en la solución |
| --- | --- |
| _pendiente_ | |

Diagrama de arquitectura: _pendiente_ (`docs/architecture/`).

## Cómo trabajamos

**Claude orquesta, Codex implementa, el humano dirige.**

```text
Claude (orquestador)
  ├─ reparte tareas en hasta 3 slots
  ├─ cada slot = 1 minion Codex = 1 rama = 1 worktree (GitFlow)
  └─ cuando un slot termina: revisa el diff -> gates (tests, seguridad, costo)
     -> commit -> merge --no-ff a develop -> cierra worktree/rama -> siguiente tarea
```

- Ramas: `main` (hitos, siempre desplegable) · `develop` · `feature/*` · `bugfix/*`.
- Hitos con fecha y gate de salida: `.claude/skills/hackathon-hitos`.
- Commits convencionales.

## Desarrollo local

1. Copiar `.env.example` a `.env` y completarlo. **`.env` nunca se commitea.**
2. Credenciales de AWS por perfil (`~/.aws`), nunca en el repo.
3. Testear contra el [AWS Emulator](https://docs.aws.amazon.com/emulator/latest/userguide/what-is-service.html)
   (`https://127.0.0.1:9297`, en Windows vía Docker) antes de desplegar.
4. El deploy a AWS real se hace una sola vez, al final (`.claude/skills/aws-deploy`).

Instalación de herramientas: [`docs/context/SETUP_HERRAMIENTAS.md`](docs/context/SETUP_HERRAMIENTAS.md).

## Seguridad y costo

- Línea base de 23 amenazas con su control: `.claude/skills/security-baseline`.
- Costo mínimo: serverless, sin recursos encendidos 24/7, budgets y límites contra
  "denial of wallet": `.claude/skills/aws-cost-guard`.
- Solo datos públicos o de prueba.

## Estructura

```text
.claude/            instrucciones y skills (hitos, deploy, costo, seguridad, secretos…)
.codex/             flujo, briefs, task board y skills de Codex
scripts/            launch-minion.ps1, monitor-minions.ps1
docs/context/       bases de la hackathon, retos, plan de MCPs
docs/audit/         decisiones, gaps del emulador, costos, seguridad, deploys
src/                código de la aplicación
```
