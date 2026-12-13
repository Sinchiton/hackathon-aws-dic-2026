# Auditoría previa al deploy (2026-12-13)

Estados: **OK** verificado con comando · **CORREGIDO** · **PEND-AWS** solo se confirma en AWS real.

## A. Orden y consistencia
| Hallazgo | Estado | Evidencia |
| --- | --- | --- |
| `.env.example` no listaba `VITALGRAPH_*` y tenía `S3_BUCKET_*` y `LOG_LEVEL` sin uso | CORREGIDO | cruce de variables leídas en código vs ejemplo |
| `CLAUDE.md` y README sin el crate `ingest`; `knowledge/` inexistente; herramientas "faltantes" ya instaladas | CORREGIDO | |
| `infra/template.yaml` decía "BORRADOR sin validar" | CORREGIDO | `sam validate --lint` y `sam build` OK |
| IDs de caso iguales en API, web, e2e y `data/cases` | OK | `rg` cruzado |
| Claim de calidad mezclaba inglés y español | CORREGIDO | `evidence_items.rs` |
| `main` sigue en el commit inicial | PEND | requiere OK explícito para fast-forward + tag |

## B. Ruteo y redirecciones
| Hallazgo | Estado |
| --- | --- |
| HTTP→HTTPS en CloudFront (`redirect-to-https`); `/api/*` solo HTTPS | OK (plantilla) |
| API en mismo origen vía CloudFront `/api/*`: se elimina CORS y `connect-src` pasa a `'self'` | CORREGIDO; PEND-AWS |
| Handler acepta prefijo `/api`; 13 casos por HTTP real: 200/404/405/400, traversal y mayúsculas → 404, `/apix` y `/api/api` → 404 | OK |
| Sin fallback SPA 403/404→index: se omite a propósito (convertiría 404 de la API en HTML 200); la web no tiene rutas | OK |
| 404 de rutas no definidas lo responde API Gateway, no la Lambda | PEND-AWS |
| Smoke test de `deploy.ps1` cubre HTTPS, redirección http→https, 404 y POST | CORREGIDO |

## C. UI/UX
Texto visible 564 → 230 palabras; un solo aviso de "solo investigación"; todo en español; modelo y fuente plegados; abstención en una frase.
E2E 4/4 con API real y proxy `/api`; Vitest 13/13. Capturas: `ui-case-irregular.png`, `ui-case-noisy.png`.

## D. Emulador
No sirve para estimar costo, latencia, cold start ni cuotas. Detalle en `EMULATOR_GAPS.md`.

## Sin verificar
Nada se ejecutó contra AWS real. CSP, `/api/*` y cabeceras de CloudFront solo por plantilla. `cargo audit` y `pnpm audit` sin correr.
