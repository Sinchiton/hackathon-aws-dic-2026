# ADR 0004 · Conversación firmada sin estado

El servidor emite un historial con dominio HMAC-SHA256 distinto del token de análisis. Se liga al caso y a una huella SHA-256 de sus hechos firmados. La firma se compara con `verify_slice` antes de interpretar el contenido. Un token de otro análisis se rechaza.

La caducidad queda limitada por el análisis inicial (hasta 900 s). Reemitir un análisis con los mismos hechos permite continuar una conversación todavía vigente. Solo se conservan dos pares recientes dentro de 6 KiB codificados. Si se supera el tamaño, se descartan pares completos por antigüedad. La pregunta actual se procesa íntegra o se devuelve `question_too_long`.

El adaptador reconstruye los roles de usuario y asistente a partir del historial firmado. La información clínica conserva su origen en el análisis y el historial solo ayuda a resolver referencias. Bedrock no recibe el trazado completo ni la etiqueta de referencia. Los IDs de salida se filtran en Rust.

Se descartó DynamoDB para evitar infraestructura nueva. Mantener historia solo en el navegador no permitiría verificar turnos previos del asistente. La modalidad elegida admite repetición dentro del TTL, controlada por los límites existentes. La firma no cifra los contenidos ni identifica personas. Los tokens se transportan por HTTPS y no se registran ni se persisten en el cliente. La rotación actual invalida los tokens emitidos al cambiar la clave del stack. Queda pendiente una rotación transparente con `kid` y clave anterior.

La validación por dobles comprueba aislamiento, expiración, integridad y reconstrucción de roles. Cuatro turnos v2 usaron un binario local y Bedrock real en Ohio. El recorrido v2 a través de CloudFront y Lambda queda para el despliegue coordinado. [Auditoría CP05](CP05_BACKEND_AUDIT.md).
