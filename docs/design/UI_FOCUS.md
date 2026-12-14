# UI "VitalGraph Focus": especificación (v0.1, 2026-12-13)

Continúa `UI_STUDIO.md` (workspace, inspector, tokens: ya integrados). Línea base: tag `h5-studio`. No cambia modelo ni contratos de la API.
Criterios de aceptación: `specs/UX_ACCEPTANCE.md`. Skill: `.claude/skills/vitalgraph-frontend/SKILL.md`.

## Qué agrega

El producto hoy entra directo a un resultado. Falta el **recorrido** y un visor con **foco + contexto**.
Estética: sobria y clínica; la parte "cinematográfica" vive solo en inicio y transiciones, nunca en el workspace.

## Recorrido (máquina de estados, sin librería de rutas)

```text
home ──► intake ──► validating ──► analyzing ──► result
  ▲         │            │            │  ├──► abstained (resultado con abstención)
  └─────────┴────────────┴────────────┴──┴──► error ──(reintentar)──► analyzing
result ──► intake  ("Nuevo análisis" / "Volver a casos")
```

| Pantalla | Contenido real | Prohibido |
| --- | --- | --- |
| `home` | Propósito, CTA "Nuevo análisis", "Explorar casos de demostración", aviso "Solo investigación; no es diagnóstico." legible, fondo CSS/SVG estático | Intro bloqueante, 3D, partículas, anunciar modalidades como funcionales |
| `intake` | Modalidades desde `exam/registry` (ECG disponible; imagen/tabla/texto "Expansión prevista", deshabilitadas); casos públicos permitidos (`ALLOWED_CASE_IDS`) con registro de origen, Hz, duración, atribución | Subida de archivos (no hay lector `.mat/.hea` en la API pública), aceptar CSV/PDF/imagen |
| `validating` | Resumen verificable del caso elegido: id, modalidad, derivación, frecuencia, unidad, aviso "solo datos públicos o sintéticos; sin datos personales"; botón "Analizar examen" | Validaciones que no se ejecutan |
| `analyzing` | Indicador **indeterminado** "Analizando examen" (la API es atómica), botón "Cancelar espera" (`AbortController`), sin porcentajes ni etapas inventadas | Barras de progreso falsas, retrasos artificiales |
| `result` | Workspace (abajo). Foco al encabezado del resultado | Datos de ejemplo bajo "Analizando" |
| `error` | Mensaje, "Reintentar", "Volver a casos"; si hay datos de ejemplo se rotulan como tales | Resultado de modelo inventado |

Reglas: id de petición incremental; una respuesta de un caso anterior **no** sobrescribe el activo (UX-05). El estado vive en `App.tsx` (+ `location.hash` para atrás/adelante). `prefers-reduced-motion` desactiva transiciones no esenciales.

## Workspace

Franja de resultado compacta arriba (título, siguiente acción, calidad, "puntaje del modelo (no calibrado)"; la explicación automática va plegada).
Centro: Focus Viewer. Derecha: inspector con pestañas **Hallazgos** y **Literatura** (la ficha del modelo queda plegada al pie del inspector). "Copiloto" no se muestra (no existe).
Un solo scroll por región: la página no genera dos barras; el inspector scrollea dentro de su columna en escritorio (≥1100 px) y todo apila en móvil.

## Focus Viewer

Sobre `exam/EcgViewer`: tres elementos independientes que comparten un único `range` (muestras).

| Elemento | Descripción |
| --- | --- |
| Vista general | Registro completo con envolvente min/max por píxel (`downsampleVisible`), atenuada (opacidad 0,35–0,45); muestra **dónde** está la ventana |
| Ventana de foco | Rectángulo sobre la vista general: arrastrable, redimensionable por bordes, teclado (←/→ mueve, +/− cambia ancho), etiquetas "desde–hasta s" |
| Detalle | Trazo de alta resolución del rango activo con muestras originales; zoom, paneo, reset, capas (picos R, intervalos RR, ventana de evidencia) ya existentes |

Seleccionar una evidencia mueve la ventana a su intervalo. Evidencia **global** (medida sobre todo el registro) se rotula "Medida global" y no dibuja una lesión.
La reducción es solo visual; las mediciones usan las muestras originales. Cero peticiones por interacción (se verifica en e2e).

## Aviso de latidos detectados (gate honesto, sin tocar el modelo)

Caso A03081 (`case-irregular`): ~21 latidos visibles, 3 picos detectados y los tres en la ráfaga de ruido final (`R_PEAK_AUDIT.md`). La UI lo expone con datos de la respuesta:

- `densidad = picos R / duración (s)`. Aviso "Pocos latidos detectados: el puntaje puede no ser representativo" si `densidad < 0,3 picos/s` (un pico cada >3,3 s) **o** si todos los picos caen en el último 20 % del registro.
- Umbrales de **ingeniería, no clínicos**; se declaran en el panel de detalle. Es un aviso, no un cambio de predicción ni de abstención.
- Función pura y testeada en `web/src/exam/beatQuality.ts`.

## Literatura

Cada evidencia enlaza a sus `source_ids` (pestaña Literatura carga bajo demanda). Se distingue dataset vs guía, y "DOI verificado · contenido y sección no revisados". Sin texto de guías.

## Entra / Difiere

| Entra (P0) | Difiere (documentado, no simulado) |
| --- | --- |
| Inicio, intake de casos públicos, validación, procesamiento indeterminado, error/reintento, nuevo análisis | Carga real de archivos, lector `.mat/.hea` público |
| Resultado compacto, Focus Viewer, pestañas, aviso de latidos | Historial de sesión y comparación por opacidad (P1: no hay registros comparables reales) |
| Ficha: "entrenamiento local" hasta que exista un job SageMaker real | Copiloto conversacional, informes, tema claro, modalidades no ECG |

## Riesgos conocidos

- El puntaje 0,93 del caso irregular sale de picos en ruido hasta que se cambie el detector (decisión posterior; no se retoca el modelo aquí).
- SageMaker y deploy los gestiona otra persona; la UI no afirma entrenamiento en SageMaker sin evidencia.
