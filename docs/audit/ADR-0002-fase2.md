# ADR-0002 — Fase 2: integridad, subida por catálogo, token firmado y dependencias

- Estado: **aceptado** (2026-12-13, decisión del usuario en la spec "Fase 2 revisada").

## Decisiones

1. **Compuerta de integridad en el backend** (no solo UI): si las features RR no son válidas (pocos latidos, picos concentrados, RR incoherentes) el sistema se abstiene (`insufficient_beats`). Los criterios se fijan con train+validation; el test final no se usa para ajustar.
2. **Subida en modo catálogo**: la URL pública solo analiza pares `.hea+.mat` cuyo SHA-256 está en `data/catalog/public_records.json`. El modo abierto es solo local. No se confía en un aviso para impedir datos personales.
3. **Copiloto con contexto firmado**: `analysis_token` HMAC-SHA256 con expiración; el cliente no aporta cifras. Salida estructurada validada; si Bedrock falla se declara indisponible (no se maquilla con plantilla).
4. **Dependencias nuevas** (ligeras, justificadas): `hmac` (firma del token; `sha2` ya está), `base64` (cuerpo de `/analyze` y token). Nada pesado; sin Python en backend.

## Alternativas descartadas

| Opción | Por qué no |
| --- | --- |
| Subida abierta con aviso de privacidad | Un aviso no impide enviar información personal |
| Que el cliente envíe los hechos al chat | Cifras clínicas arbitrarias no verificables |
| Sesión en servidor (DynamoDB) para el contexto | Infraestructura permanente y costo; el token firmado es stateless |
| Reentrenar de entrada | Cambia métricas y artefacto; primero compuerta (reversible) |

## Riesgos

El token expira (UX: reanalizar); la clave de firma debe existir en el despliegue; la compuerta reduce la cobertura (se reporta el impacto).
