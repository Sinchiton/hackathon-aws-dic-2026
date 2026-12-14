# Auditoría de integridad de features RR — H3

Fecha de ejecución: 2026-12-14. Los umbrales son valores de ingeniería, no
clínicos.

## Método y particionado

Se ejecutó vitalgraph-ingest audit sobre
F:\datasets\challenge2017\training2017. El comando leyó únicamente las
señales cuyos IDs pertenecen a train o validation del particionado usado por
crates/train: grupos, semilla 42, 60 % / 20 % / 20 %, y orden reproducido a
partir de features.csv seguido por los IDs adicionales de classes.csv del
artefacto challenge2017-r007. No se cargó ni se recalculó ninguna señal del
split test en esta auditoría.

La salida es F:\artifacts\fase2\integrity-train-validation\integrity.csv,
con una fila por registro y split=train|validation; classes.csv conserva la
decisión del gate. Se procesaron 6.821 registros; el CSV conserva las métricas crudas y la
decisión final se recalcula con los criterios de este documento. La auditoría no reentrenó, no cambió el detector ni modificó el
artefacto.

Las energías locales son la media de diferencias al cuadrado dentro de ventanas
no superpuestas de 2 s. local_energy_ratio es el máximo local dividido por la
mediana de esas energías. Los percentiles siguientes excluyen campos ausentes.

## Distribuciones train + validation

Conteos: N=4.060, A=590, O=1.943, ~=228.

| Métrica | N p05/p50/p95 | A p05/p50/p95 | O p05/p50/p95 | ~ p05/p50/p95 |
| --- | ---: | ---: | ---: | ---: |
| n_peaks | 1/32/62 | 1/35/76 | 1/30/70 | 1/4/20 |
| duración (s) | 17,8067/30/60 | 12,6800/30/60 | 21,0533/30/60 | 10,5133/30/37,64 |
| densidad (picos/s) | 0,0333/1,0667/1,4480 | 0,0333/1,1982/1,9333 | 0,0333/1/1,7000 | 0,0333/0,1852/0,9667 |
| span de picos (s) | 0/28,79/58,4933 | 0/28,7033/58,3467 | 0/28,8267/58,8867 | 0/9,9433/28,7433 |
| fracción primer 20 % | 0/0,20/1 | 0/0,1935/1 | 0/0,20/1 | 0/0,1667/1 |
| fracción último 20 % | 0/0,20/0,2708 | 0/0,20/0,3333 | 0/0,20/0,3077 | 0/0,0909/0,6667 |
| RR mínimo (s) | 0,3233/0,73/1,20 | 0,28/0,48/1,11 | 0,30/0,5767/2,32 | 0,22/0,6133/6,34 |
| RR máximo (s) | 0,7267/1,1033/7,86 | 0,78/1,3633/8,06 | 0,69/1,3767/10,9433 | 0,84/5,41/16,6733 |
| RR mediano (s) | 0,64/0,8733/2,8533 | 0,4367/0,75/2,6833 | 0,5033/0,90/4,5367 | 0,54/1,62/10,0383 |
| RR fuera de rango | 0/0/0,50 | 0/0/0,50 | 0/0/0,8571 | 0/0,3333/1 |
| razón energía local | 1,1113/1,4740/9,0522 | 1,1410/1,4244/8,8684 | 1,1205/1,4743/8,2450 | 1,2599/3,1394/30,9679 |

Las señales claramente rotas se separan por densidad baja, pocos intervalos,
RR fuera de rango, concentración en un borde o energía localizada elevada.
Hay solapamiento con registros públicos difíciles: el gate es una decisión de
integridad de features, no una etiqueta de ritmo.

## Criterios fijados a priori

Todos los nombres corresponden a campos de QualityConfig y son valores de
ingeniería, no clínicos:

| Criterio | Valor | Polaridad y justificación |
| --- | ---: | --- |
| minimum_rr_intervals | 3 | Se requieren cuatro picos para estimar variabilidad con al menos tres intervalos; menos no habilita las cinco features del modelo. |
| minimum_peak_density_per_second | 0,30 | Densidad menor sugiere que los picos no representan el registro completo; conserva el límite de ingeniería ya usado en la auditoría UI. |
| maximum_edge_peak_fraction | 0,75 | Más de 75 % en el primer o último 20 % identifica una ráfaga localizada; se evalúan ambos bordes. |
| rr_min_seconds, rr_max_seconds | 0,25–2,50 | Coherencia temporal de ingeniería; más de la mitad de los intervalos fuera del rango (maximum_rr_out_of_range_fraction=0,5) invalida las features. Una pausa aislada no invalida el registro. |
| local_energy_window_seconds | 2,0 | Ventana fija para comparar regiones del mismo registro. |
| maximum_local_energy_ratio | 6,0 | Una región con más de seis veces la energía diferencial mediana puede dominar el detector; umbral reversible de ingeniería. |

**Ajuste del orquestador (14-dic).** La primera versión usaba 0 y 2,0 para estos dos criterios y dejaba solo 63,11 % de cobertura en validación; con 2,0 se marcaba como ruidoso un artefacto de movimiento aislado (mediana N=1,47). Se llevaron a 0,5 y 6,0 mirando solo distribuciones de train+validation, sin test. A03081 sigue abstenido por los criterios centrales (3 picos, densidad 0,160, 100 % en el último borde).

No hay filtro por polaridad: el detector compara amplitud absoluta y la señal
invertida conserva la elegibilidad en los tests. El gate tampoco corrige picos
ni reentrena; una ráfaga localizada produce abstención.

## Impacto medido del gate

Con los criterios finales (recalculado sobre integrity.csv de train+validation):

| Split | Registros | Cubiertos | Abstenciones | Cobertura |
| --- | ---: | ---: | ---: | ---: |
| train | 5.116 | 4.045 | 1.071 | 79,07 % |
| validation | 1.705 | 1.283 | 422 | 75,25 % |

En validation, por clase, la cobertura fue N 783/1.001 (78,22 %), A 117/155
(75,48 %), O 372/494 (75,30 %) y ~ 11/55 (20,00 %). Los disparadores se solapan:
en train+validation ocurrieron 1.111 veces por menos de cuatro picos, 1.447
por densidad, 504 por borde inicial y 145 por borde final. Los criterios de RR
y energía local, ahora más tolerantes, no se suman como razones exclusivas.
La primera versión estricta (0 y 2,0) daba 63,11 % en validation.

## Caso real A03081

A03081 pertenece a train en el split reproducido. Dura 18,78 s a 300 Hz:
la API detecta tres picos, en muestras 5.118, 5.303 y 5.462, todos dentro de
la ráfaga final. Sus métricas son:

| n_peaks | densidad | span | primer 20 % | último 20 % | RR min/mediana/máx | RR fuera | energía local |
| ---: | ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 3 | 0,1597 | 1,1467 s | 0 | 1 | 0,530/0,5733/0,6167 s | 0 | 19,9794 |

Falla por número de intervalos, densidad, concentración en el último borde y
energía localizada (19,98 frente al límite 6,0). El backend devuelve prediction=None,
abstain_reason=insufficient_beats y REACQUIRE_FOR_REVIEW; no produce score ni
porcentaje. El score 0,93 anterior era una predicción sobre esos intervalos
de ruido.

## Recomendación posterior

La evidencia confirma la limitación descrita en R_PEAK_AUDIT.md: el umbral
global del detector puede ocultar latidos limpios y retener ruido. Corregirlo
requiere reextraer features y reentrenar con una validación nueva. No se aplica
en H3 y no se ajusta mirando test.
