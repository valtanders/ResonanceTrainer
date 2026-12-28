# Plan de regresión — v0.8.1

Usá una copia del guardado y la misma build 27109489. No uses otros mods de recompensas y no cambies dificultad. No probar todos los valores de una vez: primero valida ×2 y luego, en una partida de prueba, ×5 y ×10.

## A. Compilación

- [ ] Ejecutar `Compilar.bat`; comprobar que las pruebas unitarias y la compilación terminan sin errores.
- [ ] Confirmar que la ventana muestra v0.8.1.

El BAT ejecuta `cargo test` en Windows x64. En esta entrega no se ha podido ejecutar Rust/Cargo. Si falla, copiar el mensaje de error completo, sin usar un ejecutable viejo.

## B. Perfiles y guardado

- [ ] Elegir ×5: los tres controles quedan en ×5, pero Activo permanece ×1 hasta Aplicar.
- [ ] Desmarcar Gil: debe conservar sus ajustes, con multiplicador efectivo ×1 al aplicar.
- [ ] Cambiar un valor, esperar un segundo, cerrar/reabrir el trainer. Preferencias conservadas, todos los activos ×1.
- [ ] Probar lectura de una configuración anterior de v0.3.1.
- [ ] Confirmar que Guardar ahora funciona y el registro puede abrirse.

## C. Regresión de recompensas

En la partida de prueba del usuario, una batalla base produjo 630 EXP, 660 Gil y 59 PD con remate aturdido. Con idéntica composición, dificultad y bonificaciones:

| Perfil | EXP esperada | Gil esperado | PD |
| --- | ---: | ---: | --- |
| ×1 | 630 | 660 | 59 observado |
| ×2 | 1260 | 1320 | 117 observado |
| ×5 | 3150 | 3300 | aprox. ×5; redondeo nativo |
| ×10 | 6300 | 6600 | aprox. ×10; redondeo nativo |
| ×25 | 15750 | 16500 | aprox. ×25; redondeo nativo |
| ×50 | 31500 | 33000 | aprox. ×50; redondeo nativo |
| ×100 | 63000 | 66000 | limitado por coeficiente MRP máximo de 100 |

Los ejemplos no son garantías: los enemigos, las bonificaciones y los límites internos del juego deben ser los mismos. Con coeficiente original MRP 1,5, el perfil ×100 está limitado a un coeficiente 100 (~66,67× efectivo). La interfaz avisa de este límite.

- [ ] Prueba ×2 de los tres canales, con el mismo combate de referencia.
- [ ] Repite un combate con ×2: los resultados no deben acumularse.
- [ ] Desactiva todo; repite combate a ×1.
- [ ] Prueba EXP y Gil (y MRP por separado) ×5, luego ×10. Desactiva después de cada prueba.
- [ ] Sólo si estas pruebas pasan y es necesario, prueba valores mayores en la copia del guardado.

## D. Reconexión

- [ ] Con el juego cerrado, pulsar Detectar. Con Reconexión automática marcada aparece espera.
- [ ] Iniciar el juego y cargar la partida: una conexión nueva verificada; todos los activos ×1.
- [ ] Aplicar un perfil con confirmación, desactivar todo y cerrar el juego.
- [ ] Reiniciarlo mientras el trainer sigue abierto: PID nuevo, sesión nueva, activos ×1. La casilla de confirmación debe volver a estar desmarcada.
- [ ] Confirmar y pulsar Aplicar para activar otra vez.
- [ ] Desconectar, reiniciar juego: no se debe reconectar hasta nuevo Detectar.
- [ ] Con Reconexión automática desmarcada, cerrar y abrir juego: no reconecta solo.

Si da error de conexión, el registro debe mostrar el aviso. No intentes forzar un hash incompatible. Si hay un error de ejecución mientras el juego sigue vivo, se exige reiniciarlo. La detección y verificación de firmas pueden demorar; la interfaz permanece en el hilo gráfico mientras se buscan.

## E. Rediseño y preferencias de ventana

