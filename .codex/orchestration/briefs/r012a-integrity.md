model: gpt-5.6-luna
reasoning_effort: high

Worktree (tu raíz de trabajo): E:\PROYECTOS\PORTAFOLIO\worktrees-hackathonaws\r012a-integrity
Rama: feature/r012a-integrity
Tipo: feature

Reglas compartidas (ruta absoluta, léelas primero):
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.codex\orchestration\briefs\_ROUND_RULES.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\AGENTS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\specs\MVP.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\docs\design\UI_FOCUS.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\specs\UX_ACCEPTANCE.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\docs\design\API_FASE2.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\docs\audit\ADR-0002-fase2.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\vitalgraph-frontend\SKILL.md
  E:\PROYECTOS\PORTAFOLIO\HackathonAws\.claude\skills\security-baseline\SKILL.md

No tocar: aws-emulator-main/, Cargo.toml raíz, Cargo.lock, infra/, scripts/, web/, archivos fuera del alcance, ramas ajenas. Tope 300 líneas por archivo de código (docs 400); partí en módulos.
Nota de sandbox: si cargo choca con el target compartido por permisos, pedí permiso para el MISMO comando; no cambies CARGO_TARGET_DIR.
Salida esperada: archivos modificados con wc -l, validaciones con salida real, BLOCKED si algo no se pudo, riesgos y supuestos.
Regla: no hagas git add/commit/merge/rebase. No afirmes éxito sin pegar la salida real. Constantes y umbrales: "valor de ingeniería, no clínico".
Hito: H3. Sin red salvo `pnpm install --frozen-lockfile`; SIN dependencias nuevas. Nada inventado: solo datos de la respuesta de la API. Todo en español.

Leé primero docs/audit/ADR-0002-fase2.md, docs/audit/R_PEAK_AUDIT.md (sección "Caso real A03081"), docs/audit/METRICS.md, crates/exam-ecg/src/{detector,quality,config,metrics}.rs y crates/ingest/src/{extract,main,output}.rs.
ALCANCE ÚNICO: crates/exam-ecg/**, crates/ingest/**, crates/evidence/** (solo el mapeo del nuevo motivo de abstención), crates/core/** (solo AbstainReason::InsufficientBeats y su serialización "insufficient_beats"), data/** y docs/audit/{INTEGRITY_AUDIT,DEMO_CASES}.md. NO toques crates/api, crates/aws-adapter, crates/train, crates/model, web/, infra/, scripts/. Un solo `cargo` a la vez (laptop con poca RAM: si dudás, corré `cargo check -p` antes que `cargo test`).
Datos brutos de solo lectura: F:\datasets\challenge2017\training2017 y F:\artifacts\challenge2017-r007\ (NUNCA copies datos brutos al repo; salidas grandes a F:\artifacts\fase2\).
Objetivo (M1 de la Fase 2): integridad del modelo. El caso A03081 hoy da 3 picos R, los 3 en una ráfaga de ruido, y aun así produce puntaje 0,93. Hay que decidir con DATOS si las features son válidas y abstenerse (sin clase, sin puntaje, sin porcentaje, sin falsa tranquilidad) cuando no lo sean.
Entregables:
 1) Auditoría con datos: extendé `ingest` para emitir por registro (CSV en F:\artifacts\fase2\) n_peaks, duración, peak_density (picos/s), peak_span_s (primer→último pico), fracción de picos en el último 20 % y en el primer 20 %, rr_min/rr_max/rr_median, fracción de RR fuera de 0,25–2,5 s, y la razón de energía (máx. local / mediana por ventana de 2 s). Corré SOLO sobre registros de los splits train y validation (usá el mismo particionado por grupo y semilla que crates/train; NO cargues ni mires el split test). Sin dependencias nuevas.
 2) docs/audit/INTEGRITY_AUDIT.md (≤ 400 líneas): metodología, distribuciones por clase en train+validation (percentiles), qué señales de invalidez separan registros claramente rotos, criterios elegidos A PRIORI (con nombre, valor y justificación; "valor de ingeniería, no clínico"), polaridad, ruido localizado, nº mínimo de intervalos RR, coherencia. Reportá el impacto de la compuerta en cobertura/abstenciones sobre validación. Registrá A03081 con sus números.
 3) Compuerta en el backend (crates/exam-ecg y/o evidence, donde ya vive la calidad/abstención): nuevo motivo `insufficient_beats` cuando las features RR no son válidas según los criterios. Resultado: abstención (la predicción queda en None/abstain_reason como hoy con ruido), recomendación REACQUIRE_FOR_REVIEW, sin puntaje. Constantes con nombre y comentario "valor de ingeniería, no clínico", en DetectionConfig/QualityConfig. A03081 (crates/aws-adapter/data o data/cases/case-irregular.json) DEBE terminar en abstención: agregá el test con la señal real del caso. Los otros dos casos (regular y ruidoso) no deben cambiar de resultado salvo el ruidoso si ya abstenía por ruido.
 4) NO cambies el detector ni reentrenes en esta ronda. Si la auditoría muestra que el detector es el problema de fondo, documentalo en INTEGRITY_AUDIT.md como recomendación (con la evidencia), sin aplicarlo. No ajustes nada mirando el split test; no cambies AUC/sensibilidad/umbral del artefacto.
 5) Selección de 7 casos demo (subcomando `select-demo` de vitalgraph-ingest, determinista, semilla fija, solo registros del split TEST como reserva interna — acá sí podés leer el split test, únicamente para elegir demos y sin recalcular métricas): 2 FA de buena calidad (≥ 20 picos, sin abstención, evidencias localizables), 2 normales, 1 "otro ritmo", 1 falso negativo (FA que el modelo no señala, con detección sana), 1 ruidoso (abstención). Criterios reproducibles documentados en docs/audit/DEMO_CASES.md con id de registro, clase de referencia, duración, nº de picos, resultado del modelo con el artefacto real (artifacts/model.json) y atribución ODC-By (DOI 10.13026/d3hm-sf11). Escribí los 7 casos en data/cases/<id>.json con el MISMO formato que case-irregular.json (id, source_record, reference_class, sampling_hz, gain_per_mv, attribution, signal_mv) usando ids case-<slug> (p. ej. case-af-clean-1). No toques ALLOWED_CASE_IDS (lo hace otro slot).
 6) Tests: Rust para la compuerta (A03081 abstiene; registro regular sano no abstiene; 0, 1 y 2 picos; señal invertida sigue sin abstener si hay latidos; picos concentrados en ráfaga abstienen), y para la selección determinista. Los 81 tests actuales deben seguir pasando.
Validación (salida real): cargo fmt --all -- --check ; cargo clippy --workspace --all-targets --locked -- -D warnings ; cargo test --workspace --locked ; wc -l de cada archivo tocado (tope 300 líneas por archivo). Reportá lo medido sobre validación y lo que NO pudiste verificar. Verificá que no queden procesos tuyos vivos.
