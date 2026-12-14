# Informe de entrega: Fase 2 (2026-12-14)

Spec: Fase 2 revisada (M0–M6) · contratos: `docs/design/API_FASE2.md` · decisiones: `ADR-0002-fase2.md` · línea base: tag `h6-focus` (`09aa713`).
Todo corrió en **local**. No se ejecutó nada contra AWS real: esta máquina no tiene credenciales.

## Estado por hito (honesto)

| Hito | Estado | Evidencia |
| --- | --- | --- |
| M0 AWS | **Pendiente del compañero.** Handoff escrito (`docs/handoff/FASE2_AWS.md`). | Sin job de SageMaker, sin invocación real de Bedrock, sin URL pública. |
| M1 Integridad | **Hecho (compuerta).** Detector y modelo sin cambios. | `INTEGRITY_AUDIT.md`: A03081 se abstiene con `insufficient_beats`. |
| M2 Frontend | **Hecho**, con dos capas diferidas. | e2e 28/28; capturas abajo. |
| M3 Copiloto | **Construido, no verificado con Bedrock real.** | 8 tests con cliente falso; `chat:false` sin clave y modelo. |
| M4 Carga y biblioteca | **Hecho** en modo catálogo. | `UPLOAD_CATALOG.md`; subida real en e2e. |
| M5 Calibración | **No hecho.** La UI no muestra porcentajes. | Solo puntaje "no calibrado". |
| M6 Cierre | Este informe, README, guion y capturas. | — |

## M1 · Integridad de las features RR

A03081 tenía ~21 latidos limpios y una ráfaga de ruido final; el detector marcaba 3 picos, los tres en el ruido, y el modelo daba 0,93.
Ahora el backend se abstiene (`insufficient_beats`: sin clase, sin puntaje, sin porcentaje) cuando las features no son válidas.
Criterios (valores de ingeniería, no clínicos): menos de 4 picos, densidad < 0,30 picos/s, más de 75 % de picos en un borde, más de la mitad de los RR fuera de 0,25–2,5 s, razón de energía local > 6.
Se fijaron con distribuciones de **train + validation**; el split de test no se usó para ajustar nada.
La primera versión del agente era más estricta (cobertura 63,11 % en validación); se aflojaron los dos últimos criterios y quedó en **75,25 %** (train 79,07 %).

**Lo que no se recalculó:** AUC 0,886, sensibilidad 0,534, especificidad 0,911 y cobertura 82,1 % siguen siendo la línea base de `METRICS.md`. La compuerta nueva abstiene más, así que esas cifras ya no describen el sistema completo. No se recalcularon con test.
Quedan abiertos: el detector (umbral global) sigue ocultando latidos limpios, y la clase ruidosa `~` conserva solo 20 % de cobertura del gate, es decir que la mayoría sigue pasando.

## M2 · Frontend

Inicio con ECG destacado y el resto de modalidades atenuadas; biblioteca de 10 casos; zona de carga `.hea+.mat` que solo aparece si `/health` declara `upload`; inspector con barras divergentes y 3 pestañas (Copiloto solo con `chat:true`); Focus Lens 2.0 (ventana translúcida, atajos 2 s / 4 s / 8 s / Todo); estados vacío, error y reintento.
**Diferido a propósito:** capa de calidad de la lente y comparación por opacidad. No hay regiones de calidad ni registros comparables reales, y inventarlos violaría la regla de no fabricar datos.
Mover la lente, hacer zoom y cambiar de pestaña no genera peticiones a la API (e2e).

| Antes (`h6-focus`) | Después |
| --- | --- |
| ![](ui-fase2-before-workspace-1366.png) | ![](ui-fase2-after-workspace-1366.png) |
| ![](ui-fase2-before-workspace-1920.png) | ![](ui-fase2-after-workspace-1920.png) |
| ![](ui-fase2-before-workspace-390.png) | ![](ui-fase2-after-workspace-390.png) |

## M3 · Copiloto

`POST /api/chat`: el cliente envía solo `analysis_token` y la pregunta (≤ 300 caracteres). El token es `v1.<payload>.<hmac-sha256>`, vence a los 15 min y lleva los hechos que armó el servidor; el cliente no aporta cifras.
Bedrock Converse con `max_tokens` ≤ 400 y temperatura 0,1. Todos los ids de la respuesta se validan contra los hechos; los inválidos se descartan. Con abstención se rechaza cualquier `%`.
Si no hay clave de firma de 32 bytes o modelo, `chat:false`. Si Bedrock falla, 503 `chat_unavailable`; nunca se devuelve texto de plantilla como si fuera generativo.
Tests: token alterado, vencido, otra clave; inyección de prompt; ids y fuentes falsas; JSON inválido; error del cliente; límite de solicitudes; respuesta que dice "no es un diagnóstico" (se acepta).
**No se invocó Bedrock real.** El filtro de salida es mínimo y no sustituye una revisión con el modelo real.

## M4 · Carga y biblioteca

`POST /api/analyze` `{hea, mat_b64}`, cuerpo ≤ 96 KB, dominio 1 derivación / 300 Hz / int16 / 9–66 s. En modo `catalog` (por defecto) solo entran pares cuyo SHA-256 figura en `data/catalog/public_records.json`; no se confía en avisos para impedir datos personales. No se persiste ni se registra el contenido ni se devuelve el nombre del registro.
Siete casos demo nuevos del split reservado (`DEMO_CASES.md`) y cinco pares de ejemplo con atribución ODC-By en `web/public/samples/`.
e2e con la API real, sin mocks: el par FA A07042 se marca, A03081 subido se abstiene y un par con un byte alterado se rechaza.

## Verificación (comandos reales, sobre `develop`)

| Comprobación | Resultado |
| --- | --- |
| `cargo fmt --all -- --check` | OK |
| `cargo clippy --workspace --all-targets -- -D warnings` | OK |
| `cargo test --workspace` | 103 pasan, 0 fallan, 3 ignorados |
| `pnpm test` (Vitest) | 46 pasan |
| `pnpm e2e` (Playwright, API real) | 28/28 |
| `scripts/verify-line-limit.ps1` | OK, 318 archivos |

No corrido en esta fase: `cargo audit`, `pnpm audit`, dry-run de deploy sobre el estado final, `gitleaks` sobre el estado final.

## Riesgos abiertos

1. **SageMaker:** sin job real; la UI dice "entrenamiento local" y no afirma otra cosa.
2. **Bedrock:** sin invocación real; el copiloto puede fallar en producción por permisos, región o modelo.
3. **Infra:** `infra/template.yaml` necesita las rutas `POST /api/analyze` y `POST /api/chat` y las variables `VITALGRAPH_SIGNING_KEY`, `BEDROCK_MODEL_ID`; lo hace el compañero.
4. **Métricas:** la línea base no incluye la compuerta nueva.
5. **Calibración:** sin ella, ningún porcentaje es afirmable.
