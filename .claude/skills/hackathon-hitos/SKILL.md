---
name: hackathon-hitos
description: Hitos H0-H5 de la hackathon AWS (11 al 14-dic-2026, UTC-6) con fecha límite y gate de salida. Usar al planificar una ronda, al decidir qué tarea va primero, al reportar avance o cuando alguien quiera empezar algo de un hito posterior.
---

# Hitos de la hackathon

Ventana oficial: **11-dic-2026 17:00 → 14-dic-2026 23:59 (UTC-6)**. Todo el código del
producto se escribe dentro de esa ventana (regla 7 del reglamento: desarrollado durante el
periodo oficial). El kit de trabajo (skills, docs, scripts) no es producto.

## Reglas

1. **No se empieza un hito sin cerrar el gate del anterior.** Lo que se adelante sin gate
   cerrado es deuda y se anota en el task board.
2. Cerrar un hito = merge `--no-ff` a `develop` → verificación → merge a `main` + tag
   `h<N>`. `main` siempre debe estar desplegable.
3. Si a la hora límite el gate no está cerrado: **recortar alcance, no mover la fecha.** H5
   no se mueve nunca.
4. Cada reporte de avance dice en qué hito estamos y qué falta del gate (`honest-progress`).
5. **Al cerrar cada hito, revisar el crédito** en Billing → Credits y anotarlo en
   `docs/audit/COSTS.md` (`aws-cost-guard`). Sin créditos de la hackathon, quedarse sin
   crédito suspende la cuenta y tumba la demo.

## Hitos (hora UTC-6)

| Hito | Límite | Gate de salida (todo verificado, con evidencia) |
| --- | --- | --- |
| **H0 Setup** | 11-dic 23:00 | **cuenta AWS nueva (Free plan) + MFA + usuario IAM por persona** · actividades "Explore AWS" · **prueba mínima real de cada servicio del reto** (anotada en `docs/audit/COSTS.md`) · reto elegido en `docs/context/CHALLENGE.md` · repo en GitHub · `.env.example` · `gitleaks` limpio (`aws-cost-guard`) |
| **H1 Esqueleto local** | 12-dic 14:00 | front + backend corriendo **en local** de punta a punta; `sam validate --lint` y `sam build` OK; tests N2 en verde. **Sin deploy** |
| **H2 Núcleo AWS** | 13-dic 12:00 | el servicio central del reto responde con llamadas reales desde local (SageMaker+Bedrock / Athena+Bedrock / Bedrock+Polly…), con datos de prueba y `aws-cost-guard` |
| **H3 Flujo + seguridad** | 13-dic 22:00 | caso de uso completo en local + checklist de `security-baseline` en verde (lo que dependa del deploy se verifica en H4) |
| **H4 Freeze + deploy** | 14-dic 14:00 | **único deploy, al final** (`aws-deploy`): URL pública + smoke test + checks de seguridad de headers/HTTPS. Desde acá solo bugs |
| **H5 Entrega** | 14-dic **20:00** | README + diagrama + "Cómo usamos AWS" + video ≤ 4:30 grabado sobre la URL pública + repo público + formulario enviado. Quedan ~4 h de margen |

**Deploy al final (decisión del usuario).** Riesgo: los problemas que solo aparecen
desplegado (permisos IAM, CORS, cuotas, URLs) se descubren tarde. Mitigación: desde H1,
`sam validate --lint` y `sam build` en cada cambio de infraestructura, y H4 reserva toda la
mañana del 14-dic para el deploy.

## Lo que puntúa (para priorizar)

Uso de AWS 35% · impacto 25% · innovación 25% (el diagrama de arquitectura suma) ·
entregables 15%. Ante la duda, priorizar lo que se **ve en la demo y en el diagrama**.

## Entregables excluyentes (H5)

- Repo **público** en GitHub con README.
- Web app publicada en AWS con URL pública.
- Video de **≤ 5 min** (si se pasa: descalificado; apuntar a 4:30): objetivos, componentes,
  demo funcional, cómo se usó AWS. Un video por equipo. Código solo sin datos sensibles.
- Datos públicos o de prueba. Nunca PII real.
