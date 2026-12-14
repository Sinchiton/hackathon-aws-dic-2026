# Informe de entrega: UI "VitalGraph Focus" (2026-12-13)

Spec: `docs/design/UI_FOCUS.md` · criterios: `specs/UX_ACCEPTANCE.md` · línea base: tag `h5-studio` (`622ebb5`).
Todo corrió en **local**; no se ejecutó nada contra AWS real.

## Qué se agregó

| Área | Resultado |
| --- | --- |
| Recorrido | Inicio → Nuevo análisis → Validar → Analizando → Resultado → Nuevo análisis / Volver a casos. Rutas por hash (`#/`, `#/nuevo`, `#/caso/<id>`), atrás/adelante funcionan. |
| Procesamiento | Indicador **indeterminado** (la API es atómica; sin porcentajes). "Cancelar espera" aborta la petición; "Reintentar"; protección contra respuestas obsoletas por id de petición. |
| Error | Pantalla propia con Reintentar, Volver a casos y "Ver datos de ejemplo" (fixture rotulada; no se presenta como resultado del modelo). |
| Ingreso | Modalidades desde el registro (ECG disponible; imagen/tabla/texto "Expansión prevista", deshabilitadas) y 3 casos públicos. **Sin carga de archivos**: la API pública solo acepta los 3 IDs. |
| Resultado | Franja compacta (estado, siguiente acción, calidad, puntaje "no calibrado"); explicación automática plegada con su origen. |
| Focus Viewer | Vista general (envolvente min/max, atenuada) + ventana de foco (arrastre, bordes, teclado, `role=slider`) + detalle con muestras originales; zoom, paneo, reset y capas se conservan. |
| Inspector | Pestañas Hallazgos / Literatura (WAI-ARIA); "Ver en Literatura" salta a la fuente; Dataset vs Guía clínica; ficha del modelo plegada con procedencia "Entrenamiento local; sin job de SageMaker registrado". |
| Aviso de latidos | "Pocos latidos detectados: el puntaje puede no ser representativo" (`beatQuality.ts`; umbrales de ingeniería, no clínicos). No cambia predicción ni abstención. |
| Scroll | Una sola barra: el inspector ya no tiene scroll interno. |

## Hallazgo científico (leer)

El "29 vs 3 picos R" **no es una regresión**: el 29 no aparece en ninguna captura ni doc y la captura anterior ya decía 3.
Lo real: en el caso irregular (A03081) hay ~21 latidos limpios y una ráfaga de ruido final; el detector marca 3 picos y **los tres están en el ruido**.
El puntaje 0,93 sale de esos RR. Detalle y réplica en `R_PEAK_AUDIT.md`. No se tocó el modelo: la UI lo avisa. Corregir el detector exige reentrenar (decisión pendiente).

## Verificación (comandos reales, sobre `develop` = `4179200`)

| Comprobación | Resultado |
| --- | --- |
| `pnpm typecheck` | OK |
| `pnpm test` (Vitest) | 12 archivos, 36 pruebas OK |
| `pnpm build` | OK · JS 194,39 kB (gzip 62,11) · CSS 25,11 kB (gzip 4,96) |
| `node scripts/contrast.mjs` | 8/8 pares cumplen |
| `pnpm e2e` | 20/20, tres corridas seguidas tras el último cambio |
| Peticiones | el e2e cuenta requests: 0 por zoom, paneo, capas, pestañas y selección |
| Desborde a 390 px | se detectó 1 px de desborde real en el workspace (fila del selector); corregido, el test pasa |
| Rendimiento (solo lógica) | 20 arrastres/zooms: 42,6 ms (5.634 muestras) y 28,1 ms (18.000), sin render |
| `verify-line-limit.ps1` | OK (257 archivos) |

Bundle antes (`h5-studio`): JS 172,40 kB, CSS 14,50 kB. Cambio: +22 kB JS (+13 %), +10,6 kB CSS.
Capturas: `ui-focus-home-1366/390`, `ui-focus-intake-1366`, `ui-focus-result-1366`, `ui-focus-workspace-1366/1920/390` (antes: `ui-studio-*`, `ui-case-*`).

## Criterios `UX-01..20`

| ID | Estado | Evidencia / nota |
| --- | --- | --- |
| 01 | Cumple | e2e: inicio con CTA y aviso, sin intro bloqueante |
| 02 | Parcial | modalidad, origen y acción visibles; frecuencia y duración solo tras el análisis (no se inventan antes) |
| 03 | Parcial | no hay subida; un id no permitido da error y vuelve a ingreso (lógica con test unitario, sin e2e) |
| 04 | Cumple | llamada real, indicador indeterminado |
| 05 | Cumple | e2e con respuesta retrasada |
| 06 | Cumple | e2e: señalado / no señalado / ruidoso sin puntaje |
| 07 | Parcial | seleccionar evidencia mueve la ventana (e2e); hacer clic en un pico del gráfico **no** selecciona la tarjeta |
| 08 | Implementado, sin e2e | "Medida global" cuando no hay locator |
| 09 | Parcial | e2e: 0 peticiones tras zoom/paneo/capas; no se repite 20 veces en el navegador |
| 10 | Cumple | envolvente min/max con pruebas de extremos |
| 11, 12 | Cumple | nombres, valor/unidad, limitaciones, DOI "verificado; contenido no revisado" |
| 13 | Implementado, sin e2e | la selección se reinicia al cambiar de caso |
| 14 | Cumple | e2e: error, Reintentar y ejemplo rotulado |
| 15 | Parcial | e2e de teclado, reduced motion y 390 px; **sin lector de pantalla real** |
| 16 | Cumple (auditado), no corregido | ver hallazgo |
| 17 | **No cumple** | sin job de SageMaker ni deploy: lo gestiona otra persona; la UI dice "entrenamiento local" |
| 18, 19 | Diferido | no hay registros comparables reales ni historial |
| 20 | Cumple | este informe |

## Riesgos y límites

- **SageMaker (requisito del Reto 1) sin evidencia:** el modelo salió de `vitalgraph-train` local; `sagemaker-train.ps1` nunca se ejecutó. Bloqueante de entrega, no de UI.
- **Puntaje del caso estrella basado en ruido** hasta cambiar el detector (ver arriba).
- **E2E:** la primera corrida tras compilar el backend puede agotar 10 s (compilación en frío); en repetición pasa.
- **Sin medir:** latencia real de interacción en el navegador, lectores de pantalla, CloudFront/CSP/`/api/*` en AWS real, Bedrock (siempre se vio `template`).
- Inspector largo (5 tarjetas altas): usable, pero es la zona con más margen de compactación.

## Pendientes priorizados

1. SageMaker (job real, ARN y hash en `COSTS.md`) y deploy con smoke test (compañero).
2. Decidir el detector R (reentrenar) y el umbral 0,753 vs 0,60.
3. Video ≤ 5 min y repo público antes del 14-dic 23:59 (UTC-6).
4. Clic en un pico → selecciona la tarjeta (UX-07), e2e de UX-08/13.
5. Diferido: carga real de archivos, historial, comparación por opacidad, tema claro.
