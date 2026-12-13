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

1. **CSP inválida (corregido):** `connect-src … https://*.execute-api.*.amazonaws.com`. En CSP el comodín solo es válido a la izquierda del host,
   así que el navegador habría bloqueado las llamadas a la API y la web habría mostrado "Datos de ejemplo" en producción.
   Cambiado a `https://*.amazonaws.com` (más ancho de lo ideal: no se puede fijar la URL exacta sin crear un ciclo HttpApi↔CloudFront;
   alternativa futura: dominio propio). `sam validate --lint` OK después del cambio. **No verificado en un navegador real contra CloudFront.**
2. **CORS:** lo visto en pruebas locales venía del emulador de `cargo lambda watch` (permisivo), no de nuestro código. En AWS, CORS lo
   fija `HttpApi.CorsConfiguration` (origen exacto de CloudFront, solo GET) y `VITALGRAPH_CORS_ORIGIN` en la Lambda. **PEND** verificarlo
   con `curl -H "Origin: …"` tras el deploy.
3. **Guardrails de Bedrock:** no configurados; riesgo acotado porque no hay entrada libre y la salida se filtra.
4. **Auditoría de dependencias:** pendiente (ver #19).
