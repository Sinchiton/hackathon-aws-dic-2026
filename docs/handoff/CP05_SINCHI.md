# CP05 · Handoff de backend a Sinchi

El candidato vive en el worktree `feature/cp05-backend`. `16be203` publicó el esquema inicial y el worktree contiene la implementación y las precisiones del contrato. Producción sigue en CP04 con chat v1. Este handoff prepara la coordinación local entre los dos worktrees.

## Contrato que puede usar el frontend

La [especificación v2](../../specs/CHAT_V2.md) contiene el esquema y la tabla de errores. Para probarlo, usar el mock de Sinchi o la API candidata en loopback. Enviar `POST /api/chat` con JSON en el mismo origen.

```json
{
  "analysis_token": "<token entregado por el caso o la carga>",
  "conversation_token": null,
  "question": "¿Qué limita esta medición?",
  "focus_evidence_id": null,
  "focus_interval": null,
  "explain_level": "professional"
}
```

- `explain_level` activa v2 y acepta `professional` o `plain`. La pregunta admite hasta 2.000 caracteres. El cuerpo v2 admite hasta 32 KiB y el token de análisis hasta 12 KiB.
- En el segundo turno, enviar el `conversation_token` de la respuesta anterior y el token del mismo análisis. En un análisis distinto, empezar con `conversation_token: null`. La sesión dura hasta 15 minutos desde el análisis y el servidor conserva los dos pares previos más recientes.
- Leer `analysis_id`, `conversation_id`, `message_id`, `origin`, `status`, el texto, los IDs, las limitaciones, `suggested_actions[]` y `usage`. En `focus_evidence`, usar un ID existente del análisis. `show_measurements`, `show_limitations` y `clear_selection` llevan `id: ""`. En `open_source`, usar un ID de fuente vinculada a la evidencia. La acción de intervalo sigue reservada.
- Ante `token_expired`, conservar el borrador y volver a solicitar el caso o reanalizar la carga. Ante `conversation_expired`, conservar el borrador e iniciar una conversación nueva. Ramificar por `error` y probar también la conservación del borrador ante fallos de envío. Para fuentes, comprobar que la interfaz distingue `identity_verified` de `content_reviewed`.

## Cuatro decisiones sobre `focus_interval`

1. ¿El número identifica observaciones `rr_interval` en orden de muestra o las posiciones de la barra de tramos, incluidas sus ventanas de respaldo?
2. ¿La numeración empieza en cero o en uno? Enviar un ejemplo con el primer intervalo y la correspondencia explícita «tramo visible → ID de observación → valor enviado» para A07042.
3. ¿Qué envía el visor al seleccionar una ventana de dos segundos sin observación R‑R, o al limpiar la selección? ¿En ambos casos corresponde `null`?
4. ¿Qué valor debe llevar `suggested_actions[].id` en una acción `focus_interval`: el índice como texto, `observation.id` u otro identificador estable?

El visor actual construye tramos a partir de observaciones R‑R ordenadas por muestra, muestra etiquetas desde uno y usa ventanas de dos segundos cuando faltan esas observaciones. Los 24 tramos de A07042 pertenecen a ese registro. Hasta acordar el selector, enviar `focus_interval: null` y navegar con `focus_evidence_id`. Un valor numérico devuelve HTTP 400 con `invalid_request` en el candidato.

## Smoke local del compositor

1. Abrir la rama de frontend CP05 con el mock v2 y habilitar `capabilities.chat` en `/api/health`. Abrir DevTools → **Network**, activar **Preserve log** e identificar `/api/health`, `/api/cases/*`, `/api/analyze` y `/api/chat`. Anotar el SHA de la web y si el backend es mock o candidato local. El mock debe incluir un token ficticio de análisis en las respuestas de caso y carga.
2. Abrir el caso de catálogo `case-af-clean-1` y entrar a **Copiloto**. Verificar que **Tu pregunta** permite escribir. Enviar «¿Qué limita esta medición?» con **Preguntar**. Confirmar una sola solicitud, una respuesta visible y vuelta del formulario a estado editable. Repetir desde un análisis nuevo con **Enter**, y comprobar que **Shift+Enter** agrega una línea sin solicitar la API.
3. Abrir la carga y elegir los dos archivos originales `web/public/samples/A07042.hea` y `A07042.mat`, conservando los bytes del encabezado. Confirmar HTTP 200 en `/api/analyze` y anotar únicamente si está presente `analysis_token`. Abrir **Copiloto** inmediatamente y repetir la pregunta. Así se aísla una diferencia entre catálogo y carga.
4. Dentro del resultado de carga, seleccionar un tramo y una ficha de evidencia real. Enviar «¿Por qué importa esa medición?» como continuación. Confirmar que la solicitud usa el token previo de conversación y que conserva `focus_interval: null`. Probar una respuesta con `focus_evidence` y comprobar que la acción vuelve a la evidencia esperada. Al cambiar de análisis, el próximo turno debe empezar sin reutilizar el token de conversación anterior.
5. En el mock, repetir un envío con `401 token_expired` y otro con `502 response_rejected`. Registrar si queda el borrador, si el formulario sale del estado pendiente y qué ocurre al reintentar. Probar también que con chat activo y sin token de análisis aparece la indicación de falta de contexto firmado y se bloquea el envío.

