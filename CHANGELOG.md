# Historial de versiones

## 1.0.0 — primera versión estable (candidata a publicación)

- Bloqueo de una instancia por directorio de datos; se libera al cerrar o terminar el proceso, sin borrar instance.lock.
- Aplicar desde interfaz o atajo: se vuelve a validar sesión, consentimiento, vigencia del reporte y plazo de 2 segundos al consumir la solicitud. No se requiere habilitar atajos para el botón.
- Si el reporte vuelve tras una pausa superior a 8 segundos, se exige confirmar nuevamente antes de una nueva aplicación. Un worker no disponible invalida la conexión visible y bloquea nuevas solicitudes.
- Preferencias limitadas a 64 KiB; no se sobrescriben archivos ilegibles, demasiado grandes o con UTF-8 inválido. Se omiten escrituras idénticas; los formatos anteriores siguen siendo compatibles.
- Menor frecuencia de refresco de interfaz desconectada e inactiva (500 ms frente a 150 ms); sin modificar el sondeo de recompensas. No se ha medido el ahorro de CPU.
- Bloqueo de instancia mediante la biblioteca estándar de Rust (API disponible desde 1.89). Compilar con Rust estable actualizado; las dependencias pueden requerir una versión superior.
- Apertura del registro mediante la ruta explícita del Bloc de notas del sistema.
- Empaquetador comprueba que las notas coincidan con Cargo y que cada paquete vendorizado tenga su archivo de checksums. Pruebas de regresión adicionales.
- Documentación de seguridad, revisión técnica, notas bilingües y versión de producto actualizadas.
- Sin cambios en firmas, perfil de build, escrituras de memoria, cálculo de recompensas, formatos de perfiles e historial ni comportamiento de reconexión.

### Validación y control de calidad

La versión 1.0.0 completó satisfactoriamente el plan de
pruebas funcionales y de regresión en Windows x64.

| Categoría | Superadas | Total | Estado |
| :--- | :---: | :---: | :---: |
| Compilación e identidad | 4 | 4 | ✅ |
| Robustez y seguridad | 6 | 6 | ✅ |
| Regresión funcional | 9 | 9 | ✅ |
| Actualizaciones y cierre | 3 | 3 | ✅ |
| **Total** | **22** | **22** | **100%** |

**Resultados adicionales:**

- Compilación sin errores ni nuevos warnings.
- Todas las pruebas unitarias Rust superadas.
- 7/7 pruebas automatizadas del empaquetador superadas.
- Compatibilidad con preferencias, perfiles e historial anteriores.
- Protección de archivos de configuración verificada.
- Sin regresiones funcionales detectadas.

**Estado:** Validación local completada.
Pendiente de validación final mediante GitHub Actions.

> La comparación contra una release estable pública se
> verificará cuando exista una accesible públicamente.

Consultar [PRUEBAS.md](PRUEBAS.md) para el plan de validación.

## 0.9.2 — corrección de comprobación de versiones

- HTTP 404 se presenta como Release estable no accesible públicamente, con enlace a Releases en el navegador. No se confunde con una falla de conexión.
- Se distinguen restricciones de acceso HTTP 401/403, límites HTTP 429, errores del servidor y otros estados HTTP de los fallos de transporte.
- Mensajes español/inglés y pruebas unitarias del protocolo de respuesta y comparación de versiones, sin depender de GitHub.
- Se mantiene la consulta manual, sin credenciales, descargas ni instalaciones automáticas. La comparación real requiere una Release estable accesible públicamente.
- Versión de producto, versión de archivo, notas de Release y documentación sincronizadas con Cargo.
- Sin cambios en recompensas, historial, perfiles, atajos, autorización, reconexión ni empaquetador.

El usuario confirmó 14/14 pruebas locales, incluido HTTP 404, error sin conexión, compilación sin nuevos warnings y regresión. Publicación de pre-release confirmada; la comparación con una Release estable pública sigue condicionada a su disponibilidad.

## 0.9.1 — integración y diagnóstico

- Historial local acotado a 200 sesiones validadas y finalizadas, agregado de duración y escrituras, fecha UTC, causa de cierre y restauración incierta.
- Registro en el worker tras finalizar la sesión, incluido el cierre normal del trainer; sin inferir recompensas ni modificar el motor.
- Exportación de perfiles sin sobrescribir archivos e importación transaccional sin reemplazar perfiles existentes.
- Comprobación manual de la Release estable mediante el componente Windows PowerShell, sin descarga/instalación automática.
- Resumen de diagnóstico copiable, localización ES/EN, nuevas pruebas unitarias de datos y comparación de versiones.
- Motor, autorización por sesión, reconexión y empaquetador ZIP sin cambios.

El usuario confirmó 18 de 20 pruebas, incluida la compilación Windows; la comprobación de actualizaciones y su prueba sin conexión quedaron pendientes tras un HTTP 404 del repositorio privado.

## 0.9.0 — personalización avanzada

- Hasta 32 perfiles nombrados en profiles.txt, con tres valores y casillas independientes; creación, carga, actualización/renombrado y eliminación confirmada.
- Guardado atómico de perfiles y rechazo de datos inválidos sin sobrescribir archivos ilegibles.
- Atajos F1–F11 y A–Z/0–9 con Ctrl o Alt obligatorio para letras/números; F6–F11 predeterminados, duplicados rechazados y registro por acción.
- Borrador de atajos cancelable, visualización de teclas vigentes y traducciones ES/EN.
- Se conservan las preferencias de v0.8.1, el motor, la autorización, la reconexión y el empaquetador con fechas ZIP normalizadas.
- Pruebas unitarias de perfiles, persistencia, validación de teclas y localización.

