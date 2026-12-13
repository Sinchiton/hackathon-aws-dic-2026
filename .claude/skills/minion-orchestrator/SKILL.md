---
name: minion-orchestrator
description: Orquestar rondas de hasta 3 minions Codex headless sobre worktrees aislados, verificar cada diff de forma independiente e integrar con GitFlow en modo FIFO continuo. Usar para repartir trabajo en paralelo, lanzar/monitorear minions o cerrar una ronda.
---

# Minion Orchestrator

Claude orquesta; los minions Codex escriben código. **Ningún minion toca git.** Claude
decide, verifica, commitea y mergea. Prerrequisito: skill `gitflow-worktrees`.

## 0. Estado antes de repartir

```powershell
git status --short --branch
git worktree list
git branch --no-merged develop
git log --oneline -15
```

Leer el task board (`.codex/orchestration/TASK_BOARD.md`) y la nota de continuidad si
existe. **Sobras primero.** Un barrido hecho sobre un snapshot viejo de `develop` lista
como pendiente lo ya resuelto: anotar el commit base y contrastar con `git log`.

## 1. Cortar la ronda (hasta 3 slots)

Límite de este proyecto: **3**, por la RAM de la laptop (16 GB, poca libre) y porque la
revisión del orquestador es el cuello de botella real (`docs/context/ENTORNO_LAPTOP.md`).

Cada tarea necesita:

- objetivo observable y acotado (un subsistema, no "el módulo X");
- **conjunto de archivos disjunto** de los demás slots **vivos en ese momento**;
- anclas de evidencia concretas (rutas, no "buscá por ahí");
- comandos de validación concretos.

**Propiedad por crate (VitalGraph).** Un slot = un crate/superficie: `crates/core`,
`crates/exam-ecg`, `crates/model`+`train`, `crates/evidence`, `crates/api`+`aws-adapter`,
`web/`, `infra/`. `Cargo.toml` raíz y `Cargo.lock` los toca **solo el orquestador** (o un slot
dedicado y único). Paralelizables: `web/` con fixtures vs. AWS/modelo. **Un solo `cargo`
(build/test/clippy) a la vez** en la laptop: los minions usan `cargo check -p <crate>`;
el orquestador corre el gate completo al integrar. Cada brief cita el gate (G0–G4) que
cierra y `specs/MVP.md`/`ecg-evidence-contracts` como contrato.

Al cerrar cada slot: commit en su rama, `git rebase develop`, gates otra vez, merge `--no-ff`,
retirar worktree/rama y `git push origin develop` (ver `gitflow-worktrees`).

Cuatro tareas buenas valen más que cinco vagas. **Nunca el mismo paquete a dos slots,
aunque toquen métodos distintos**: auto-merge limpio es suerte, no garantía. Si una tarea
depende de un slot vivo, diferir el cableado o elegir otra.

## 2. Briefs: escribir y COMMITEAR antes del worktree

Un worktree solo ve lo commiteado. Brief sin commitear = minion que arranca, no encuentra
su archivo y termina sin tocar nada.

```powershell
# 1. escribir los briefs  2. commitearlos en develop  3. RECIÉN AHORA los worktrees
git add .codex/orchestration/briefs/
git commit -m "chore: add <ronda> briefs"
git worktree add ..\worktrees-hackathonaws\<ronda>-<corto> -b feature/<ronda>-<corto> develop
```

Usar `.codex/orchestration/MINION_TEMPLATE.md`. Reglas de brief:

- **Toda referencia a otro archivo va con ruta absoluta.** Con relativa, un minion reportó
  "no existe" cuando sí estaba.
- El brief cierra con: *no `git add`/`commit`/`merge`/`rebase`; no tocar fuera del alcance;
  no afirmar éxito sin pegar la salida real.*
- Si el nombre de algo "no está implementado", el brief manda a buscarlo en TODO el árbol
  y bajo sus alias antes de crearlo (evita duplicar una clase con otro nombre).
- Un solo paquete por slot.

## 3. Lanzar

```powershell
& .\scripts\launch-minion.ps1 -Repo . -Slot <ronda>-<corto> -Worktree ..\worktrees-hackathonaws\<ronda>-<corto>
```

El script usa `Start-Process` desacoplado sobre el `codex.exe` real y le pasa un prompt
ASCII con la ruta del brief UTF-8. Dos trampas que ya costaron rondas enteras:

