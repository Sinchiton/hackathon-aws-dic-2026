# Informe de entrega: UI "Clinical Studio" (2026-12-13)

Spec: `docs/design/UI_STUDIO.md`. Línea base: tag `pre-studio`. Todo lo de abajo corrió en **local**; no se ejecutó nada contra AWS real.

## Qué cambió

| Área | Resultado |
| --- | --- |
| Layout | AppShell con header compacto; escritorio en grilla `principal + inspector 380 px`; móvil en una columna. Estilos partidos en `web/src/styles/` con tokens (paleta pedida, oscuro por defecto). |
| Resultado | 6 estados (señalado, no señalado, indeterminado, abstención, error, cargando) con ícono + texto; "puntaje del modelo (no calibrado)"; sin puntaje en abstención; "no detectado no equivale a sano". |
| Visor ECG | SVG propio: zoom (rueda, botones, teclas), paneo, reset, cursor con tiempo y mV, capas (picos R, intervalos RR, ventana de evidencia), submuestreo min/max, selección por mouse y teclado. Solo usa muestras y observaciones reales. |
| Inspector | Nombres en español verificados contra `exam-ecg/metrics.rs`; valor y unidad; contribución en logit con signo; clase del modelo; limitaciones y detalle técnico plegados; aviso "contribución positiva no es criterio médico". |
| Literatura | Panel con las 3 fuentes reales; DOI comprobado en Crossref el 2026-12-13; el contenido y las secciones citadas **no se revisaron** (se muestra así). |
| Ficha del modelo | Plegada; métricas con definición, umbral 0,753 elegido en validación y límites. Cifras sin cambios. |
| Explicación | Bloque "Explicación automática" con origen real (`narrative_source`: `bedrock` o `template`). Localmente siempre `template`. |
| Registro de renderers | ECG funcional; imagen, tabla y texto marcados como "modalidad futura", sin simularlos. |

Cambios de backend (mínimos, con tests): `narrative_source` en la respuesta; opción `--target` del entrenador y artefacto regenerado con `target: atrial_fibrillation`
(antes el literal `target` aparecía como "clase del modelo"). Reentrenado con los mismos datos y semilla: pesos, umbral y `metrics.json` idénticos.

## Defectos encontrados y corregidos en la revisión

- Aviso de "Datos de ejemplo" visible mientras la API aún cargaba; y datos sintéticos de ejemplo visibles bajo "Analizando…" (ahora hay estado de carga sin datos).
- Zoom con rueda: React registra `onWheel` como pasivo; ahora es un listener nativo no pasivo.
- Marcadores fuera del rango visible se dibujaban sobre el eje; ahora hay `clipPath`.
- "Clase del modelo: target" y limitaciones repetidas en cada evidencia.
- Errores numéricos en `R_PEAK_AUDIT.md` y un test con nombre que afirmaba lo contrario de lo que verificaba.

## Verificación (comandos reales sobre `develop`, crates del workspace reconstruidos)

| Comprobación | Resultado |
| --- | --- |
| `cargo fmt --check` / `clippy --workspace --all-targets -D warnings` | OK |
| `cargo test --workspace --locked` | 81 pasan, 0 fallan |
| `pnpm typecheck` / `pnpm test` / `pnpm build` | OK; 24 pruebas |
| Contraste WCAG (`web/scripts/contrast.mjs`) | 8/8 pares de la paleta cumplen (texto ≥ 4,5:1, UI ≥ 3:1) |
| `pnpm e2e` (API real + modelo + casos) | 7/7 (ver flakiness abajo) |
| Peticiones | E2E cuenta requests: 1 por cambio de caso, 0 por zoom/paneo/capas/selección/paneles |
| Desborde horizontal | `scrollWidth <= clientWidth` comprobado a 1366 y 390 px |
| `sam validate --lint` + `deploy.ps1 -DryRun` (`sam build` arm64) | OK |
| `gitleaks detect` | sin fugas |

Bundle final: JS 172,40 kB (gzip 55,97 kB) y CSS 14,50 kB (gzip 3,22 kB). Antes de Studio (r008) no se midió el bundle; no hay comparación.
Capturas: antes `ui-case-irregular.png`, `ui-case-noisy.png`; después `ui-studio-1366.png`, `ui-studio-1920.png`, `ui-studio-390.png`, `ui-studio-b-1366.png`, `ui-studio-b-390.png`.

## Riesgos y límites (leer)

- **E2E con flakiness local:** ~1 de cada 5 corridas completas falla un test distinto por un timeout de 10 s; en repeticiones aisladas (6/6, 12/12, 24/24) nunca falla. Sospecha: el emulador local `cargo lambda watch` en una laptop de 4 núcleos. Sin reintentos automáticos para no esconderlo.
- **Caché de `cargo` compartido entre worktrees:** con un `CARGO_TARGET_DIR` común, Cargo puede reusar artefactos de otro worktree (mismo hash, mtimes) y compilar contra código viejo o dar falsos verdes. Antes de un gate final: `cargo clean -p` de los crates del workspace (hecho aquí).
- **Detector de picos R:** una espiga o ráfaga de ruido local puede enmascarar el tren regular y falsear RR; ver `R_PEAK_AUDIT.md` (señales sintéticas). El gate de calidad atrapa ~50 % del ruido del test.
- **Métricas:** sensibilidad 0,534 con umbral 0,753; el umbral es una decisión de producto abierta. Sin ID de paciente (posible fuga); no comparable con el ranking del Challenge.
- **No medido:** latencia de interacción, tiempo de render con señales largas, lectores de pantalla reales, 1920×1080 tras el último cambio.
- **No verificado en AWS real:** CSP `'self'`, rutas `/api/*` de CloudFront, cabeceras, Bedrock (origen `bedrock` nunca observado), 404 de API Gateway.
- Secciones citadas de las guías (4.2.2 y la de ESC) no revisadas.

## Servicios AWS realmente usados

Ninguno. Previstos en el deploy: S3, CloudFront, Lambda arm64, API Gateway HTTP API y Bedrock (opcional, con plantilla de respaldo). SageMaker no se usó (modelo entrenado en local).

## Pendientes priorizados

1. Credenciales AWS, deploy y smoke test (`docs/audit/DEPLOY_CHECKLIST.md`); confirmar CSP y `/api/*` en CloudFront.
2. Video ≤ 5 min y repo público antes del 14-dic 23:59 (UTC-6).
3. Decidir el umbral (0,753 vs 0,60).
4. Detector de picos: umbral adaptativo y rechazo de artefactos (propuesto, no aplicado).
5. Diferido: tema claro completo, renderers no ECG, regiones de calidad local, `cargo audit` / `pnpm audit`, guardrails de Bedrock.
