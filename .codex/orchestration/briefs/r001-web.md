model: gpt-5.6-luna
reasoning_effort: medium

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r001-web
Rama: feature/r001-web
Tipo: feature

Reglas compartidas (ruta absoluta, léelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\ecg-evidence-contracts\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\secrets-env\SKILL.md

Hito actual: H0/H1 (ver hackathon-hitos). No implementes nada de un hito posterior.

Objetivo:
App React + TypeScript + Vite en web/ (pnpm) con FIXTURES etiquetadas como sintéticas: selector de casos (positivo, negativo, ruido), visor del trazado ECG en Canvas/SVG con marcas de localizadores (muestras), panel de evidencia a favor/en contra/incierta con fuentes, banner de abstención y aviso de solo investigación. Tipos TS que espejan los contratos v1 de specs/MVP.md. Sin llamadas a red ni claves.

Alcance (único conjunto de archivos que podés tocar):
web/**

Antes de crear algo: buscá su nombre y alias en TODO el árbol. Si ya existe, reportalo.

No tocar: aws-emulator-main/, ramas y cambios ajenos, archivos fuera del alcance.

Salida esperada: archivos modificados con wc -l, evidencia, validaciones con salida real,
BLOCKED si algo no se pudo, riesgos.

Validación mínima:
cd web && pnpm install && pnpm typecheck && pnpm test (Vitest, al menos un test del panel de evidencia). Sin build completo.

Regla: no hagas git add ni git commit, ni merge ni rebase. No afirmes éxito sin pegar la salida real.