- **Nunca `Start-Job` desde una herramienta de Claude.** El harness reapea el shell y se
  lleva a los minions. Como `codex exec` escribe los archivos al final, el worktree queda
  vacío y parece que nunca arrancaron.
- **No canalizar el brief por pipeline en PowerShell 5.1**: mojibake. Redirigir stdin
  desde el archivo, o pasar la ruta por prompt.

**Comprobación obligatoria**: en OTRA llamada de herramienta, verificar que siguen vivos.
Es la única prueba de que se desacoplaron.

```powershell
Get-CimInstance Win32_Process -Filter "Name='codex.exe'" |
  Select-Object ProcessId,ParentProcessId,CommandLine
```

Debe haber exactamente un proceso por slot (`-C <worktree>`).

## 4. Monitor obligatorio con 2+ minions

En el mismo turno del lanzamiento:

```text
Monitor(command: "powershell -NoProfile -File scripts/monitor-minions.ps1 -Prefix <ronda>",
        timeout_ms: 1800000, description: "<ronda>: DONE/CRASHED/STALL por slot")
```

- Eventos: `START`, `DONE`/`CRASHED` por slot, `STALL`, `ALL DONE`.
- `CRASHED` = proceso muerto con 0 archivos y sin `out.md`: reap del shell, fallo de
  arranque o **cupo agotado**. Leer el final de `err.log` antes de relanzar: si dice
  *usage limit*, NO relanzar hasta esa hora; revisar y mergear lo que ya llegó.
- `STALL` con CPU viva es normal (el log se escribe al final). Mirar el proceso antes de
  actuar.
- El Monitor expira a los 30 min: **re-armarlo** si quedan slots vivos, y recorrer
  worktrees con cambios para detectar trabajo terminado sin aviso.
- `DONE` no es aprobación: dispara la revisión de diff.

## 5. Revisión independiente — esto es el trabajo

Leer el diff **completo** del worktree antes de commitear. Buscar:

- archivos fuera de alcance o tocar la referencia de solo lectura;
- **regresiones**: ¿borra o empeora algo que ya funcionaba?
- afirmaciones de éxito/paridad sin evidencia pegada;
- placeholders vendidos como implementación;
- números/constantes sin ancla en la fuente de verdad;
- duplicación de lógica que ya existe con otro nombre;
- mojibake (`Ã`, `â€`, `Â`) en archivos de texto.

**Revisar siempre la sección BLOCKED del minion**: dos veces declaró bloqueado algo que ya
estaba resuelto en `develop`. Buscar el bloqueo antes de aceptarlo. Y verificar por cuenta
propia los números críticos: el orquestador corrigió valores que el minion dio por buenos.

En una ronda, 3 de 5 slots con reasoning `low` trajeron bugs reales que solo aparecieron
leyendo el diff, y ninguno los reportó. No mergear trabajo fallado, sucio o sin revisar.

## 6. Reasoning

`medium` para implementar · `high` para auditar/decodificar · `low` solo para tareas
triviales (trajo regresiones y entregas parciales). Escalar con motivo: migración ambigua,
error de build no trivial, tres bloqueos seguidos.

## 7. Modo FIFO continuo

Los slots corren siempre; no se espera a que termine toda la ronda.

```text
slot notifica → revisar SU diff completo → gate → commit → merge --no-ff
             → liberar worktree/rama → tomar la siguiente tarea de la cola → relanzar
```

El ownership disjunto se calcula contra los slots vivos en ese momento. Cada cierre agrega
al task board la deuda que generó.

## 8. Recursos

**Disco (crítico acá: ~12 GB libres en E:).** Al retirar un worktree, borrar antes sus
`node_modules/`, `.venv/` y `.aws-sam/`. Usar `pnpm` (store compartido) en vez de npm.

Los minions son baratos (decenas de MB). **El pico real es el build** (p. ej. una JVM de
varios GB por compilación). El límite no es la cantidad de agentes sino cuántos builds
corren a la vez. Para liberar memoria: retirar slots que YA terminaron, no matar trabajo
en curso (un minion cortado deja sus cambios en el worktree y se retoma).

## 9. Cierre de ronda

Ramas usadas · commits · archivos modificados · validaciones con resultado real ·
pendientes y riesgos concretos. Actualizar task board y nota de handoff
(`session-handoff`).
