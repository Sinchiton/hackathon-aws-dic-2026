# ADR 0003 · Chat de evaluación sin concurrencia reservada

14-dic-2026. Aceptado por el responsable del proyecto para la evaluación.

AWS deniega `lambda:PutFunctionConcurrency` mediante política de organización.
La plantilla omite `ReservedConcurrentExecutions`. El chat usa Nova Lite bajo
demanda en Ohio, con narración automática por plantilla y salida de hasta 400
tokens. Se conservan el timeout Lambda de 15 s y los límites best effort de
API Gateway (chat 1 req/s con ráfaga 1, demás rutas 2 req/s con ráfaga 4).

Una carga sostenida de 1 req/s con 2.000 tokens de entrada y 400 de salida cuesta
aproximadamente US$18,66 al día solo en inferencia. Un contexto mayor eleva ese
costo. Los avisos de US$1 y US$5 del presupuesto existente alertan con retraso.

Al finalizar la evaluación el 17-dic-2026 (hora de Ecuador) o ante abuso,
actualizar el mismo stack con `BedrockModelId` vacío y verificar
`capabilities.chat=false`. El teardown se realiza después del 17-dic y del
anuncio de ganadores.
