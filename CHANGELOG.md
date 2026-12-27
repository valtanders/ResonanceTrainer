# Historial de versiones

## 0.5.1 — corrección de regresiones e instrumentación

- Slider de ancho fijo en ambas vistas, con entrada numérica separada, sin salto por cambios de ancho y con barra de mayor contraste.
- Estados separados para selección, solicitud en espera, multiplicador armado y escritura verificada.
- Consentimiento por sesión, rechazo de reportes antiguos durante desconexión, acuse explícito y bloqueo de Aplicar si falta un reporte vigente.
- Captura de valores elegidos al finalizar el procesamiento de la interfaz y registro de cada orden de aplicación recibida.
- Registro de PID, sesión, cantidades solicitadas, estado armado, relecturas de clase y escrituras verificadas por canal.
- Recuperación de caché de la clase únicamente en una sesión sin escrituras, solicitudes ni restauración incierta. Las sesiones potencialmente modificadas conservan el bloqueo original.
- Literales f32 explícitos; nuevas pruebas de sesión y de la condición de recuperación de solo lectura.

No se alteran las firmas, offsets ni fórmulas de multiplicación. Compilación y pruebas en Windows pendientes.

## 0.5.0 — nueva interfaz

- Panel de escritorio con tema oscuro, tarjetas de recompensas y estados por canal.
- Vista completa y compacta; las acciones de aplicación, desactivación y guardado permanecen disponibles en el panel inferior.
- Opción Siempre visible para la ventana nativa; sin overlay ni inyección.
- Persistencia de ambas preferencias de presentación, compatible con los archivos anteriores.
- Versión de ventana y registro inicial obtenida de Cargo.
- README con badges, instrucciones, compatibilidad y arquitectura; plan de regresión actualizado.

**Motor de recompensas, operaciones Windows y perfil compatibles sin cambios.** Compiló en Windows; la validación funcional detectó regresiones y warnings.

## 0.4.0 — estabilidad y usabilidad

- Perfiles preconfigurados ×2, ×5, ×10, ×25, ×50, ×100 y ×1.
- Configuración automática con formato compatible con la versión anterior.
- Reconexión opcional, limitada por PID y siempre sin escrituras activas.
- Requiere nueva confirmación de sesión tras reconectar.
- Cuarentena de un PID vivo si hay un error del motor o restauración no confirmada.
- Registro local rotativo, errores visibles y pruebas unitarias nuevas.
- Advertencia del límite del coeficiente MRP.

**Sin cambios en engine.rs, profile.rs ni pattern.rs.** Verificación de las recompensas ×2 realizada en v0.3.1. La v0.4.0 compiló en el equipo del usuario y se comprobó la persistencia de preferencias.

## 0.3.1 — activación independiente

- Solicitudes por canal con espera hasta validar su fuente.
- Prueba en la build 27109489: EXP y Gil ×2; PD ×2 compatible con redondeo.
- Desactivación y repetición de resultados confirmadas en la prueba indicada.

## 0.3.0 — primera integración experimental

- Detección del proceso, validación de la build y fuentes de recompensas.
- Interfaz de tres multiplicadores independientes.
