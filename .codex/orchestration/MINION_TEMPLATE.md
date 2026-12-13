# Minion Task Template

Plantilla de brief para un minion Codex. Guardarla como
`.codex/orchestration/briefs/<ronda>-<corto>.md` y **commitearla antes de crear el worktree**.

## Presupuesto por defecto

```text
model: <MODELO>
reasoning_effort: medium   # high para auditar; low solo tareas triviales
```

## Prompt base

```text
Worktree (tu raíz de trabajo): <worktree>
Rama: <branch>
Tipo: audit | feature | bugfix

EVIDENCIA (solo lectura, RUTA ABSOLUTA del repo principal):
  <ruta absoluta a la fuente de verdad>   <- objetivo de comportamiento
  <ruta absoluta a la guía parcial>       <- solo pista de API

IMPORTANTE: lo gitignoreado NO existe en tu worktree. Usá las rutas absolutas de arriba.
No escribas nada ahí.

Reglas compartidas (ruta absoluta, léelas primero):
  <ruta absoluta a briefs/_ROUND_RULES.md, si existe>
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\secrets-env\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\aws-cost-guard\SKILL.md

Hito actual: <H0..H5> (ver hackathon-hitos). No implementes nada de un hito posterior.

Secretos: nunca escribas un valor secreto. Usá la clave de .env.example y, si falta,
agregala ahí sin valor. No crees recursos en AWS real: solo código y tests (contra el
emulador si aplica).

Objetivo:
<resultado observable y acotado>

Alcance (único conjunto de archivos que podés tocar):
<archivos/carpetas permitidas>

Antes de crear algo: buscá su nombre y alias en TODO el árbol. Si ya existe, reportalo
en vez de duplicarlo.

No tocar:
- la referencia de solo lectura
- ramas y cambios ajenos
- archivos fuera del alcance

Tope de líneas: ningún archivo de código supera 300 líneas (docs 400). Partí en módulos.

Encoding:
Escribí todo en UTF-8. Si ves "Ã³", "Ã±" o "Ã¡" en tu salida está mal codificado:
corregilo antes de terminar.

Salida esperada:
- archivos modificados (lista exacta) con `wc -l` de cada uno (tope 300 código / 400 docs)
- evidencia usada (archivo/offset/línea)
- validaciones ejecutadas con salida real pegada
- BLOCKED: lo que no pudiste resolver y por qué (no lo inventes ni cambies la jerarquía)
- riesgos

Validación mínima:
<comandos concretos>

Regla:
No hagas git add ni git commit. Dejá todo en el working tree.
No hagas merge ni rebase. No toques archivos fuera del alcance.
No afirmes éxito sin pegar la salida real del comando.
```

## Escalado

Subir modelo/reasoning solo para: migración ambigua · error de build no trivial · lógica
multiparte/compleja · tres bloqueos consecutivos en la misma ronda.
