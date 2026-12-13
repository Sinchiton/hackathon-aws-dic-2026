---
name: hackathon-hitos
description: Hitos H0-H5 de VitalGraph AI en horas efectivas, con gates G0-G4 y límite duro de entrega 14-dic-2026 23:59 UTC-6. Usar al planificar una ronda, al decidir qué tarea va primero, al reportar avance o cuando alguien quiera empezar algo de un hito posterior.
---

# Hitos de la hackathon

Ventana oficial: **11-dic-2026 17:00 → 14-dic-2026 23:59 (UTC-6)** (= 15-dic 00:59 Ecuador).
Todo el código del producto se escribe dentro de esa ventana. El kit de trabajo (skills,
docs, scripts) no es producto. Producto: VitalGraph AI, Reto 1 (`specs/MVP.md`).

Los hitos se miden en **horas efectivas de trabajo** (el plan: 14 h). Hora 0 = cuando el
humano arranca H0. Margen interno: H5 cerrado antes de **14-dic 20:00**; H5 no se mueve.

## Reglas

1. **No se empieza un hito sin cerrar el gate del anterior** (nunca marcar un gate con mocks). Lo que se adelante sin gate
   cerrado es deuda y se anota en el task board.
2. Cerrar un hito = merge `--no-ff` a `develop` → verificación → merge a `main` + tag
   `h<N>`. `main` siempre debe estar desplegable.
3. Si se acaban las horas del hito sin cerrar el gate: **recortar alcance, no mover la fecha.**
   H5 no se mueve nunca.
4. Cada reporte de avance dice en qué hito estamos y qué falta del gate (`honest-progress`).
5. **Al cerrar cada hito, revisar el crédito** en Billing → Credits y anotarlo en
   `docs/audit/COSTS.md` (`aws-cost-guard`). Sin créditos de la hackathon, quedarse sin
   crédito suspende la cuenta y tumba la demo.

## Hitos (horas efectivas) y gates

| Hito | Horas | Trabajo | Gate de salida (todo verificado, con evidencia) |
| --- | --- | --- | --- |
| **H0 Setup** | 0–1 | cuenta Free + MFA + IAM por persona; herramientas Rust; smoke job SageMaker; decisión de objetivo (FA actual vs AFPDB); ADR de imagen de train | **G0**: cuenta, cuota, región y job SageMaker probado (ARN anotado) · prueba mínima real de ECR/Bedrock/S3 en `docs/audit/COSTS.md` · repo GitHub · `.env.example` · `gitleaks` limpio. Si no hay ruta de entrenamiento: documentar bloqueo y decidir con el humano |
| **H1 Datos y contratos** | 1–4 | workspace Rust que compila; contratos `core`; dataset con licencia y split; extractor RR/calidad; frontend con fixtures en paralelo | **G1**: datos, licencia y split sin leakage (manifest en `data/`) · tests de contratos y extractor en verde · `sam validate --lint` |
| **H2 Modelo** | 4–7 | entrenamiento SageMaker real, evaluación, artefacto, inferencia, evidencia; integración local | **G2**: modelo real, artefacto verificable (checksum), sensibilidad/especificidad/F1 por clase, matriz de confusión, abstención; logit reconstruido en test numérico |
| **H3 Flujo + seguridad** | 7–10 | señal real en UI, contribuciones, fuentes, abstención, Bedrock con fallback, fixture tabular | **G3**: UI muestra señal y evidencia localizable, contraevidencia y abstención · checklist `security-baseline` en verde (lo que dependa del deploy, en H4) |
| **H4 Freeze + deploy** | 10–12 | único deploy (`aws-deploy`); pruebas, métricas p50/p95, README; congelar alcance | URL HTTPS anónima + smoke test (ventana privada) + headers/HTTPS · desactivar recursos de entrenamiento · desde acá solo bugs |
| **H5 Entrega** | 12–14 | video 4:40, verificación de entregables | **G4**: URL pública, README con diagrama y "Cómo usamos AWS", repo público, video ≤ 4:30 sobre la URL pública, formulario enviado. Antes de 14-dic 20:00 |

**Deploy al final.** Riesgo: IAM, CORS, cuotas y URLs se descubren tarde. Mitigación: desde
H1, `sam validate --lint` y `cargo lambda build` en cada cambio de infraestructura; H4
reserva tiempo suficiente para el deploy.

**P0 antes que P1.** Bedrock figura P1 pero se ejecuta justo después del núcleo P0 (el
reto lo exige); RustAPI, WASM y grafo navegable solo si sobra tiempo.

## Lo que puntúa (para priorizar)

Uso de AWS 35% · impacto 25% · innovación 25% (el diagrama de arquitectura suma) ·
entregables 15%. Ante la duda, priorizar lo que se **ve en la demo y en el diagrama**.

## Entregables excluyentes (H5)

- Repo **público** en GitHub con README.
- Web app publicada en AWS con URL pública.
- Video de **≤ 5 min** (si se pasa: descalificado; apuntar a 4:30): objetivos, componentes,
  demo funcional, cómo se usó AWS. Un video por equipo. Código solo sin datos sensibles.
- Datos públicos o de prueba. Nunca PII real.
