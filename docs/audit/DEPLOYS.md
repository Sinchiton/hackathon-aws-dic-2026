# Registro de despliegues

Una fila por deploy real (`scripts/deploy.ps1`). Sin credenciales ni ARNs sensibles. Después de H4 (freeze) solo fixes.

| Fecha y hora (UTC-6) | Commit | Región | URL web | URL API | Smoke test | Notas |
| --- | --- | --- | --- | --- | --- | --- |
| _pendiente_ | | | | | | |

Smoke test mínimo: `/health` 200; `/cases/case-regular` 200 con `signal`; `curl -I <web>` con HSTS y `x-frame-options`;
`case-noisy` muestra abstención; "Datos de ejemplo" NO aparece; ventana privada del navegador.
