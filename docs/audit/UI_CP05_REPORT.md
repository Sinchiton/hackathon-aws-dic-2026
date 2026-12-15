# UI CP05 — Mitad frontend / UX

Fecha: 2026-12-14. Base: `a748314` (`develop`). Alcance: `web/`. Estado por ítem:
**Implementado** (en `develop`) · **Probado local** (comando real) · **Comprobado en AWS** · **Pendiente**.

## 1. Causas comprobadas (CP0-front)

| # | Síntoma | Causa comprobada | Estado |
|---|---|---|---|
| 1 | Copiloto sin escritura/envío | `CopilotThread.tsx:69` `disabled={!canAsk \|\| state.pending}`; `canAsk` (`:23`) exige `data.analysis_token`. Sin token no se podía ni escribir ni enviar. | Corregido |
| 2 | "Sin contexto firmado" | El token lo emite solo `crates/api/src/cases.rs:29` (`analyze_record`). El front no lo pierde (`client.ts:100`, `useAnalysisFlow.ts:120` guardan el JSON crudo); los fixtures (`source:'fixture'`) nunca lo traen. **No se confirmó** que `/api/analyze` lo devuelva en un upload real. | Pendiente (Visca, §4) |
| 3 | Sin conversación continua | `useCopilotThread.ts:55-58` hacía `reset` al cambiar `data.id`/`focusId`/`sectionContext`. Además `InspectorTabs.tsx:68` remontaba el panel con cada selección (la `key` incluía la selección). Hallado por el smoke, no por lectura. | Corregido (solo UI; sin `conversation_token`) |
| 3b | Límite | `CopilotThread.tsx:22` fijaba 300 y `maxLength` truncaba al pegar; el prefijo del tramo descontaba del límite. El servidor rechaza > 300 (`chat_tests.rs`). | Corregido (bloquea y explica); subir a 2000 es de Visca |
| 4 | Botón "Preguntar" cortado | Pie del formulario sin `flex-wrap` ni `flex-shrink:0`. | Corregido; no verificado visualmente por viewport |
| 5 | Códigos internos | Los compone el front (`AnalysisSummary`, `AbstentionBanner`, `RecommendationCard`, `evidence.ts`). Las afirmaciones de evidencia del servidor traen `mean_rr_seconds` etc. en texto libre. | Corregido con `clinicalLanguage.ts` |
| 6/7 | Segmentos sin explicar | `SectionStrip.tsx`: leyenda `aria-hidden` de tres palabras. La franja ya era proporcional (`left/width` por muestras). | Corregido (leyenda real) |
| 8 | Caso irregular, detección insuficiente | Es del detector (Visca). La UI explica el motivo sin convertirlo en diagnóstico. | Informativo |
| 9 | Panel derecho desaparece | `.inspector-column` tenía `max-height` y scroll pero no `position: sticky`. | Corregido y medido |
| 10 | Detalle técnico ocupa mucho | Ya nacía cerrado (`<details>`). | Sin cambio |
| 11 | `review_status` de referencias | Solo existe `DOI_VERIFICADO` (`evidence.ts:sourceStatus`). El contrato v2 aún no llegó. | Pendiente (P1) |

## 2. Cambios y commits (`develop`)

| Commit | Cambio |
|---|---|
| `6856748` | Composer escribible, borrador restaurado, límite sin truncado, hilo no se borra por tramo, pie sin corte |
| `fa0f900` | `clinicalLanguage.ts` (+ test); resultado compacto; abstención por motivo real |
| `ec4aa3c` | Leyenda de tramos con reglas reales; Anterior/Siguiente; números sin superposición |
| `35dc6e3` | Inspector `sticky`; `API_TARGET` configurable en `vite.config.ts` |
| `b7d2c13` | Hilo por análisis, `key` estable del panel del copiloto |

Archivos principales: `web/src/clinicalLanguage.ts`, `AnalysisSummary.tsx`, `AbstentionBanner.tsx`,
`RecommendationCard.tsx`, `evidence.ts`, `EvidenceInspector.tsx`, `SectionDetail.tsx`,
`InspectorTabs.tsx`, `copilot/{CopilotThread.tsx,useCopilotThread.ts}`, `exam/SectionStrip.tsx`,
`styles/{copilot,focus,layout,components}.css`, `vite.config.ts`.

