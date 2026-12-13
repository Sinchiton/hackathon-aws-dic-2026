model: gpt-5.6-luna
reasoning_effort: low

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r001-data
Rama: feature/r001-data
Tipo: feature

Reglas compartidas (ruta absoluta, léelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\ecg-evidence-contracts\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\secrets-env\SKILL.md

Hito actual: H0/H1 (ver hackathon-hitos). No implementes nada de un hito posterior.

Objetivo:
Manifest de datasets SIN descargar nada: data/manifest.json + docs/audit/DATASETS.md con, por dataset de docs/RESOURCES.md (Challenge 2017 P0, AFPDB alternativa): URL oficial, versión, DOI, licencia exacta, atribución, archivos permitidos, checksum (PENDIENTE si no se pudo verificar: NO inventar) y diseño del split sin leakage (por paciente si hay ID, si no por registro; normalización solo en train; test intacto). Todo dato no verificado se marca PENDIENTE.

Alcance (único conjunto de archivos que podés tocar):
data/**, docs/audit/DATASETS.md

Antes de crear algo: buscá su nombre y alias en TODO el árbol. Si ya existe, reportalo.

No tocar: aws-emulator-main/, ramas y cambios ajenos, archivos fuera del alcance.

Salida esperada: archivos modificados con wc -l, evidencia, validaciones con salida real,
BLOCKED si algo no se pudo, riesgos.

Validación mínima:
node -e "JSON.parse(require('fs').readFileSync('data/manifest.json','utf8'));console.log('json ok')" ; rg -n PENDIENTE data docs/audit/DATASETS.md

Regla: no hagas git add ni git commit, ni merge ni rebase. No afirmes éxito sin pegar la salida real.