El usuario confirmó 18/18 pruebas funcionales y publicación de v0.9.0.

## 0.8.1 — licenciamiento y distribución transparente

- Licencia GPL-3.0-only en Cargo, README y Acerca de; se conserva el archivo LICENSE del repositorio.
- Empaquetado de LICENSE, documentación, notas de Release, SOURCE.txt y avisos de licencias de terceros.
- Exportación del commit y Cargo.lock, vendorización de dependencias y verificación de resolución offline; ZIP de fuentes independiente.
- SHA-256 de ambos ZIP y Release en borrador con notas bilingües desde RELEASE_NOTES.md.
- Pruebas automatizadas del empaquetador (archivos requeridos, avisos, checksums y archivos ocultos).
- Normalización de fechas ZIP fuera del rango válido (incluidas dependencias anteriores a 1980), sin modificar sus archivos originales; prueba de regresión.
- Guía de SmartScreen y enlaces al código fuente correspondiente. No se incorpora firma Authenticode.
- Motor, preferencias, autorización, reconexión y atajos sin cambios.

El usuario confirmó compilación, pruebas, pipeline corregido y publicación de v0.8.1.

## 0.8.0 — identidad y distribución profesional

- Icono original de aplicación en formatos ICO multiresolución, PNG y RGBA; recursos nativos de Windows incrustados en la compilación.
- Propiedades de producto, archivo y versión del EXE sincronizadas con Cargo.
- Panel Acerca de bilingüe, enlaces a GitHub, versiones y reporte de problemas.
- GitHub Actions: pruebas y compilación Windows x64 con lockfile, comprobación de metadatos y paquete ZIP con SHA-256.
- Tags que coincidan con Cargo y apunten a un commit de main crean una Release en borrador después de CI exitosa.
- Motor, configuración, reconexión y atajos conservados sin modificaciones.

El usuario confirmó 14/14 pruebas locales, CI correcta y Release en borrador.

## 0.7.1 — corrección de indicadores visuales

- Sustituye el glifo Unicode de círculo por un círculo sólido dibujado mediante el pintor de egui.
- Conserva colores, etiquetas y significado de los estados en ambos idiomas, con una fila compacta.
- Añade una prueba automatizada para verificar las formas y colores emitidos por egui.
- Sin cambios en el motor, las preferencias, autorización por sesión, reconexión ni atajos.

El usuario confirmó todas las pruebas en Windows, incluida la corrección de los círculos de estado.

## 0.7.0 — interfaz bilingüe

- Selector Español / English con cambio en caliente y persistencia compatible con configuraciones anteriores.
- Localización de etiquetas, estados, avisos, diagnósticos y configuración de atajos mediante un catálogo centralizado.
- Se conservan mensajes internos y registro en español; no se traducen detalles técnicos externos desconocidos.
- Documentación bilingüe y pruebas unitarias de traducción y migración.
- Motor, firmas, cálculos, reconexión, autorización y atajos sin cambios.

El usuario confirmó todas las pruebas funcionales; se reportó un defecto visual en los indicadores corregido en v0.7.1.

## 0.6.1 — restauración de ventana con F11

- Separa la solicitud de restauración de la activación en primer plano. Verifica el estado efectivo mediante las API de Windows.
- Reintentos acotados y asíncronos, con respaldo de restauración sin activación y preservación del nivel de ventana.
- Comprueba el orden de ventanas si Windows no concede el foco, e informa si la ventana quedó desminimizada pero no se confirmó el primer plano.
- F6–F10, configuración de teclas, consentimiento por sesión y motor de recompensas sin modificaciones.
- Pruebas unitarias de decisión y plan de prueba en escritorio con Siempre visible activado y desactivado.

Compilación y todas las pruebas confirmadas por el usuario en Windows.

## 0.6.0 — atajos globales configurables

- F6/F7/F8 marcan o desmarcan EXP, Gil y PD respectivamente, sin aplicar cambios en memoria.
- F9 aplica la selección, F10 desactiva todas las solicitudes, F11 minimiza o restaura la ventana.
- Configuración de teclas F1–F11 con modificadores, validación de duplicados y estados de registro nativo.
- Atajos deshabilitados de forma predeterminada; activación explícita y persistencia de configuración.
- Procesamiento de atajos en un hilo separado, incluido mientras la ventana está minimizada.
- Autorización por sesión vigente, comprobación de antigüedad de solicitudes de teclado, y registro de acciones.
- Pruebas unitarias adicionales de configuración, selección y consentimiento por sesión.

Sin cambios en el motor de recompensas, firmas u offsets. Pendiente de validación en Windows.

## 0.5.1 — corrección de regresiones e instrumentación

- Slider de ancho fijo en ambas vistas, con entrada numérica separada, sin salto por cambios de ancho y con barra de mayor contraste.
- Estados separados para selección, solicitud en espera, multiplicador armado y escritura verificada.
- Consentimiento por sesión, rechazo de reportes antiguos durante desconexión, acuse explícito y bloqueo de Aplicar si falta un reporte vigente.
- Captura de valores elegidos al finalizar el procesamiento de la interfaz y registro de cada orden de aplicación recibida.
- Registro de PID, sesión, cantidades solicitadas, estado armado, relecturas de clase y escrituras verificadas por canal.
- Recuperación de caché de la clase únicamente en una sesión sin escrituras, solicitudes ni restauración incierta. Las sesiones potencialmente modificadas conservan el bloqueo original.
- Literales f32 explícitos; nuevas pruebas de sesión y de la condición de recuperación de solo lectura.

No se alteran las firmas, offsets ni fórmulas de multiplicación. Compilación y pruebas en Windows confirmadas por el usuario.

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