- [ ] Verificar tema oscuro, título y versión correcta. En panel completo se muestran tres tarjetas cuando hay espacio suficiente.
- [ ] Activar Vista compacta, comprobar que la ventana se achica y las recompensas se apilan. Todos los controles y avisos deben ser accesibles, incluso si es necesario desplazarse.
- [ ] Cambiar entre vistas y reducir/ampliar el tamaño manualmente; no perder la selección, canal activo, sesión ni confirmación.
- [ ] Comprobar que Aplicar / actualizar y Desactivar todo se mantienen a mano al desplazar el contenido.
- [ ] Cambiar un multiplicador: comprobar que el estado activo no cambia hasta Aplicar. Probar solicitud en espera al aplicar antes de entrar en combate.
- [ ] Activar Siempre visible, alternar con Bloc de notas u otra ventana normal y verificar que el trainer queda arriba. Desactivar y repetir; debe dejar de imponer esa prioridad.
- [ ] Probar Siempre visible con el juego en modo ventana o sin bordes. La pantalla completa exclusiva puede impedir que se vea.
- [ ] Seleccionar vista compacta, Siempre visible y perfil ×5; guardar, desactivar y desconectar, cerrar y volver a abrir. El tamaño inicial y las opciones deben recuperarse, pero los tres canales deben iniciar a ×1 y el consentimiento debe estar desmarcado.
- [ ] Abrir Diagnóstico y confirmar que muestra lecturas, escrituras y acceso al registro.
- [ ] Verificar que una advertencia de restauración o MRP bloqueado permanece visible si se presenta durante las pruebas; no provocar errores deliberadamente en una partida importante.
- [ ] Arrastrar los tres sliders en 1, 9, 10, 50, 99 y 100, despacio y en ambos sentidos. La barra no debe desaparecer ni desplazarse al variar el número.
- [ ] Editar directamente el valor numérico. Verificar el rango ×1–×100 y que seleccionar no equivale a activar.
- [ ] Comprobar perfil, firmas, offsets y cálculo sin cambios; sólo se añade al motor instrumentación y readquisición del caché en una sesión estrictamente de lectura.
- [ ] Al cambiar de mapa **sin haber aplicado nada**, comprobar que una invalidación de clase permite volver a buscarla. El contador de relecturas puede aumentar, sin escrituras. No forzar errores con una sesión modificada.
- [ ] Confirmar copia y aplicar ×2. El log debe mostrar `Aplicar recibido`, valores solicitados correctos, PID/sesión y escrituras verificadas por canal. Realizar una batalla equivalente y comprobar los resultados reales.
- [ ] Reiniciar el juego y observar nuevo PID y nueva sesión, **Normal ×1**, solicitudes ×1 y escrituras verificadas 0/0/0. El valor elegido puede conservarse, pero no debe armarse automáticamente.
- [ ] Desconectar manualmente: durante la espera no se debe permitir aplicar; después del acuse no debe mostrar estados armados ni reconectar hasta Detectar.
- [ ] Confirmar que los ocho warnings de Stroke::new desaparecieron.

## F. Atajos globales

