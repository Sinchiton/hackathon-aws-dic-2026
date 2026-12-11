---
name: session-handoff
description: Continuidad entre sesiones y compactaciones de contexto mediante una nota de handoff en el repo. Usar al cortar una sesión, al detectar que el contexto se compacta, o al retomar trabajo con slots vivos.
---

# Session Handoff

La compactación de contexto **no termina el flujo**. No se puede "limpiar" el contexto del
modelo a voluntad; el punto de recuperación es un archivo en el repo.

## Al cortar (o en cada frontera de contexto)

Actualizar `CONTINUAR_AQUI.md` en la raíz con:

- commit y rama actuales;
- slots vivos y sus worktrees;
- integraciones hechas en la sesión;
- bloqueos y su causa real;
- la siguiente cola priorizada.

El detalle largo va en `audit/` y se linkea. La nota es corta: se lee en 30 segundos.

## Al retomar

1. Leer `CONTINUAR_AQUI.md`, el task board, `git status`, `git worktree list`.
2. Consultar procesos/logs/worktrees vivos: **continuar esos slots, no relanzarlos** solo
   porque cambió el contexto.
3. Validar los pendientes contra `develop`: briefs y handoffs viejos son historial, no
   estado actual.
4. Re-armar el Monitor si quedan slots corriendo.

## Plantilla

```markdown
# Continuar aquí — <fecha>

- Rama / commit: <rama> @ <sha>
- Slots vivos: <slot> -> <worktree> (<tarea>)
- Integrado hoy: <lista de merges>
- Bloqueos: <causa real, no síntoma>
- Cola siguiente: 1) … 2) … 3) …
- Verificado por última vez: <comando> -> <resultado real>
```
