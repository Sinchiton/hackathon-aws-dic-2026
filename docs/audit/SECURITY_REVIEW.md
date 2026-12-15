# Revisión de seguridad (security-baseline) — 2026-12-13

Revisión de código, plantilla y scripts del commit en `develop` al momento de escribir esto. **Nada se probó contra AWS real**:
los controles de infraestructura están verificados por lectura de la plantilla y `sam validate --lint`, no en ejecución.
Estados: `OK` con evidencia · `PEND` (requiere AWS real o red) · `N/A` con motivo.

| # | Amenaza | Estado | Evidencia / nota |
| --- | --- | --- | --- |
| 1 | API key expuesta | OK | `gitleaks detect`: sin fugas en todo el historial; sin `AKIA`/`secret`/`api_key` en `crates`, `web/src`, `infra`, `scripts`. `.env` ignorado; `.env.example` sin valores. Rol IAM para Lambda. |
| 2 | Phishing | PEND | MFA en root/IAM: lo hace el humano (checklist A). |
| 3 | Troyano | OK | Dependencias nuevas revisadas en el diff (`aws-*` oficiales, Playwright pendiente de r007). |
| 4 | Inyección SQL | N/A | No hay base de datos ni SQL. |
| 5 | Prompt injection | OK (código) | `BedrockNarrator` envía solo hechos del `EvidenceReport` (sin texto libre del usuario: no hay entrada libre), sin herramientas, temperatura 0,1, `max_tokens` ≤ 300, salida con `<`/`>`/"diagnós*"/"tratamient*" descartada → plantilla; `safe_narrate` repite el filtro en la API. Test de fallback y de salida clínica. **PEND**: Guardrails de Bedrock no configurados (costo/tiempo); mitigado por no aceptar entrada libre. |
| 6 | DDoS / denial of wallet | OK (plantilla) | HttpApi throttling 5 rps/burst 10, Lambda `ReservedConcurrentExecutions: 5`, timeout Lambda 10 s / handler 5 s / Bedrock 3 s, logs 3 días. Sin WAF (costo). |
| 7 | Endpoints ocultos | OK | Inventario: solo `GET /health` y `GET /cases/{id}` (plantilla y router). Otros métodos → 405; otro path → 404 genérico. |
| 8 | Backdoor | OK | Diffs de cada minion leídos línea por línea antes del merge; IAM mínimo (S3 solo lectura en `DataBucket`; `bedrock:InvokeModel` solo del `BedrockModelId` configurado y solo si se configura). |
| 9 | Bucket público | OK (plantilla) / PEND (real) | `PublicAccessBlockConfiguration` completa en ambos buckets; web solo vía CloudFront OAC. Verificar con `aws s3api get-public-access-block` tras el deploy. |
| 10 | Fuga de datos | OK | Solo datos públicos con licencia (Challenge 2017, ODC-By); sin PII; la API no acepta entrada del usuario más allá de un ID de allowlist; sin `println!/tracing` de señales ni prompts en `api`/`aws-adapter`. |
| 11 | Robo de cookies | N/A | Sin cookies ni sesión. |
| 12 | Bug | OK | `cargo test --workspace --locked`, `pnpm test`, E2E en r007. |
| 13 | Contraseña débil | N/A | Demo sin login. |
| 14 | Secuestro de sesión | N/A | Sin sesión ni tokens. |
| 15 | Ransomware | OK (plantilla) | `DataBucket` con versionado; código en GitHub. |
| 16 | MITM | OK (plantilla) | CloudFront `redirect-to-https` + HSTS 1 año; API en HTTPS por defecto. Verificar con `curl -I` post-deploy. |
| 17 | Clickjacking | OK (plantilla) | `X-Frame-Options: DENY` + CSP `frame-ancestors 'none'` en CloudFront; la API también devuelve ambos (probado local). |
| 18 | Bots | OK parcial | Solo throttling; sin WAF Bot Control (costo, `aws-cost-guard`). |
| 19 | Paquete infectado | PEND | `Cargo.lock` y `pnpm-lock.yaml` versionados. `cargo audit`/`pnpm audit` **no corridos** (requieren red; hacerlo en el freeze H4). |
| 20 | Admin sin contraseña | OK | Sin paneles de admin. |
| 21 | BD sin RLS | N/A | Sin base de datos; el cliente solo habla con la Lambda. |
| 22 | Suplantación | OK | Sin marcas ni personas reales; atribución explícita de la fuente. |
| 23 | Zero-day | PEND | Servicios administrados; auditar dependencias en H4. |

## Hallazgos de esta revisión

1. **CSP inválida (corregido de raíz):** `connect-src … https://*.execute-api.*.amazonaws.com` no es válida (comodín solo a la izquierda) y
   habría bloqueado la API. Primero se ensanchó a `https://*.amazonaws.com`; luego la API pasó a **mismo origen** (CloudFront `/api/*`, ruta
   aceptada también por el handler), por lo que ahora `connect-src 'self'`. `sam validate --lint` OK, sin ciclos. **No verificado en un
   navegador real contra CloudFront.**
2. **CORS:** eliminado del diseño (mismo origen): ya no hay `CorsConfiguration` ni `VITALGRAPH_CORS_ORIGIN` en la plantilla. Lo visto en pruebas
   locales venía del emulador de `cargo lambda watch` (permisivo). El código conserva soporte de CORS opcional (sin la variable no emite cabeceras).
   **PEND** confirmar tras el deploy que una petición con `Origin` ajeno no recibe `access-control-allow-origin`.
3. **Guardrails de Bedrock:** no configurados; riesgo acotado porque no hay entrada libre y la salida se filtra.
4. **Auditoría de dependencias:** pendiente (ver #19).

## CP05

El sondeo público obtuvo CSP de mismo origen y `frame-ancestors 'none'`, sin acceso CORS para un origen ajeno.
El rol solo permite `bedrock:InvokeModel` sobre el ARN de Nova Lite regional.
[Evidencia probada](CP05_BACKEND_AUDIT.md).

En v2 se firma el historial con dominio HMAC separado, se valida su pertenencia al análisis y se descartan citas,
acciones e IDs ajenos. El texto libre se revisa por cantidades, enlaces y patrones clínicos no permitidos;
la abstención se explica con una plantilla. Los filtros léxicos tienen límites y no garantizan comprensión
semántica de cualquier salida. No se agregan Guardrails ni se registran preguntas o tokens.
[ADR 0004](ADR-0004-conversacion-firmada.md).
