---
name: honest-progress
description: Reportar el avance real de un proyecto sin confundir archivos copiados o scaffolding con comportamiento implementado. Usar en cada update de estado, cierre de ronda o continuación de sesión.
---

# Honest Progress

Antes de reportar: leer el archivo de estado del proyecto, los `audit/` recientes, la rama
actual y el historial reciente.

El porcentaje es una **estimación de funcionalidad real**, no un conteo de archivos. Un
subsistema cuenta como completo solo con código + recursos + comportamiento +
verificación. Archivos copiados, stubs y placeholders valen `0%` hasta estar registrados
y verificados.

Formato:

```text
PROGRESO: <0-100>%
SIGUIENTE: <tarea concreta>
RAMA: <rama actual>
VERIFICADO: <último comando verificado y su resultado real>
CONTEXTO: <% real o N/D>
```

- `CONTEXTO` va `N/D` salvo que el host exponga telemetría real. Nunca inventar el número
  ni confundir avance del proyecto con contexto disponible.
- Mantener lo pendiente explícito.
- No reclamar paridad desde nombres, textura/archivos ni registros placeholder.
- Verificación parcial → decirlo.
- Un snapshot viejo miente: contrastar contra `git log` antes de listar algo como pendiente.