## 3. Pruebas reales

- `pnpm typecheck` OK y `pnpm test` **63/63** en el último merge; `scripts/verify-line-limit.ps1` OK.
- `responsive-audit.mjs` (vite local con proxy a la API de producción): 0 fallos a 1920×1080, 1536×864,
  1366×768, 1024×768, 768×1024, 390×844, 320×700 y zoom 125 %. Zoom 150 %: 0 fallos aislado; en la
  corrida completa Chrome cayó con "Page crashed" (acumulado; no se descarta un problema de memoria).
  Solo mide overflow horizontal. **No hay corrida "antes"** ni capturas guardadas
  (`cp05-before/` y `cp05-after/` no existen en el repo).
- Smoke real (Playwright + Chrome, vite local → API desplegada con Bedrock, caso `case-af-clean-1`):
  textarea habilitado; Shift+Enter inserta salto; 301 caracteres bloquea el envío y conserva el texto;
  Enter → `POST /api/chat` 200 en 1,8 s; el hilo conserva 3 mensajes tras elegir un tramo y tras ir a
  Hallazgos y volver; segundo turno (5 mensajes) con el contexto del tramo; otro caso arranca con 0;
  volver al original recupera 5; seleccionar un tramo no genera ninguna petición.
- Specs e2e (`web/e2e/*.spec.ts`, 28 tests) con un config temporal: vite dev + proxy a la API desplegada +
  Chrome instalado. **No** se usó el `playwright.config.ts` oficial (levanta `cargo lambda watch` y
  `pnpm preview`, que exigen build). Primera corrida: 13 OK / 15 fallos. Causas: 14 eran los títulos del
  resultado que CP05 cambió a propósito (se actualizaron los specs) y 1 (`fase2:71`, `/api/health` ×2) es un
  artefacto de `StrictMode` en vite dev, **no** una regresión confirmada: hay que repetirlo contra
  `pnpm preview`. Segunda corrida: 25 OK / 3 fallos (la acción de abstención por `insufficient_beats`,
  el mismo `fase2:71`, y `workspace 1920px`, que pasa aislado: intermitente). Tras corregir la aserción de
  abstención, esa pasa aislada. **No se repitió la suite completa tras el último ajuste.**
  Los specs usaron datos de la API desplegada, no los de la API local para la que se escribieron.
- La suite sobreescribe PNG versionados en `docs/audit/ui-focus-*.png`; se commitearon refrescados. La
  captura `ui-focus-result-1366.png` muestra el resultado compacto, la leyenda y los botones
  Anterior/Siguiente; el panel del copiloto no sale en ella.

## 4. Pendiente y riesgos

- **No desplegado.** La URL pública sirve el build anterior; el deploy es de Visca (`scripts/deploy.ps1`).
  Nada de este reporte está "comprobado en AWS" salvo que el smoke usó la API desplegada.
- Sin implementar: `conversation_token`, `explain_level`, `suggested_actions` (contrato v2 / `CHAT_V2.md` no
  existe aún), cancelar/reintentar con UI propia, "conversación nueva", estados de chat completos (§9.7),
  inspector individual del segmento, `scope` por evidencia, pestaña Literatura con `review_status`, guía
  de lectura, modo expandido, descarte de respuesta tardía por `analysis_id` más allá del abort al desmontar.
- Voseo: se barrió `web/src` (mensajes de error, upload, home, validación, etiqueta "Tú"); no se revisaron
  `web/public/` ni textos que llegan del servidor.
- Peticiones a Visca: `analysis_token` en `/api/analyze` (upload), límite > 300, `scope` y metadatos de fuente.
- Texto de Bedrock: la respuesta del smoke dice "evaluado la **probabilidad** de fibrilación auricular" y a
  la vez que el score no es una probabilidad calibrada; contradice §9.3. Es del backend.
- El `model_id` dentro de los hechos firmados es `vitalgraph-logistic-local` mientras `/api/health` reporta
  el modelo de SageMaker r007; Visca debe confirmarlo.
- Dos caídas de Chrome por capturas `fullPage` seguidas: correr el audit por viewport.
