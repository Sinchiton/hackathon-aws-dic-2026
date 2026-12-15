# Auditoría de robustez del detector de picos R

## Alcance y método

Esta auditoría caracteriza el detector de `crates/exam-ecg/src/detector.rs` sin
cambiar código de producción, configuración, umbrales ni modelo. Se ejecutaron
fixtures sintéticos deterministas a 100 Hz con diez pulsos triangulares de
amplitud 1.0, centrados en las muestras 100, 200, ..., 1000. El tren regular
produce diez picos y RR de 1.00 s; por tanto, `mean_rr=1.00 s`, `sdnn=0.0 s` y
`pnn50=0.0`.

El detector calcula energía de derivada al cuadrado, integra y aplica el umbral
global `media + 0.35 * (máximo - media)` (el factor es un valor de ingeniería,
no clínico). La localización final busca la mayor amplitud absoluta en la
ventana configurada. Los índices reportados son los observados por el test,
sin redondeo adicional.

## Resultados

| Escenario | Esperado | Detectado | RR y efecto en métricas | Conclusión |
| --- | --- | --- | --- | --- |
| Señal invertida | Mismos diez índices, con tolerancia de ±2 muestras | `[100, 200, 300, 400, 500, 600, 700, 800, 900, 1000]` en original e invertida | Igual: `mean_rr=1.00 s`, `sdnn=0.0 s`, `pnn50=0.0` | Garantía observada: la inversión de signo conserva la energía y los picos. |
| Espiga local de amplitud 8.0 entre 570–630 | Diez picos del tren regular | `[600, 630]`; 9 picos esperados no aparecen y 630 es un falso positivo de la espiga | Solo RR `[0.30 s]`: `mean_rr=0.30 s`, `sdnn=None`, `pnn50=None` | Limitación conocida: el máximo local eleva el umbral global y enmascara el tren. |
| Ruido localizado determinista entre 550–650, amplitud pico a pico 2.0 | Diez picos del tren regular | `[600, 634]`; 600 coincide con un pico esperado y 634 es un falso positivo; 9 picos esperados no aparecen | Solo RR `[0.34 s]`: `mean_rr=0.34 s`, `sdnn=None`, `pnn50=None` | Limitación conocida: una ráfaga de ruido puede dominar el umbral global y generar un pico espurio. |
| Deriva lenta `0.8*sin(2π*i/1200)` | Diez picos dentro de ±2 muestras | `[100, 200, 300, 400, 500, 600, 700, 836, 909, 1009]`; 3 posiciones no corresponden al esperado dentro de ±2 y 3 esperadas quedan sin detectar | RR `[1.00, 1.00, 1.00, 1.00, 1.00, 1.00, 2.36, 0.73, 1.00] s`; `mean_rr=1.01 s`, `sdnn=0.15874508 s`, `pnn50=0.375` | Limitación conocida: la deriva cambia la energía global y desplaza/inventa localizaciones. |

`None` significa que la API no calcula la métrica con un solo intervalo RR;
no significa que la señal sea normal. En las filas con falsos positivos se
comparó la posición con el tren sintético esperado y una tolerancia de ±2
muestras.

## Límites

Los resultados usan señales sintéticas, un único muestreo, una forma de pulso,
amplitudes y ubicaciones fijas. No son evidencia de rendimiento clínico ni
representan ECG reales, artefactos fisiológicos, variaciones de frecuencia,
ruido de instrumentación o deriva de adquisición. El ruido es pseudoaleatorio
determinista mediante un LCG local y no añade dependencias.

## Recomendaciones propuestas

- Evaluar un umbral adaptativo o por ventanas, con validación separada y
  documentación de cada valor de ingeniería; no se aplica en esta auditoría.
- Considerar una etapa explícita de rechazo de artefactos y una señal de calidad
  que fuerce abstención cuando el conteo de picos o RR cambia de forma extrema.
- Añadir fixtures con datos públicos autorizados y un protocolo de evaluación
  por registro/paciente antes de inferir robustez fuera de estas señales.
- Mantener trazables los índices originales y exponer contraevidencia cuando
  las métricas RR resulten de detecciones incompletas o espurias.

## Caso real A03081 (`case-irregular`), auditado el 2026-12-13

Hallazgo con datos reales, no sintéticos. El registro dura 18,78 s a 300 Hz (5.634 muestras) y tiene ~21 latidos limpios; los últimos ~2 s son una ráfaga de ruido.

| Qué | Resultado |
| --- | --- |
| Picos que devuelve la API | 3: muestras 5118, 5303, 5462 (17,06–18,21 s) |
| Dónde caen | Los tres dentro de la ráfaga de ruido final |
| Por qué | El umbral global `media + 0,35·(máx − media)` lo domina la energía del ruido (2,6× la del resto), así que los latidos limpios quedan bajo el umbral |
| Réplica independiente (Python, mismos parámetros) | Reproduce el efecto: 4 candidatos, todos en la cola |
| Exploratorio (umbral por ventana de 2 s; **no es el sistema**) | ~22 picos, RR medio 0,87 s |
| Consecuencia | El puntaje 0,93 y las 5 contribuciones a favor salen de RR medidos sobre ruido |

Sobre el "29 vs 3" que se comentó: el 29 **no aparece** en ninguna captura ni documento del repo. `ui-case-irregular.png` (anterior a Studio) ya decía "3 picos R" y `case-irregular.json` tiene un solo commit.
No hubo regresión: el conteo siempre fue 3. Lo que sí hay es una discrepancia entre 3 detectados y ~21 visibles.

**Acción tomada (sin tocar el modelo):** la UI avisa "Pocos latidos detectados: el puntaje puede no ser representativo" cuando hay menos de 0,3 picos/s o todos los picos caen en el último 20 % del registro (`web/src/exam/beatQuality.ts`, umbrales de ingeniería, no clínicos). Es un aviso: no cambia la predicción ni la abstención.
**No resuelto:** corregir el detector exige reextraer features de los 8.528 registros y reentrenar (cambia AUC y sensibilidad); queda como decisión posterior.

### Reverificación CP05

La API pública del 14-dic-2026 contiene 5.634 muestras a 300 Hz (18,78 s), tres detecciones en 5.118,
5.303 y 5.462 y dos intervalos de aproximadamente 0,617 y 0,530 s. Densidad: 0,160 picos/s.
Todas las detecciones están en el extremo final. La API devuelve `insufficient_beats`,
`REACQUIRE_FOR_REVIEW` y predicción nula. El 0,93 anterior es histórico.

La derivada al cuadrado y el refinamiento por amplitud absoluta explican por qué invertir el signo no corrige
el problema. Se conservan la conversión a mV y el muestreo originales. La ráfaga final y el umbral global
apoyan la explicación de detecciones dominadas por ruido. Sin anotaciones por latido no se puede localizar
cada error ni atribuirlo a saturación, ganancia incorrecta o período refractario.

Un cambio posterior requiere un detector versionado, pruebas sintéticas y anotadas, split reproducible,
reextracción, entrenamiento SageMaker, umbral y calibración sobre validación, reevaluación en test, migración
de artefactos, compatibilidad de la API y evidencia de procedencia y rollback. [Auditoría CP05](CP05_BACKEND_AUDIT.md).
