model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r002-ecg
Rama: feature/r002-ecg
Tipo: feature

Reglas compartidas (ruta absoluta, léelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\specs\MVP.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\ecg-evidence-contracts\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md

Hito actual: H1 (ver hackathon-hitos). No implementes nada de un hito posterior.

Objetivo:
Crate vitalgraph-exam-ecg: procesamiento de señal PURO, sin depender de vitalgraph-core ni de AWS. Funciones sobre &[f32] con frecuencia de muestreo fs_hz: validar señal (longitud, fs, NaN/inf); detectar picos R (Pan-Tompkins simplificado: filtro pasa-banda sencillo, derivada, cuadrado, integración en ventana móvil, umbral adaptativo, periodo refractario); devolver los picos como índices de muestra de la señal ORIGINAL; intervalos RR en muestras y segundos; features: frecuencia media, media RR, SDNN, RMSSD, coeficiente de variación, pNN50 (umbral configurable); score de calidad/ruido en [0,1] con razón textual y un modo que marque la señal como no apta (abstención). Todas las constantes son parámetros con default documentado como valor de ingeniería, no clínico. Si no se pudo medir algo, devolvé None/Err, nunca un valor inventado (ej.: no afirmar ausencia de onda P). Tests con señales SINTÉTICAS generadas en el propio test (tren de pulsos regular, irregular, con ruido, vacía, fs inválida). Sin datos reales, sin dependencias nuevas (solo std).

Alcance (único conjunto de archivos que podés tocar):
crates/exam-ecg/** (incluido su Cargo.toml)

Antes de crear algo: buscá su nombre y alias en TODO el árbol. Si ya existe, reportalo.

No tocar: aws-emulator-main/, Cargo.toml raíz, Cargo.lock, otros crates, ramas ajenas.

Salida esperada: archivos modificados con wc -l (tope 300 líneas por archivo), evidencia,
validaciones con salida real, BLOCKED si algo no se pudo, riesgos y supuestos.

Validación mínima:
cargo fmt -p vitalgraph-exam-ecg -- --check ; cargo clippy -p vitalgraph-exam-ecg --all-targets -- -D warnings ; cargo test -p vitalgraph-exam-ecg

Regla: no hagas git add ni git commit, ni merge ni rebase. No afirmes éxito sin pegar la salida real.
