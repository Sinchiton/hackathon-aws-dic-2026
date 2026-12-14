# Handoff Fase 2 — AWS (para quien despliega)

Estado: `main` = `develop` (tag `h6-focus`). Esta máquina **no tiene credenciales AWS**; todo lo de abajo lo verifica quien las tiene.
No se pasa al Paid plan sin autorización. Objetivo de desembolso: US$0 (tope absoluto ~US$10).

## Qué es cada servicio (no confundir)

| Servicio | Rol |
| --- | --- |
| SageMaker | **Entrena** el modelo predictivo de FA y deja el artefacto (`model.json`). No se llama en cada consulta. |
| Lambda Rust | **Infiere** (RR, puntaje, compuerta de integridad) y **arma evidencias** con ese artefacto. |
| Bedrock (Converse) | **Interpreta y conversa** solo sobre hechos ya calculados. No calcula, no diagnostica, no cambia resultados. |

## Evidencia exigida (pegar en `docs/audit/DEPLOYS.md` y `COSTS.md`)

1. **Training Job de SageMaker completado**: ARN, estado final, instancia, duración, URI S3 del artefacto, versión del modelo, SHA-256 del artefacto, procedencia (entrada = `features.csv` del pipeline Rust o contenedor propio), costo. Sin endpoint permanente.
2. **Una invocación real de Bedrock Converse**: región, **id exacto del modelo** (`aws bedrock list-foundation-models`), tokens de entrada/salida, latencia. Modelo ligero.
3. **Deploy**: Lambda arm64 + API Gateway HTTP API + S3 privado + CloudFront (OAC); URL pública; smoke test (HTTPS, redirección, `/api/health`, casos, 404, POST).
4. **Permisos mínimos y límites**: rol de Lambda con `bedrock:InvokeModel` solo del modelo elegido, throttling por ruta, concurrencia reservada, `max_tokens` (400), alarma de presupuesto (US$5 y US$10).

## Pedido inmediato

- **Desplegar `h6-focus` ya** (primer despliegue funcional) para validar CSP, rutas `/api/*`, cabeceras y 404 antes de sumar rutas. Dejar la URL.
- Coordinar `infra/template.yaml` con `feature/aws-deploy-guards` (esa rama no se pisa): rutas nuevas `POST /api/analyze` (cuerpo ≤ 96 KB) y `POST /api/chat` (timeout ~12 s, throttling bajo), variables `VITALGRAPH_UPLOAD_MODE=catalog`, `VITALGRAPH_SIGNING_KEY` (secreto generado por despliegue; **nunca** en el repo), `BEDROCK_MODEL_ID`.
- Contrato exacto: `docs/design/API_FASE2.md`.

## Qué cambia en el modelo (avisar antes de desplegar)

Se agrega una **compuerta de integridad** (abstención `insufficient_beats`) y, si hay tiempo, calibración y reentrenamiento. Si el `model.json` cambia, el job de SageMaker debe usar el artefacto/entrada nuevos y registrar su checksum.
La UI dice "entrenamiento local" hasta que exista el job real.
