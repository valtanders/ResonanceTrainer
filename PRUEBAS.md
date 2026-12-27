# Plan de regresión — v0.5.1

Usá una copia del guardado y la misma build 27109489. No uses otros mods de recompensas y no cambies dificultad. No probar todos los valores de una vez: primero valida ×2 y luego, en una partida de prueba, ×5 y ×10.

## A. Compilación

- [ ] Ejecutar `Compilar.bat`; comprobar que las pruebas unitarias y la compilación terminan sin errores.
- [ ] Confirmar que la ventana muestra v0.5.1.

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

## F. Criterio de aceptación

Dar por validada la v0.5.1 sólo cuando compile correctamente, las pruebas unitarias pasen, se repitan las recompensas de la versión previa, la reconexión no reactive escrituras sin confirmación y ambas vistas mantengan el control de la sesión. Conservar v0.4.0 como versión de retorno hasta entonces. Si el estado armado no coincide con el resultado, enviar una captura y las líneas del registro de la misma sesión, sin afirmar que las escrituras acreditaron las recompensas.