### Cómo registrar el primer fallo

| Observación | Primer dato que ayuda a aislarla |
| --- | --- |
| Formulario ausente o deshabilitado | `capabilities.chat`, presencia de token, caso/carga y estado visible del compositor |
| El botón o Enter parece enviar y no aparece una solicitud | Método de envío, foco y texto visible del error o estado pendiente |
| La solicitud devuelve error | Ruta, estado HTTP, `error` devuelto y presencia de los campos de token, sin sus valores |
| La solicitud da HTTP 200 y el chat no aparece o se bloquea | `status`, `origin`, acción y estado del formulario tras recibir la respuesta |

Compartir el SHA del frontend, navegador, caso o flujo de carga, pasos exactos y la primera fila que corresponda. Usar solo datos públicos de ejemplo. Omitir valores de tokens, cuerpos de solicitudes, archivos ECG y HAR sin sanear. La causa del fallo del compositor sigue abierta. La carga pública A07042 sí produjo token en los sondeos de API. [Evidencia del backend](../audit/CP05_BACKEND_AUDIT.md).

Una vez reproducido con mock, repetir el camino ganador contra el candidato local. Ya existe evidencia de cuatro turnos v2 con Nova Lite desde loopback. El smoke conjunto de navegador sobre un stack actualizado y el repaso de firma y rollback quedan para la ventana de integración acordada.

## Resultado del smoke local del compositor

El 14 de diciembre se ejecutaron los recorridos de catálogo y carga en Edge headless 159.0.4402.55 con Playwright. Se usó una copia aislada de `web/` del worktree `feature/cp05-backend` en `16be203`, con el mismo frontend que `a748314`. Entre las ramas y worktrees locales disponibles no figuraba un frontend CP05 de Sinchi. El mock interceptó la API en loopback y bloqueó los demás orígenes. Toda respuesta usó datos y tokens ficticios.

**Primer fallo reproducible.** Abrir `case-af-clean-1`, entrar en **Copiloto** y enviar «¿Qué limita esta medición?» con **Preguntar**. Repetir después de cargar los archivos públicos originales A07042 y enviar con **Enter**. En ambos flujos, el mock respondió HTTP 200 y entregó un token al obtener el análisis. Verificó también que la carga conservaba los bytes de los dos archivos. Ante la primera pregunta, el cliente envió únicamente `analysis_token` y `question`. El mock estricto respondió HTTP 400 `invalid_request` porque el cliente todavía no activa v2 con `explain_level` ni envía el selector nulo. El compositor mostró «La pregunta debe tener entre 1 y 300 caracteres.» y vació el borrador. Este rechazo corresponde al mock estricto. La API candidata negocia v1 si falta `explain_level`.

En una segunda pasada, el adaptador de prueba añadió `explain_level: "professional"` y `focus_interval: null` antes de entregar la petición al mock. Ambos flujos mostraron la primera respuesta v2. El cliente omitió `conversation_token` en el segundo turno y no presentó el botón «Ubicar evidencia sugerida» de `suggested_actions[]`. Con un tramo seleccionado y HTTP 502 `response_rejected` simulado, el borrador quedó vacío. **Reintentar** volvió a enviar la pregunta con un solo prefijo de tramo y recibió HTTP 200 en ambos flujos.

El runner local `cp05-compositor-smoke.mjs` y su salida saneada `cp05-compositor-smoke.json` quedaron en `E:\HackathonAWS\validacion-d19b5a0`. La siguiente validación corresponde al frontend CP05 de Sinchi cuando esté disponible para coordinación. La ejecución fue local y el código de la aplicación quedó intacto.