- [ ] Al migrar desde v0.5.1, las preferencias anteriores se conservan y los atajos están inicialmente deshabilitados.
- [ ] Habilitar Atajos globales y comprobar disponibilidad de F6–F11. Una combinación no disponible debe mostrar un aviso, sin bloquear las demás.
- [ ] Configurar ×2, ×5 y ×10 individualmente. Con el trainer sin foco y sin solicitudes previas, pulsar F6/F7/F8: sólo cambia la casilla correspondiente y conserva el número seleccionado; no hay escrituras nuevas.
- [ ] Presionar las mismas teclas otra vez: desmarcan sus canales sin modificar el estado armado del motor.
- [ ] Mantener presionada una tecla: una sola acción hasta soltarla y volver a pulsar.
- [ ] Con un perfil parcialmente seleccionado, pulsar F9 sin consentimiento: no se aplica ninguna modificación. Confirmar copia y F9: los canales habilitados se solicitan con sus factores, los demás a ×1.
- [ ] Cambiar una casilla mediante F6–F8 mientras hay multiplicadores armados: no se restauran hasta F9 o F10. Comprobar el estado de motor y selección.
- [ ] F10 cancela todos los canales armados y pendientes, pero conserva preferencias y números. Repetir la batalla en ×1.
- [ ] En el escritorio, SIN juego abierto y con Siempre visible desmarcado, pulsar F11. Esperar a que se minimice; abrir otra ventana (p. ej. Bloc de notas); pulsar F11 de nuevo. Debe restaurarse y quedar visible por encima, sin depender de que el icono parpadee.
- [ ] Repetir el ciclo al menos cinco veces, con foco del escritorio y de otra aplicación. Verificar en el log «minimización confirmada» y «restaurada y en primer plano» o «restaurada sobre la ventana activa, sin cambiar el foco».
- [ ] Repetir con Siempre visible marcado y desmarcado; verificar que la preferencia no cambie después del ciclo. Repetir en modo compacto.
- [ ] Probar una ventana maximizada y verificar que se restaure correctamente o que se preserve su posición normal durante la recuperación.
- [ ] Pulsar F11 durante la transición; no debe invertir accidentalmente una restauración en curso. Si Windows deniega el foco, comprobar el aviso y volver a pulsar F11.
- [ ] Con el trainer minimizado o en transición, F6–F10 siguen operando. Revisar estados al restaurar. Probar también desde el juego en modo ventana/sin bordes.
- [ ] Configurar Ctrl + F6 para EXP. Guardar: la combinación anterior deja de ejecutarse; la nueva funciona. Intentar asignarla a Gil también: el guardado debe rechazarse.
- [ ] Cerrar y abrir el trainer: las combinaciones y habilitación se recuerdan, pero nunca las escrituras activas ni el consentimiento.
- [ ] Reconectar el juego: F9 no aplica hasta confirmar la copia para el PID/sesión nuevos. F10 debe seguir siendo seguro.
- [ ] Deshabilitar atajos y comprobar que dejan de actuar. Cerrar el trainer y comprobar que las teclas vuelven a quedar disponibles para otros programas.
- [ ] Revisar el log: se distinguen solicitudes mediante atajo y mediante interfaz, y aparecen avisos de rechazos y configuración.

## G. Idiomas y persistencia (nuevo)

- [ ] Abrir la v0.8.1 con preferencias de la v0.8.0: conserva el idioma, perfil, casillas, vista y atajos. Si las preferencias proceden de v0.6.1, inicia en español.
- [ ] Sin detectar el juego, elegir English: título de secciones, botones, casillas, mensajes de conexión, acciones fijas y configuración de atajos aparecen en inglés.
- [ ] Expandir Diagnostics y Configure hotkeys, alternar a Español y de vuelta a English: las secciones siguen abiertas y los controles conservan sus valores.
- [ ] Cambiar el idioma en vista compacta y completa; verificar que sliders, textos y botones no se superponen y que todas las acciones sigan accesibles.
- [ ] Elegir English, esperar el guardado automático, cerrar y abrir: debe conservar English y las preferencias, sin multiplicadores armados. En settings.txt aparece `language=en`.
- [ ] Volver a Español y pulsar Guardar ahora; verificar `language=es`. En una configuración anterior o con un valor inválido, el idioma predeterminado es Español.
- [ ] Detectar, confirmar copia y aplicar ×2. Cambiar de idioma sin desconectar: PID, sesión, consentimiento, selección y canales armados no se reinician. No deben enviarse nuevas solicitudes de aplicación por el cambio de idioma.
- [ ] Probar F6–F11 en ambos idiomas (incluida restauración), aviso de F9 bloqueado sin consentimiento y combinación duplicada. Comprobar que los estados y mensajes se traducen, con las mismas teclas y números.
- [ ] Verificar reconexión con English: nuevo PID/sesión, Normal ×1 y confirmación desmarcada.
- [ ] Abrir registro desde ambos idiomas: el mismo archivo permanece en español y conserva los detalles técnicos. Los errores nativos del sistema operativo pueden aparecer en su idioma original.
- [ ] En un combate equivalente, confirmar que cambiar de idioma no altera las recompensas.

## H. Indicadores visuales (v0.7.1)

- [ ] Confirmar que el indicador de conexión muestra un círculo sólido gris, verde o del color de su estado, no un cuadrado vacío.
- [ ] Comprobar círculos grises en Normal ×1, ámbar en En espera ×N y verdes en Armado ×N.
- [ ] Confirmar que la disponibilidad de atajos (6/6 y cada atajo registrado) también usa círculos sólidos.
- [ ] Alternar español/inglés y vista completa/compacta; los círculos permanecen alineados, los textos legibles y los controles accesibles.
- [ ] Redimensionar la ventana; comprobar que la fila de atajos no oculta sus botones y que las tarjetas no se superponen.
- [ ] Aplicar ×2 en una partida de prueba, confirmar los estados, realizar una batalla y desactivar. Verificar que los resultados no cambian respecto de v0.7.0.
- [ ] Ejecutar F6–F11 y comprobar reconexión con multiplicadores desactivados.

