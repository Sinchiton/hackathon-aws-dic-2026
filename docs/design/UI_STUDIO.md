# UI "Clinical Studio": especificación (v0.1, 2026-12-13)

Objetivo: que la inteligencia de VitalGraph se **comprenda, inspeccione y demuestre** en un vistazo. Esto es una reestructura del frontend;
no cambia modelo, métricas ni contratos de la API. Línea base: tag `pre-studio`. Alcance de entrega: sección "Entra / Difiere".

## Principios

1. Una pantalla: resultado y acción arriba, visor ECG al centro, inspector de evidencias a la derecha. Lo secundario va plegado.
2. Nada inventado: cada valor mostrado sale de la respuesta de la API (observaciones, contribuciones, fuentes). Sin dato → no se muestra.
3. Un solo aviso permanente: "Solo investigación; no es diagnóstico." Sin repeticiones.
4. Todo en español. Color nunca es el único canal (ícono + texto).
5. Zoom, paneo, capas y selección son **locales**: cero peticiones adicionales.

## Layout

- ≥1280 px: grilla `[principal | inspector 380 px]`; el inspector tiene scroll propio. Header compacto (marca, selector de caso, estado API).
- <900 px: una columna; el visor primero, el inspector debajo. Sin scroll horizontal general.
- Ficha del modelo, fuentes y "Detalle técnico" van plegados (`<details>`), accesibles por teclado.

## Estados del resultado (AnalysisSummary)

| Estado | Condición (de la API) | Texto principal | Siguiente acción |
| --- | --- | --- | --- |
| Señalado | `recommendation.action = REVIEW` | Patrón compatible con FA señalado | Revisión humana del trazado |
| No señalado | `ROUTINE_REVIEW` | Patrón no señalado por el modelo | Revisión de rutina; no descarta enfermedad |
| Indeterminado | `INDETERMINATE` | Resultado indeterminado | Revisión humana |
| Abstención | `abstain_reason` presente / `REACQUIRE_FOR_REVIEW` | Calidad de señal insuficiente: sin conclusión | Readquirir la señal |
| Error | falla de red o 5xx con fallback activo | Servicio no disponible: datos de ejemplo | Reintentar; el banner no se oculta |
| Cargando | petición en curso | Analizando… | — |

El puntaje se rotula "puntaje del modelo (no calibrado)": nunca porcentaje, probabilidad ni confianza. Con abstención no se muestra puntaje.

## Visor ECG

Datos: `signal[]` (mV, ganancia WFDB 1000/mV desde `ingest`), `exam.modality.sampling_hz`, observaciones `r_peak` (muestra) y `rr_interval` (s, con `locator`).
Funciones: zoom temporal (rueda, botones, `+`/`-`), paneo (arrastre, flechas), reset (`0`), cursor con tiempo y amplitud, capas (picos R · intervalos RR ·
ventana de evidencia), selección de evidencia por mouse y teclado. Submuestreo min/max conservando extremos.
No se dibujan regiones de "calidad limitada" (el algoritmo no las emite) ni atribuciones locales de características globales: las 5 medidas de
variabilidad usan todo el tramo R→R y se rotulan "intervalo usado en la medición".

## Inspector de evidencias

Nombres y definiciones **verificados contra `crates/exam-ecg/src/metrics.rs`**:

| Código | Nombre en pantalla | Definición real | Unidad |
| --- | --- | --- | --- |
| `mean_rr_seconds` | Intervalo medio entre latidos | media de los intervalos RR | s |
| `sdnn_seconds` | Variabilidad de intervalos | desviación estándar muestral (n−1) de los RR | s |
| `rmssd_seconds` | Diferencias sucesivas | raíz de la media de las diferencias² entre RR consecutivos | s |
| `coefficient_of_variation` | Variabilidad relativa | sdnn / media RR | razón (sin unidad) |
| `pnn50` | Pares con cambio > 50 ms | fracción (0–1) de diferencias consecutivas con \|Δ\| > 0,05 s | fracción (no %) |

Cada ítem: nombre, valor y unidad (observación enlazada por `observation_id`), dirección (a favor / en contra / incierta), magnitud (logit = peso × valor
estandarizado, barra), clase "FA (A)", localización, limitaciones, fuente y "Detalle técnico". Tipos: **medición** y **contribución del modelo**.
Una contribución positiva no es un criterio médico confirmatorio. La **evidencia clínica** solo vive en el panel de Literatura.

## Literatura

Campos: título, organización/revista, año, DOI/URL, sección, relación con el hallazgo, limitaciones, estado (`verificada` | `pendiente`).
Solo se marca `verificada` tras comprobar el DOI y el título. Texto fijo: "contexto del hallazgo; no valida este modelo". No se copia contenido de guías.

## Bedrock

Si responde, narra únicamente con mediciones, resultado, limitaciones y fuentes del propio contexto; no cambia la predicción ni crea mediciones.
Si falla, plantilla determinista. El origen (Bedrock / plantilla) solo se muestra si la API lo informa.

## Tokens (oscuro por defecto; claro después sin duplicar componentes)

`background #0B111B · surface #142131 · border #304358 · primary #78DBC5 · warning #F0BD75 · error #E58A8A · information #8FBFE8 · foreground #EEF4FA · muted #AABBCD`.
Definidos como variables CSS en `web/src/styles/tokens.css`; los componentes no usan colores literales. Contraste medido con script (WCAG: ≥4,5:1 texto, ≥3:1 UI).

## Registro de renderers

`ExamRenderer` elige por `exam.modality.name`/`exam.kind`. ECG es el único funcional; imagen, tabla y texto aparecen como "futuro" sin simular nada.

## Entra / Difiere

Entra: tokens, shell + grilla, resultado con 6 estados, visor ECG, inspector, fuentes, ficha del modelo plegada, fallback visible, pruebas.
Difiere (pendiente, no simulado): tema claro completo, renderers no ECG, regiones de calidad local, WASM, chat conversacional, literatura de texto completo.

## Aceptación

Los 3 casos de punta a punta · resultado y acción comprensibles sin abrir la ficha · selección de evidencia mueve el visor · sin datos inventados ·
1366×768, 1920×1080 y móvil sin desborde horizontal · 0 peticiones por zoom/selección · typecheck, tests, build y e2e verdes · el deploy usa la API real.
