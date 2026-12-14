model: gpt-5.6-luna
reasoning_effort: medium

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r010-ecg-audit
Rama: feature/r010-ecg-audit
Tipo: feature

Reglas compartidas (ruta absoluta, léelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\specs\MVP.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\ecg-evidence-contracts\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md

Crates ya mergeados que podés LEER (no editar fuera de tu alcance): core, exam-ecg, model, evidence, train, aws-adapter, api.
No dupliques tipos que ya existen. Tope 300 líneas por archivo; partí en módulos.
No tocar: aws-emulator-main/, Cargo.toml raíz, Cargo.lock, archivos fuera del alcance, ramas ajenas.
Nota de sandbox: si cargo choca con el target compartido por permisos, pedí permiso para el MISMO comando; no cambies CARGO_TARGET_DIR.
Salida esperada: archivos modificados con wc -l, validaciones con salida real, BLOCKED si algo no se pudo, riesgos y supuestos.
Regla: no hagas git add/commit/merge/rebase. No afirmes éxito sin pegar la salida real. Constantes y umbrales: "valor de ingeniería, no clínico".

Hito: H3 (auditoría). Sin red. Alcance ÚNICO: crates/exam-ecg/src/ (SOLO un archivo nuevo de tests tests_robustness.rs más la línea `#[cfg(test)] mod tests_robustness;` en lib.rs) y docs/audit/R_PEAK_AUDIT.md. NO modifiques detector.rs, config.rs ni ningún código de producción, ni umbrales ni el modelo: esto es una auditoría, no un ajuste.
Objetivo: medir cómo se comporta el detector de picos R (crates/exam-ecg/src/detector.rs, energía de derivada al cuadrado con umbral global media+0,35*(máx-media)) ante: (1) señal INVERTIDA (mismo tren de pulsos con signo opuesto; debe dar los mismos picos), (2) una ESPIGA/artefacto local de gran amplitud (p. ej. 5-10x el pico R) en medio de un trazado regular, (3) una ráfaga de RUIDO localizado (p. ej. 1 s de ruido pseudoaleatorio determinista, sin dependencias nuevas) en medio de un trazado regular, (4) deriva de línea base lenta. Reutilizá los helpers de crates/exam-ecg/src/tests.rs si existen (copiá lo mínimo; no los modifiques).
Para cada escenario escribí un test que afirme lo que SÍ garantizamos (p. ej. invertida == original en índices dentro de +-2 muestras) y, donde el comportamiento actual sea una DEBILIDAD, un test de caracterización que afirme lo observado y lo documente en su nombre (p. ej. `local_spike_masks_regular_peaks_known_limitation`). Si un escenario hace perder o inventar picos, NO lo arregles: dejalo como limitación documentada con números reales (picos esperados vs. detectados, falsos positivos, RR alterados y efecto sobre mean_rr/sdnn/pnn50).
Documentá en docs/audit/R_PEAK_AUDIT.md (<400 líneas): método, tabla escenario -> esperado -> detectado -> conclusión, límites (señales sintéticas, no reales) y recomendaciones (propuestas, no aplicadas).
Validación (salida real): cargo fmt --all -- --check ; cargo clippy -p vitalgraph-exam-ecg --all-targets -- -D warnings ; cargo test -p vitalgraph-exam-ecg --locked. (Un solo cargo a la vez; CARGO_TARGET_DIR ya está definido.) Reportá wc -l de cada archivo tocado.