## I. Identidad y distribución (v0.8.0)

- [ ] Ejecutar Compilar.bat: Cargo actualiza Cargo.lock, compila recursos nativos y pasa las pruebas, incluidas las de icono y traducción.
- [ ] Verificar icono original del EXE en Explorador de archivos, en la ventana y en la barra de tareas.
- [ ] En Propiedades > Detalles del EXE: Producto Resonance Trainer, versión de producto 0.8.1 y versión de archivo 0.8.1.0.
- [ ] Abrir Acerca de en español e inglés; confirmar nombre, versión, build Steam, icono y textos completos. Cerrar con botón y con X; no debe cambiar selección ni consentimiento.
- [ ] Seguir los enlaces GitHub a repositorio, Releases y reporte de problema; verificar destino en navegador (no se requiere crear un issue).
- [ ] Comprobar Acerca de en compacto, completo y Siempre visible, y abrir/cerrar con multiplicadores armados; revisar que la selección y motor no se modifiquen.
- [ ] Confirmar puntos de estado, F6–F11, reconexión y multiplicadores, con una batalla de referencia y copia de guardado.
- [ ] Subir cambios a develop, incluyendo Cargo.lock; comprobar que GitHub Actions ejecuta pruebas, compila y valida metadatos.
- [ ] Descargar el artefacto Windows de GitHub Actions; descomprimir y comprobar el ejecutable y documentación; comparar SHA-256 del ZIP con SHA256SUMS.txt.
- [ ] Sólo tras validar en develop, integrar a main y subir tag v0.8.1. Verificar que se crea una Release en borrador con el ZIP y checksum después del build exitoso.
- [ ] Revisar la Release, licencia y notas antes de publicarla manualmente.

## J. Licencia y fuentes (v0.8.1)

- [ ] Actualizar develop y verificar que LICENSE sigue intacto y Cargo.toml declara GPL-3.0-only.
- [ ] Compilar: verificar v0.8.1 y las pruebas Rust, sin modificar comportamiento de las recompensas.
- [ ] Acerca de / About muestra la licencia y los enlaces a las fuentes y LICENSE del tag (el tag nuevo aún no existe antes de publicarlo).
- [ ] GitHub Actions ejecuta Python packaging tests, compila, valida metadatos y resuelve Cargo offline desde vendor usando una caché nueva.
- [ ] Descargar el artefacto; verificar ambas huellas SHA-256.
- [ ] ZIP Windows incluye EXE, LICENSE, SOURCE.txt, documentación, notas, imagen y THIRD_PARTY_LICENSES/README.md.
- [ ] ZIP de fuentes contiene LICENSE, Cargo.toml, Cargo.lock, build.rs, src, assets, vendor, .cargo/config.toml y archivos .cargo-checksum.json.
- [ ] Descomprimir fuentes y ejecutar cargo test y cargo build con --locked --offline usando el toolchain ya instalado.
- [ ] Verificar que los avisos de terceros son accesibles y revisar las condiciones de sus licencias antes de publicar.
- [ ] Después de validar develop, integrar main y publicar el tag v0.8.1. Verificar borrador con ambos ZIP, checksums y las notas personalizadas de RELEASE_NOTES.md; no publicar hasta revisar.
- [ ] Confirmar que SmartScreen se documenta como advertencia de reputación, sin firma Authenticode ni instrucciones para desactivar protecciones.

## K. Criterio de aceptación

Dar por validada la v0.8.1 sólo cuando compile correctamente, las pruebas unitarias pasen, se repitan las recompensas de la versión previa, la reconexión no reactive escrituras sin confirmación y ambas vistas mantengan el control de la sesión. Conservar v0.8.0 como versión de retorno hasta entonces. Si el estado armado no coincide con el resultado, enviar una captura y las líneas del registro de la misma sesión, sin afirmar que las escrituras acreditaron las recompensas.
