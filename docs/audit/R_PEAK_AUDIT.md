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
