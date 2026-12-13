---
name: gitflow-worktrees
description: GitFlow con worktrees aislados, commits convencionales sin atribución de IA y merges --no-ff. Usar al crear ramas, abrir/retirar worktrees, commitear o integrar trabajo de un agente.
---

# GitFlow + Worktrees

## Ramas

| Rama | Rol |
| --- | --- |
| `main` | solo hitos estables |
| `develop` | integración diaria; recibe merges `--no-ff` |
| `feature/<corto>` | una funcionalidad |
| `bugfix/<corto>` | un defecto |
| `audit/<corto>` | inventario / evidencia, sin código vivo |

**Una tarea = una rama = un worktree = un agente.** Si dos tareas rozan el mismo archivo,
se serializan. Es la regla que hace que el paralelismo funcione.

## Antes de tocar nada

```powershell
git status --short --branch
git worktree list
git branch --no-merged develop
git log --oneline -15
```

**Sobras primero**: si un worktree quedó sucio de la ronda anterior, verificar → commitear
→ mergear (o documentar por qué no) ANTES de abrir trabajo nuevo. Nunca descartar trabajo
ajeno.

## Modo "solo develop" (decisión del usuario)

El checkout principal está **siempre en `develop`, limpio**. Nunca se hace `git switch` a una
feature en él. Todo trabajo vive en worktrees fuera del repo, en
`..\worktrees-hackathonaws\<slot>` (la carpeta `..\worktrees` es de otros proyectos). Ciclo
por slot: brief commiteado en `develop` -> worktree + rama `feature/<slot>` -> minion ->
revisión de diff y gates -> commit en la rama -> merge `--no-ff` a `develop` ->
`git worktree remove` + `git branch -d`. Al terminar la ronda, `git branch` solo muestra
`develop` y `main`. Los kits/skills/docs también se editan por worktree o en `develop`
directo si el cambio es chico y ya revisado.

## Cierre de slot: rebase sobre el último develop (lo hace el orquestador)

Los slots terminan en distinto orden. Para no mergear sobre una base vieja, **antes de
mergear cada slot** el orquestador, dentro del worktree de ese slot:

```powershell
git add <archivos del alcance> ; git commit -m "<conventional>"   # tras revisar el diff
git rebase develop            # sube la rama sobre el último develop mergeado
# re-correr gates del paquete tocado + verify-line-limit (el código ya incluye lo ajeno)
```

Luego, en el checkout principal: `git merge --no-ff feature/<slot>`, `git worktree remove`,
`git branch -d` y **`git push origin develop`** (autorizado por el usuario el 13-dic: se empuja
solo `develop` y tags de hito; nunca `--force`). Si el rebase da conflicto: abortar con
`git rebase --abort`, resolver con el diff a la vista o relanzar el slot; no descartar trabajo.

**El minion NO hace rebase** (ni add/commit/merge): rebasar reescribe historia y un minion sin
contexto de los otros slots puede resolver mal un conflicto. Solo el orquestador, que ve todo.

## Crear un worktree

```powershell
git worktree add ..\worktrees-hackathonaws\<corto> -b feature/<corto> develop
```

- **Un worktree solo ve lo que está commiteado.** Todo archivo que el agente necesite
  (briefs, scripts, configs) se commitea en `develop` ANTES de crear el worktree. Si el
  worktree ya existía: `git merge --ff-only develop` dentro de él.
- Lo gitignoreado **no existe** en el worktree (referencias pesadas, assets, binarios).
  Pasalo por ruta absoluta del repo principal, solo lectura.
- Reusar worktrees existentes si están limpios y apuntan a `develop`.

## Commits

Conventional commits con prefijo GitFlow: `feature:` `fix:` `audit:` `docs:` `chore:`
`refactor:` `test:`.

- **Sin `Co-Authored-By` ni líneas de atribución de IA** (regla del usuario).
- Mensaje corto, en imperativo, dice el *qué* observable.
- Un commit = un cambio lógico. No mezclar fix con refactor.

## Integrar (de a una rama)

```powershell
git -C <worktree> add -A
git -C <worktree> commit -m "feature: <descripcion corta>"
git checkout develop
git merge --no-ff feature/<corto> -m "Merge feature/<corto>"
```

Después: verificar `develop`, actualizar el task board, y retirar worktree + rama **solo si
quedó limpia e integrada**.

## Prohibido

`git reset --hard` · `git checkout --` · `git clean` · `git push --force` · `--no-verify`
· borrar cambios que no son tuyos. Si un hook falla, se arregla la causa.

## Conflictos

`develop` se mueve bajo los pies de los worktrees vivos. Si un merge posterior toca
archivos de un slot en vuelo, **se resuelve al integrar ese slot**, nunca tocando su
worktree desde afuera.

Cuando dos cambios son compatibles, conservar ambos y dejarlo escrito en el commit de
merge. Y anotar por qué ocurrió: casi siempre fue un ownership mal repartido.
