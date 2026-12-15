# CP UI-04 · Reestructuración visual Clinical Light y responsive

Fecha: 2026-12-14. Rama de trabajo: `feature/r022-shell` (integra r022c-workspace y r022d-lens).
Referencia de composición: `VitalGraph_UI_Light.html` (no se copió su JS ni sus datos sintéticos).

## 1. Causas reales de los problemas visuales

No era un bug de CSS suelto: era el diseño anterior aplicado de forma coherente.

| Síntoma | Causa verificada |
| --- | --- |
| Marrón/oscuro y serif | `tokens.css` con `#191516` y fuentes Cormorant Garamond/Aleo; `layout.css` forzaba serif en h1–h3 |
| Pantallas con cajas gigantes | un único `.journey-content` envolvía todas las rutas; la carga quedaba después de 5 tarjetas grandes |
| Panel derecho largo | inspector con acordeones apilados y Copiloto siempre montado, con formulario aunque el chat estuviera apagado |
| Desborde con la literatura abierta (1920 px, scrollWidth 1942) | `.source-badges` en la misma fila que el título, sin `flex-wrap` ni `min-width:0` |
| `home-backdrop` salía 10–72 px del viewport | SVG decorativo con ancho mayor al contenedor |
| "Clase de referencia: ODC-By 1.0" | `web/src/fixtures.ts` ponía una licencia en `reference_class`; la UI la mostraba como clase |
| Etiquetas del visor de tamaño variable | texto dentro del SVG escalado por `viewBox` |

## 2. Cambios

- **Tokens** (`styles/tokens.css`): Clinical Light exacto de la especificación; alias para no tocar decenas de reglas; sin marrón.
- **Fuentes**: pila del sistema (`--font-sans`, Inter si está instalada); mono solo para ids y mediciones. Se borraron `fonts.css` y las 8 woff2 con sus licencias.
- **AppShell** (`components/AppShell.tsx`, `styles/shell.css`): nav lateral plegable, riel de iconos < 1250 px, barra superior < 600 px, cabecera de 56 px con migas y "Nuevo análisis" siempre visible.
- **Inicio**: héroe claro, trazo ECG ilustrativo (rotulado como no real), fila multimodal (ECG disponible; el resto "Próximamente").
- **Nuevo análisis**: modalidad primero; dos columnas (A carga + ejemplos, B tabla de casos con nombre, id, examen, fuente y "Analizar"); una columna en móvil. Atribución ODC-By una sola vez; la etiqueta del dataset va separada de la licencia.
- **Validación / Procesamiento / Error**: compactos; sin porcentajes ni etapas inventadas; solo metadatos realmente conocidos.
- **Resultado**: franja con qué encontró, siguiente acción, calidad y limitación esencial; RawScore, enums y ficha del modelo pasaron a "Detalle técnico".
- **Inspector**: 3 pestañas accesibles (flechas, Home/End) Hallazgos / Literatura / Copiloto; literatura con título a ancho completo y meta que envuelve. Copiloto sin chat: mensaje compacto, sin formulario ni sello Bedrock.
- **Focus Lens**: selector con borde fino, relleno translúcido y agarraderas; señal general atenuada; rango visible como texto HTML; zoom/pan con `requestAnimationFrame`; detalle de alto proporcionado; etiquetas numéricas de tramos ocultas en móvil (se conserva `aria-label`).
- **Harness** `web/e2e/responsive-audit.mjs` y skill `vitalgraph-frontend` §10 actualizada.

## 3. Verificación (resultados reales)

- `node web/scripts/contrast.mjs`: 14 pares AA OK.
- `tsc --noEmit`: OK. `vitest`: 18 archivos, 58 tests OK.
- `verify-line-limit.ps1`: OK (369 archivos). `git diff --check`: solo CR de archivos CRLF preexistentes.
- **Overflow** (`scrollWidth <= clientWidth + 1`, además de listar elementos fuera de caja): 1920×1080, 1536×864, 1366×768, 1024×768, 768×1024, 390×844, 320×700 y zoom 125 % / 150 % emulado (viewport 1093×614 y 911×512): **0 fallos**.
  Escenarios: inicio, nuevo análisis, validación, procesamiento (red retrasada), error (red abortada), resultado de 5 casos (predicción, abstención, ruidoso, normal, falso negativo), 3 pestañas, acordeones expandidos, 3 tramos por caso, cambio de caso. Cero errores de página.
  Antes de las correcciones el mismo harness **sí detectó** el desborde de literatura a 1920 px (1942 > 1920).
- Capturas antes/después en `docs/audit/ui04/` (`before-*` / `after-*`, 1366 y 390).

## 4. Bundle (build a carpeta temporal, no versionado)

| | Antes | Después |
| --- | --- | --- |
| JS | 223 224 B (gzip 70 215) | 228 863 B (gzip 71 896) |
| CSS | 42 927 B (gzip 7 846) | 47 118 B (gzip 8 403) |
| Fuentes | 8 woff2, ~162 kB | 0 |

Total descargado en frío baja de ~240 kB a ~80 kB.

## 5. Funcionalidad conservada

Tramos RR y chat anclado (`sectionContext`, `focus_evidence_id`), ejemplos de carga con `inspectUploadPair`, procedencia SageMaker en la ficha del modelo, abstenciones, transiciones con `prefers-reduced-motion`, teclado del visor. No se tocó modelo, SageMaker, Bedrock, contratos de API, crates ni infra. Sin dependencias nuevas.

## 6. Limitaciones y lo que NO se verificó

- **No se corrió** la suite Playwright existente (`vitalgraph.spec.ts`, `fase2.spec.ts`, `upload-real.spec.ts`): exige `pnpm build` + backend y la laptop quedó sin memoria. Se actualizaron expectativas viejas de `fase2.spec.ts` (nombres de modalidad, mensaje de carga, Copiloto sin formulario) **sin ejecutarlas**; pueden requerir ajuste.
- El Copiloto con chat habilitado y respuestas reales de Bedrock **no se ejercitó** (local con `chat:false`); solo se verificó el estado apagado.
- No se verificó el aspecto bajo CloudFront/CSP real: hace falta re-sincronizar S3 e invalidar la distribución.
- Zoom 125/150 % es emulación por tamaño de viewport CSS, no zoom real del navegador.
- Medición de bundle sobre `vite build` local; no se midió rendimiento de interacción.
- El inspector usa scroll interno (`max-height`) a partir de 900 px: es un scroll anidado acotado, no se eliminó.
- El minion de journey (r022b) terminó sin cambios y sin reporte; esa parte la implementé directamente.
