---
name: security-baseline
description: Línea base de seguridad del proyecto - 23 amenazas con su control concreto para una web app serverless en AWS con IA generativa. Usar al revisar cada diff, al diseñar un endpoint, al usar Bedrock o una base de datos y antes de cerrar H3.
---

# Security Baseline

Cada diff que toque código, infraestructura o dependencias se revisa contra esta tabla
dentro de `verify-gates`. El gate de H3 exige todas las filas aplicables en verde, con
evidencia (config, captura de headers, salida de comando).

| # | Amenaza | Control obligatorio | Cómo se verifica |
| --- | --- | --- | --- |
| 1 | API key expuesta | secretos solo en `.env` (`secrets-env`); roles IAM en AWS; **nada de keys en el frontend** | `gitleaks detect` limpio; buscar `AKIA` en el bundle del front |
| 2 | Phishing | MFA en root e IAM; nunca se pegan credenciales en chats, issues ni briefs | revisar la consola IAM |
| 3 | Troyano | solo dependencias, skills y MCPs de fuente original y leídos antes de instalar | revisión del diff de `Cargo.toml`/`package.json` |
| 4 | Inyección SQL | queries parametrizadas; text-to-SQL con rol de **solo lectura**, solo `SELECT`, allowlist de tablas | test con `'; DROP TABLE` y con un SQL que no sea `SELECT` |
| 5 | Prompt injection | Bedrock Guardrails; instrucciones separadas de los datos del usuario; el LLM **no** tiene herramientas de escritura; validar y acotar la salida | test con "ignorá las instrucciones anteriores…" |
| 6 | DDoS / denial of wallet | CloudFront delante; throttling en API Gateway; concurrencia reservada en Lambda (`aws-cost-guard`) | config de throttling en IaC |
| 7 | "Back attack" (texto poco legible en la imagen de origen) | se cubre como ataque directo al backend: ningún endpoint sin throttling ni validación; nada de endpoints ocultos o de debug | inventario de rutas |
| 8 | Backdoor | revisión del diff **completo** de cada minion; IAM de mínimo privilegio por Lambda | `minion-orchestrator` §5 |
| 9 | Bucket público | S3 Block Public Access activado; servir el front vía CloudFront con OAC | `aws s3api get-public-access-block` |
| 10 | Fuga de datos | solo datos públicos o sintéticos (también es regla de la hackathon); logs sin entrada del usuario completa ni secretos | revisión de logs en CloudWatch |
| 11 | Robo de cookies | cookies `HttpOnly`, `Secure`, `SameSite=Strict/Lax`; CSP | headers de respuesta |
| 12 | Bug | tests del paquete tocado + `verify-gates` | salida real de los tests |
| 13 | Contraseña débil | si hay login: Cognito con política fuerte; si no hace falta, **la demo va sin login** | config de Cognito |
| 14 | Secuestro de sesión | tokens de vida corta, solo HTTPS, nada de tokens en la URL | inspección de requests |
| 15 | Ransomware | versionado de S3 en buckets con datos; el código vive en GitHub | config del bucket |
| 16 | Man in the middle | HTTPS en todo (ACM + CloudFront), HSTS | `curl -I` muestra `strict-transport-security` |
| 17 | Clickjacking | `Content-Security-Policy: frame-ancestors 'none'` + `X-Frame-Options: DENY` (response headers policy de CloudFront) | `curl -I` |
| 18 | Bots | rate limit; WAF Bot Control solo si `aws-cost-guard` lo aprueba (tiene costo) | config de throttling |
| 19 | Paquete infectado | lockfile commiteado, versiones fijadas, `cargo audit` / `pnpm audit` | salida del audit |
| 20 | Admin sin contraseña | sin paneles de admin públicos; nada de access keys de root | inventario de rutas + IAM |
| 21 | Base de datos sin RLS | el cliente **nunca** accede directo a la base: todo pasa por Lambda. Si se usa Postgres: RLS activado | revisión de arquitectura |
| 22 | Suplantación | Cognito si hay identidad; no imitar marcas ni personas reales en la UI | revisión de UI |
| 23 | Zero-day | servicios administrados, superficie mínima, dependencias actualizadas al momento del freeze (H4) | audit en H4 |

## Controles específicos de VitalGraph

| Tema | Control | Cómo se verifica |
| --- | --- | --- |
| Sin uploads | la API solo acepta **IDs de caso permitidos** (allowlist); no hay carga de archivos | inventario de rutas + test con ID inexistente |
| Logs | sin trazados ECG, sin prompts completos, sin PII | revisión de CloudWatch |
| Bedrock | recibe solo hechos y IDs de fuente validados; valida los IDs de la salida contra el catálogo; plantilla si falla; sin herramientas de escritura | test de inyección + test de fallback |
| Datos | solo públicos/sintéticos con licencia y atribución registradas en `data/` | manifest revisado |
| Mensajes clínicos | no diagnóstico ni tratamiento; "no detectado" no es "sano" | revisión de UI y de textos |
| Dependencias Rust | `Cargo.lock` commiteado, versiones fijadas, `cargo audit`/`cargo deny` si hay red | salida del audit |

## Reglas

- Un hallazgo de seguridad bloquea el merge igual que un test roto.
- Lo que no aplica al reto elegido se marca `N/A` con el motivo en `docs/audit/SECURITY.md`.
- Seguridad no se prueba contra el emulador (`aws-emulator-dev`): se verifica en AWS real.
