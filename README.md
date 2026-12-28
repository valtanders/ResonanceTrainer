# Resonance Trainer

<img src="assets/resonance.png" alt="Icono original de Resonance Trainer" width="72" />

**Español** · [English](README.en.md)

[![Rust](https://img.shields.io/badge/Rust-2021-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![egui](https://img.shields.io/badge/eframe%20%2F%20egui-0.31.1-5573B3?style=flat-square)](https://github.com/emilk/egui)
[![Windows](https://img.shields.io/badge/Windows-x64-0078D4?style=flat-square&logo=windows&logoColor=white)](https://www.microsoft.com/windows/)
[![Steam](https://img.shields.io/badge/Steam-Build%2027109489-171A21?style=flat-square&logo=steam&logoColor=white)](https://store.steampowered.com/app/3259780/)
![Version](https://img.shields.io/badge/version-1.0.0-64748b?style=flat-square)
[![Licencia GPL v3](https://img.shields.io/badge/license-GPL--3.0--only-blue?style=flat-square)](LICENSE)
![Idiomas](https://img.shields.io/badge/idiomas-ES%20%7C%20EN-5573B3?style=flat-square)
[![Windows CI](https://github.com/valtanders/ResonanceTrainer/actions/workflows/windows.yml/badge.svg?branch=main)](https://github.com/valtanders/ResonanceTrainer/actions/workflows/windows.yml)
![Estado](https://img.shields.io/badge/status-stable-2EA043?style=flat-square)

**Trainer externo de escritorio para FINAL FANTASY RESONANCE (Steam).**

Personalizá la progresión en tu partida mediante multiplicadores independientes de experiencia, dinero y puntos de destreza. Desarrollado en Rust para Windows x64, sin inyección de DLL, sin Cheat Engine como dependencia y sin modificaciones al ejecutable instalado.

> Proyecto independiente, no afiliado a Square Enix ni a Valve.
> Usá una copia de tu guardado y únicamente en tu propia partida local.

- [Características](#características)
- [Compatibilidad](#compatibilidad)
- [Instalación y compilación](#instalación-y-compilación)
- [Cómo usarlo](#cómo-usarlo)
- [Perfiles personalizados](#perfiles-personalizados)
- [Atajos globales](#atajos-globales)
- [Configuración y diagnóstico](#configuración-y-diagnóstico)
- [Arquitectura](#arquitectura)
- [Pruebas y desarrollo](#pruebas-y-desarrollo)
- [Limitaciones y seguridad](#limitaciones-y-seguridad)
- [Licencia y código fuente](#licencia-y-código-fuente)
- [Créditos](#créditos)

## Características

| Función | Descripción |
| :--- | :--- |
| **EXP** | Multiplicador de experiencia de ×1 a ×100. |
| **Gil** | Multiplicador de dinero de ×1 a ×100. |
| **PD / MRP** | Multiplicador de maestría, sujeto al límite del coeficiente del juego. |
| **Perfiles rápidos** | ×1, ×2, ×5, ×10, ×25, ×50 y ×100. |
| **Perfiles personalizados** | Hasta 32 perfiles con nombre, valores y casillas independientes. |
| **Atajos globales** | F1–F11, A–Z y 0–9 con modificadores y validación de conflictos. |
| **Vista compacta** | Reduce el tamaño de la ventana y apila los controles. |
| **Siempre visible** | Mantiene el trainer sobre otras ventanas de escritorio. |
| **Estado por canal** | Distingue selección sin aplicar, solicitud en espera y valor activo. |
| **Guardado de preferencias** | Guarda automáticamente valores, idioma, reconexión, vista y opción Siempre visible. |
| **Acerca de** | Información de producto, compatibilidad y enlaces al repositorio. |
| **Idiomas** | Español e inglés, seleccionables sin reiniciar. |
| **Reconexión automática** | Detecta un nuevo proceso sin reactivar modificaciones automáticamente. |
| **Diagnóstico** | Lecturas de validación, contador de escrituras, resumen copiable y registro local. |
| **Historial** | Hasta 200 sesiones finalizadas con tiempo y escrituras. |
| **Actualizaciones** | Consulta manual de la Release pública de GitHub. |

### Novedades de la v1.0.0

- Bloqueo exclusivo de instancia para el mismo directorio de datos, liberado por el sistema al cerrar el proceso.
- El botón Aplicar y los atajos vuelven a validar la autorización al consumir la solicitud; se descartan las vencidas.
- Se requiere nuevo consentimiento si se recupera un reporte vencido; si el worker se detiene, se muestra estado no disponible.
- Lectura acotada de preferencias, conservación de archivos ilegibles, demasiado grandes o con UTF-8 inválido, y omisión de escrituras idénticas.
- Menor frecuencia de refresco de interfaz inactiva; sondeo del combate y motor de recompensas sin cambios.
- Verificaciones de paquetes, pruebas adicionales y [guía de seguridad](SECURITY.md).

Esta versión es candidata a estable hasta superar la regresión local y CI. Se mantiene la restricción de build de Steam.

### Novedades de la v0.9.2

- La búsqueda manual de actualizaciones distingue una Release estable no accesible (HTTP 404) de una falla de conexión y ofrece abrir Releases en el navegador.
- Mensajes localizados para HTTP 401/403/429, errores del servidor y otras respuestas HTTP.
- Sin cambios en el motor, historial, perfiles, atajos ni reconexión. No se solicitan tokens ni se descargan o instalan actualizaciones.
- La comparación real de versiones requiere una Release estable accesible públicamente.

### Novedades de la v0.9.1

- Historial local de hasta 200 sesiones finalizadas, con fecha UTC, duración, causa de finalización, contadores y aviso de restauración incierta.
- Estadísticas agregadas de las sesiones conservadas, sin inferir batallas ni recompensas acreditadas.
- Importación y exportación de perfiles en formato de texto compatible con v0.9.0; combinación sin sobrescribir perfiles existentes.
- Búsqueda manual de la última Release estable mediante HTTPS, sin descarga ni instalación automática.
- Resumen de diagnóstico copiable, sin direcciones de memoria, PID ni archivos de guardado.
- Motor, selección, consentimiento y reconexión conservados; la instrumentación sólo observa el cierre de sesiones.

### Novedades de la v0.9.0

- Perfiles personalizados: guardar, cargar, actualizar (incluido renombrar) y eliminar con confirmación.
- Hasta 32 perfiles, con valores EXP, Gil y PD independientes y sus casillas; cargar sólo cambia la selección.
- Archivo `profiles.txt` separado, guardado tras cada cambio exitoso; no sobrescribe un archivo que no pudo leer.
- Atajos ampliados: F1–F11 y letras/números con Ctrl o Alt, manteniendo F6–F11 como valores predeterminados.
- Cancelación de un borrador de atajos y visualización de las combinaciones vigentes.
- Sin cambios en firmas, cálculo de recompensas, autorización, reconexión ni empaquetador corregido de v0.8.1.

### Novedades de la v0.8.1

- Licencia GNU GPL versión 3, declarada en Cargo como `GPL-3.0-only` y visible en **Acerca de / About**.
- Archivo LICENSE y avisos de licencias de dependencias incluidos en la distribución.
- ZIP independiente con las fuentes del commit compilado, Cargo.lock, dependencias vendorizadas, configuración sin conexión y scripts de compilación.
- SHA-256 de ambos archivos, enlaces al código fuente del tag y notas bilingües de Release desde `RELEASE_NOTES.md`.
- Guía de SmartScreen; el ejecutable sigue sin firma Authenticode.
- Sin cambios en el motor de recompensas, autorización, preferencias, reconexión o atajos de la v0.8.0.

### Novedades de la v0.8.0

- Icono original con la identidad dorada y azul del trainer, en el ejecutable de Windows, la barra de tareas y Acerca de.
- Metadatos nativos de Windows (producto, descripción, versión y nombre del archivo), derivados de Cargo para evitar números de versión desactualizados.
- Diálogo **Acerca de / About** en ambos idiomas, con enlaces al repositorio, descargas y reporte de problemas.
- Integración continua de Windows x64 en GitHub Actions: pruebas, compilación release, validación de metadatos y paquete ZIP con SHA-256.
- Al subir un tag igual a la versión Cargo y que apunte a un commit de `main`, se prepara una GitHub Release **en borrador** con los archivos de distribución.
- Sin cambios en cálculo de recompensas, autorización, preferencias, reconexión ni atajos de la v0.7.1.

### Novedades de la v0.7.1

- Los indicadores de estado se dibujan como círculos sólidos con egui, sin depender de glifos de la fuente.
- Conserva el color, el texto y significado de cada estado, en español e inglés.
- Corrección exclusivamente visual; no cambia el motor de recompensas, la autorización, las preferencias, la reconexión ni los atajos de la v0.7.0.

### Novedades de la v0.7.0

- Selector **Idioma / Language** junto al título: Español e inglés, sin reiniciar ni desconectar.
- Traducción de controles, estados, avisos, atajos y diagnósticos de la interfaz en tiempo real.
- Preferencia persistente `language=es` o `language=en`; los archivos anteriores siguen siendo válidos y usan español por defecto.
- Catálogo de traducciones en `src/i18n.rs`. Los mensajes internos, registro histórico en español y detalles del sistema operativo conservan su formato original.
- Documentación en [inglés](README.en.md), nuevas pruebas de traducción y migración. Motor, autorización, reconexión y atajos sin cambios respecto de la v0.6.1 validada por el usuario.

### Novedades de la v0.6.1

- F11 comprueba el resultado real de minimizar y restaurar, en vez de asumir que una petición asíncrona fue suficiente.
- La restauración y la solicitud de primer plano se realizan por separado; si la primera vía no funciona, se reintenta mediante el comando nativo de ventana y una restauración sin exigir activación.
- Conserva el tamaño, la posición normal y la preferencia Siempre visible. Si Windows rechaza el foco, se intenta mostrar por encima de la ventana activa sin forzar una activación; el registro indica los estados confirmados y fallos.
- El listener continúa atendiendo los demás atajos durante la transición. No hay cambios en los multiplicadores ni en su autorización.

### Novedades de la v0.6.0

- Atajos globales configurables mediante las API nativas de Windows, sin hooks de teclado ni overlay.
- Selección independiente de EXP, Gil y PD mediante teclas. Aplicar es una acción separada.
- Detección de duplicados y aviso de combinaciones que Windows no pudo registrar.
- Preferencias persistentes, habilitación y deshabilitación global, y registro de acciones.
- Minimizar/restaurar la ventana desde el teclado. Las teclas funcionan sin depender de que el trainer esté en primer plano.
- Aplicación mediante la misma sesión verificada, consentimiento y ruta de comandos que el botón. Las solicitudes de atajo vencidas o de otra sesión se descartan.

### Novedades de la v0.5.1

- Slider de recorrido fijo con entrada numérica independiente y contraste de la barra.
- La elección guardada se distingue de la solicitud, el estado armado y las escrituras verificadas por canal.
- Cada conexión exige consentimiento nuevo. La desconexión explícita ignora reportes anteriores hasta su confirmación; un reporte de más de ocho segundos impide solicitar nuevas escrituras.
- El registro incluye PID, sesión, órdenes recibidas, recompensas solicitadas, estado armado y escrituras verificadas.
- Si cambia la identidad de la clase de combate, sólo una sesión que nunca escribió y no tiene solicitudes ni restauración incierta puede descartar su caché de lectura y volver a buscar la clase. En los demás casos conserva el bloqueo.
- Literales `f32` explícitos en la interfaz para evitar los warnings informados por el compilador.

### Novedades de la v0.5.0

- Interfaz de escritorio rediseñada, con tema oscuro, acentos dorados y tarjetas independientes.
- Dos formatos de presentación: panel completo y compacto.
- Acciones de aplicación y desactivación fijas en la parte inferior.
- Preferencias de presentación persistentes y compatibles con la configuración anterior.
- Versión de la ventana y del encabezado de inicio del registro tomadas de Cargo.

El cálculo y las operaciones de escritura de recompensas, las firmas y los offsets permanecen sin cambios respecto de v0.5.1. La v0.6.0 añade el registro de atajos y autorización vinculada a la sesión, sin cambiar el motor.

Consultá el [historial de cambios](CHANGELOG.md) para conocer las versiones anteriores.

## Compatibilidad

| Dato | Valor |
| :--- | :--- |
| Plataforma | PC / Windows de 64 bits |
| Distribución | Steam |
| Steam App ID | `3259780` |
| Steam Build ID | `27109489` |
| Versión del menú del juego | `1.0.2.0` |
| Proceso | `FFRS-Win64-Shipping.exe` |
| Trainer | `1.0.0` — candidata a estable, en validación |

<details>
<summary>Huella SHA-256 compatible</summary>

```text
B0B3829B3ACEEBA7767656B7EDE8AFF6EB4C6E4D565E543B3ED15A3488E84221
```

El motor identifica el archivo del proceso, verifica su SHA-256 y contrasta las firmas de la build. Las demás huellas y firmas incompatibles se rechazan. Si Steam actualiza el juego, puede ser necesario actualizar el perfil antes de usar el trainer.

</details>

## Instalación y compilación

### Requisitos

- Windows x64.
- [Rust estable actualizado / rustup](https://rustup.rs/). La API de bloqueo de instancia requiere Rust 1.89 o posterior; las dependencias pueden exigir una versión más reciente.
- [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) con Desarrollo de escritorio con C++ y un SDK de Windows.
- Git, si trabajás con el repositorio.

### Desde el código fuente

Cloná el repositorio (si ya lo tenés, entrá directamente en su carpeta):

```cmd
git clone https://github.com/valtanders/ResonanceTrainer.git
cd ResonanceTrainer
```

Para trabajar sobre las novedades que todavía no llegaron a la rama estable, usá `git switch develop` si esa rama está disponible.

Ejecutá:

```cmd
Compilar.bat
```

El script prepara el target x64 de Windows, ejecuta las pruebas unitarias, compila en modo release y copia el binario final en la raíz del proyecto:

```text
ResonanceTrainer.exe
```

Si la compilación falla, no ejecutes una copia antigua del binario por error. El SDK de Windows debe incluir el compilador de recursos `rc.exe` para incrustar el icono y los metadatos.

La primera compilación de la v0.8.0 agrega una dependencia de compilación, `winresource`. Conservá el `Cargo.lock` generado por Cargo y subilo al repositorio; GitHub Actions usa `--locked` para reproducir las dependencias.

<details>
<summary>Compilación manual con Cargo</summary>

```cmd
rustup target add x86_64-pc-windows-msvc
cargo test --target x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

Binario:

```text
target\x86_64-pc-windows-msvc\release\resonance-trainer.exe
```

</details>

La primera compilación requiere conexión para descargar dependencias. El trainer no necesita Internet durante su uso. Si tenés problemas de acceso al proceso, usá el mismo nivel de permisos que el juego; no desactives protecciones del sistema.

### Descargas desde GitHub

Tras validar y publicar una [Release](https://github.com/valtanders/ResonanceTrainer/releases), elegí los archivos de la misma versión:

| Archivo | Contenido |
| :--- | :--- |
| `ResonanceTrainer-v1.0.0-windows-x64.zip` | Ejecutable independiente, README, CHANGELOG, LICENSE, SECURITY, notas de Release, SOURCE.txt y avisos de licencias de dependencias. |
| `ResonanceTrainer-v1.0.0-source.zip` | Código del commit exacto, Cargo.lock, scripts, LICENSE, vendor y configuración Cargo sin conexión. |
| `SHA256SUMS.txt` | Huellas SHA-256 de los dos ZIP. |

El ejecutable no requiere Rust para funcionar. Verificá que el juego coincida con la build compatible.

El archivo `SHA256SUMS.txt` acompaña al ZIP para comprobar su integridad. En PowerShell:

```powershell
Get-FileHash .\ResonanceTrainer-v1.0.0-windows-x64.zip -Algorithm SHA256
Get-FileHash .\ResonanceTrainer-v1.0.0-source.zip -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

Compará **cada** huella con su nombre en SHA256SUMS.txt. No ejecutes un archivo si el hash difiere o no podés confirmar su procedencia. La comprobación SHA-256 confirma integridad respecto a la referencia, no una firma digital ni autenticidad por sí sola.

#### Microsoft Defender SmartScreen

El ejecutable aún no está firmado con Authenticode. SmartScreen puede mostrar una advertencia de editor desconocido cuando se descarga un programa sin reputación establecida. No es una garantía de seguridad ni una detección concluyente de malware. Descargá sólo desde el repositorio oficial, verificá las huellas y analizá el archivo con las protecciones de Windows. Si tenés dudas, revisá y compilá el código fuente por tu cuenta. No desactives SmartScreen, Defender ni otras protecciones. Más información: [Documentación de Microsoft](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation).

#### Compilar desde el paquete de fuentes sin descargar crates

Descomprimí el ZIP de fuentes completo. Con Rust estable, el target Windows x64 y el SDK/MSVC ya instalados, ejecutá:

```cmd
cargo test --locked --offline --target x86_64-pc-windows-msvc
cargo build --locked --offline --release --target x86_64-pc-windows-msvc
```

La configuración `.cargo/config.toml` apunta a las dependencias entregadas en `vendor/`. No elimines esas carpetas. La instalación inicial del propio toolchain o SDK es independiente y puede requerir Internet.

## Cómo usarlo

1. Iniciá el juego desde Steam y cargá una partida de prueba.
2. Abrí `ResonanceTrainer.exe` y pulsá **Detectar juego**.
3. Esperá hasta que se muestre **Juego verificado**.
4. Seleccioná un perfil rápido, cargá un perfil personalizado o ajustá individualmente EXP, Gil y PD/MRP.
5. Confirmá que hiciste una copia del guardado y pulsá **Aplicar / actualizar**.
6. Esperá a que cada canal pase de **En espera** a **Armado** según su propia validación. Completá la batalla y revisá los resultados.
7. Al terminar, pulsá **Desactivar todo** y **Desconectar** antes de cerrar el juego.

### Estados de los multiplicadores

| Estado | Significado |
| :--- | :--- |
| Normal ×1 | No hay un multiplicador activo en ese canal. |
| Selección sin aplicar | La preferencia visual difiere de la última solicitud aceptada por el motor. |
| En espera | Se solicitó un cambio, pero su fuente aún no se validó o activó. |
| Armado ×N | El motor tiene armado ese multiplicador; no prueba que se haya acreditado una recompensa. |
| Estado no confirmado | No se recibió un reporte reciente o se espera desconectar. |
| Escrituras verificadas | Cantidad de escrituras con lectura posterior coincidente en esta sesión, incluidas restauraciones. |

**Guardar ahora** conserva los ajustes; no activa recompensas. Incluso con una preferencia ×5 guardada, un proceso nuevo inicia con los tres canales activos a ×1. La casilla de confirmación debe aceptarse de nuevo y hay que aplicar explícitamente.

**Vista compacta** y **Siempre visible** son opcionales. Para mantener visible la ventana sobre el juego, usá modo ventana o ventana sin bordes; la pantalla completa exclusiva puede impedirlo. No se inyecta un overlay.

### Ejemplo de recompensas

Prueba registrada en la v0.3.1, con combates equivalentes en la build objetivo:

| Recompensa | Sin multiplicador | Con ×2 |
| :--- | ---: | ---: |
| Experiencia | 630 | 1260 |
| Gil | 660 | 1320 |
| PD | 59 | 117 |

El PD puede variar por redondeo; la composición de enemigos, dificultad y bonificaciones naturales influyen en los resultados. Los valores no certifican las versiones posteriores ni los perfiles más altos.

## Perfiles personalizados

En **Recompensas de batalla**, expandí **Perfiles personalizados**.

1. Ajustá los tres multiplicadores y sus casillas; por ejemplo EXP ×5 habilitado, Gil ×25 deshabilitado y PD ×2 habilitado.
2. Escribí un nombre y elegí **Guardar como nuevo**. Los nombres admiten de 1 a 32 caracteres, sin caracteres de control; no se aceptan duplicados sin distinguir mayúsculas.
3. Seleccioná un perfil guardado y pulsá **Cargar perfil**. Se recuperan valores y casillas, pero el juego no se modifica hasta **Aplicar / actualizar** o el atajo de aplicación.
4. **Actualizar valores** guarda la selección actual en el perfil elegido; **Renombrar perfil** cambia sólo su nombre, conservando los valores guardados. Para eliminar, pulsá **Eliminar perfil** y confirmá.

Se conservan hasta 32 perfiles. El perfil se guarda de inmediato cuando la operación se completa; **Guardar ahora** sigue guardando las preferencias corrientes, no sobrescribe perfiles. Eliminar un perfil no modifica ni la selección actual ni las recompensas activas. El selector no carga perfiles automáticamente, ni se activa uno al reiniciar. El archivo `profiles.txt` es independiente de `settings.txt`: si no existe, la lista inicia vacía; si no se puede leer, se bloquea su edición hasta solucionar el problema y reintentar. La v1.0.0 impide una segunda instancia compatible en el mismo directorio de datos. No ejecutes versiones anteriores ni otros trainers a la vez.

En **Importar / exportar perfiles**, indicá la ruta absoluta de un archivo (por defecto, profiles-export.txt dentro de la carpeta local del trainer). **Exportar perfiles** crea un archivo nuevo y rechaza cualquier ruta ya existente. **Importar perfiles** combina el contenido con tu lista: los duplicados idénticos se omiten y un nombre coincidente con valores distintos, un formato inválido o superar 32 perfiles cancela toda la importación. No modifica la selección actual ni consentimiento. Podés copiar la ruta de un archivo desde el Explorador, incluso entre comillas.

## Atajos globales

En la sección **Atajos globales** del trainer, pulsá **Habilitar**. La migración desde versiones anteriores deja los atajos desactivados para no interceptar combinaciones de otras aplicaciones sin confirmación.

| Tecla predeterminada | Acción |
| :---: | :--- |
| F6 | Marcar/desmarcar EXP |
| F7 | Marcar/desmarcar Gil |
| F8 | Marcar/desmarcar PD/MRP |
| F9 | Aplicar la selección completa |
| F10 | Desactivar todos los multiplicadores activos o pendientes |
| F11 | Minimizar/restaurar el trainer |

**F6–F8 no aplican ni restauran recompensas por sí solas:** operan sobre las casillas y conservan los valores elegidos. Después de modificar la selección, F9 aplica las tres preferencias; cada canal desmarcado solicita ×1. F10 desactiva el motor, sin borrar tus preferencias.

F9 requiere conexión válida, consentimiento explícito en esa sesión y un reporte vigente. Si se reinicia el juego, el motor permanece desactivado hasta confirmar de nuevo. F10 no necesita consentimiento. No se repiten acciones al mantener una tecla presionada.

En **Configurar teclas** se puede seleccionar F1–F11 con modificadores opcionales Ctrl, Alt y Shift; también A–Z y 0–9 de la fila superior con Ctrl o Alt obligatorio (Shift opcional). F12 y teclas de escritura sin Ctrl ni Alt no se admiten. Las asignaciones actuales se muestran junto a cada acción. **Cancelar cambios** descarta el borrador; **Restablecer teclas** prepara F6–F11, que deben guardarse explícitamente. Evitá Ctrl+C, Ctrl+V y combinaciones que uses para editar o trabajar. Guardar la configuración no escribe en el juego. Los duplicados se rechazan; si Windows no puede registrar alguna combinación, se informa por separado, sin sustituirla silenciosamente. Cambiá la combinación o reintentá el registro. El resto de atajos disponibles sigue operando. Deshabilitar libera las teclas globales.

Las teclas funcionan en segundo plano, incluso mientras el trainer está minimizado. F11 minimiza a la barra de tareas, no oculta permanentemente la ventana. Desde v0.6.1 se verifica la restauración y se solicita el primer plano por separado; Windows puede restringir la activación de una aplicación en segundo plano. Si no se confirma, se informa en el registro y puede reintentarse o recuperarse desde la barra de tareas. Las combinaciones globales pueden interferir con otras aplicaciones, por lo que conviene deshabilitarlas cuando no las uses. No se registra el resto de las pulsaciones del teclado.

## Configuración y diagnóstico

El botón **Acerca de** muestra la versión, licencia, build compatible y enlaces a GitHub, incluido el código del tag de esa versión; no envía datos del juego ni modifica la partida. La conexión a Internet sólo se usa al abrir voluntariamente un enlace o al pulsar **Buscar actualizaciones**. La consulta HTTPS de la Release pública usa Windows PowerShell integrado (sin perfiles, sin credenciales ni ejecución de código remoto), con un tiempo máximo de espera de aproximadamente 22 segundos y sin bloquear la interfaz. Si una versión más reciente está publicada, se muestra un enlace a Releases; no descarga ni instala archivos. Si GitHub no responde, se informa el error y el trainer permanece utilizable. Si devuelve HTTP 404, no hay una Release estable accesible públicamente: el repositorio puede ser privado o sólo tener pre-releases. El botón ofrece abrir Releases en el navegador, utilizando la sesión iniciada por el usuario allí; no solicita ni almacena tokens de GitHub. La comparación real de versiones requiere una Release estable accesible públicamente. HTTP 401, 403, 429, errores del servidor y otras respuestas HTTP se informan por separado de una falla de transporte.

El selector de idioma se encuentra junto a Vista compacta y Siempre visible. El cambio de idioma no aplica ni desactiva multiplicadores, conserva la sesión y se guarda igual que las demás preferencias. Los avisos del sistema operativo pueden conservar su propio idioma.

Los archivos se guardan localmente en:

```text
%APPDATA%\ResonanceTrainer\
├── instance.lock
├── settings.txt
├── profiles.txt
├── session-history.txt
├── trainer.log
└── trainer.previous.log  (si el registro ya rotó)
```

- **instance.lock:** archivo de bloqueo del sistema; es normal que permanezca tras cerrar. No lo borres mientras el trainer está abierto.
- **settings.txt:** elecciones de cada canal, idioma y opciones de interfaz, guardadas automáticamente tras editar o mediante Guardar ahora. No contiene solicitudes de escritura activas. Lectura limitada a 64 KiB. Si no se puede leer o decodificar, cerrá el trainer y mové una copia del archivo antes de regenerarlo. El parser conserva los valores por defecto seguros para campos de texto no reconocidos.
- **profiles.txt:** perfiles nombrados y sus tres valores/casillas, guardados al crear, actualizar, renombrar, eliminar o importar. No incluye órdenes activas ni consentimiento.
- **session-history.txt:** hasta las 200 últimas conexiones validadas y finalizadas, con fecha UTC, duración, causa y contadores de escrituras. El worker guarda al terminar la sesión (incluido cierre normal del trainer); un cierre forzado puede no quedar registrado. No sobrescribe historial ilegible. No registra batallas ganadas ni recompensas acreditadas.
- **trainer.log:** eventos de conexión, solicitudes, avisos y errores. Se rota alrededor de 512 KiB y conserva una copia anterior. No registra partidas ni volcados de memoria. Se mantiene en español, independientemente del idioma de la interfaz.

La sección **Diagnóstico · solo lectura** muestra la clase de combate, las recompensas base por enemigo, el coeficiente original de PD/MRP y el acceso al registro. Los contadores por canal incluyen escrituras verificadas y restauraciones durante la sesión; no contabilizan batallas ni certifican las recompensas finales. **Copiar resumen de diagnóstico** permite pegar un resumen técnico en un reporte sin incluir PID, direcciones de memoria ni partidas. El panel **Historial de sesiones** pagina las últimas 200 sesiones terminadas y agrega sus contadores; una reconexión validada constituye una sesión nueva. Desactivar todo, sin desconectar, no crea una entrada adicional. Los totales son de las sesiones conservadas, no de toda la vida de la aplicación.

## Arquitectura

| Tecnología | Uso |
| :--- | :--- |
| Rust 2021 | Aplicación y lógica del motor. |
| eframe / egui 0.31.1 | Interfaz gráfica nativa con renderizado Glow. |
| windows-sys 0.59 | Acceso a las API de Windows. |
| sha2 0.10 | Validación de la huella del binario. |
| winresource 0.1.34 | Icono y metadatos PE (sólo en compilación). |
| GitHub Actions | Compilación, pruebas y empaquetado de versiones. |
| Cargo | Dependencias, pruebas y compilación. |

```text
ResonanceTrainer/
├── Cargo.toml        # Paquete, versión y dependencias
├── build.rs          # Recursos de Windows
├── assets/           # Icono original (PNG, ICO y RGBA)
├── .github/workflows/windows.yml # CI y Release en borrador
├── scripts/           # Empaquetado y pruebas de distribución
├── LICENSE            # GNU GPL v3
├── RELEASE_NOTES.md   # Notas de Release bilingües
├── Compilar.bat      # Pruebas y compilación automatizadas
├── CHANGELOG.md      # Historial de cambios
├── PRUEBAS.md        # Plan de regresión
├── README.md
├── README.en.md      # Documentación en inglés
└── src/
    ├── main.rs        # Interfaz y ciclo de vida
    ├── i18n.rs         # Idiomas y catálogo de mensajes
    ├── branding.rs     # Icono, enlaces y Acerca de
    ├── theme.rs       # Identidad visual y componentes
    ├── session.rs     # Worker y comandos de sesión
    ├── session_view.rs # Control de reportes y consentimiento
    ├── hotkey_config.rs # Configuración y validación de teclas
    ├── hotkey_state.rs # Preferencias y autorización compartidas
    ├── hotkeys.rs      # Registro global nativo de Windows
    ├── window_toggle.rs # Restauración asíncrona verificada de la ventana
    ├── engine.rs      # Lectura, aplicación y restauración
    ├── windows.rs     # Acceso al proceso y memoria
    ├── history.rs     # Historial acotado y estadísticas
    ├── history_ui.rs  # Presentación del historial
    ├── updates.rs     # Comprobación manual de versión
    ├── update_ui.rs   # Estado asíncrono de la consulta
    ├── saved_profiles.rs # Modelo y almacenamiento de perfiles
    ├── profiles_ui.rs # Editor de perfiles
    ├── profile.rs     # Perfil de compatibilidad
    ├── pattern.rs     # Resolución de firmas
    ├── rewards.rs     # Cálculo y límites
    ├── reconnect.rs   # Reconexión controlada
    ├── settings.rs    # Persistencia de preferencias
    └── diagnostics.rs # Registro local rotativo
```

La interfaz envía comandos al worker de sesión mediante canales de mensajes. El worker conserva la propiedad del motor y devuelve reportes de estado. Las preferencias se guardan por separado y nunca habilitan escrituras al iniciar una sesión.

## Pruebas y desarrollo

```cmd
cargo test --target x86_64-pc-windows-msvc
```

El proyecto incluye pruebas unitarias de firmas, desplazamientos RIP, cálculo sin acumulación, límites, conflictos, preferencias, perfiles, reconexión y registro.

| Validación | Estado |
| :--- | :--- |
| v0.3.1: EXP / Gil ×2 y PD con redondeo | Validado en el equipo de prueba |
| v0.4.0: compilación y persistencia | Comprobado por el usuario |
| v0.5.0: compilación | Compiló en Windows; se informaron ocho warnings de literales f32 |
| v0.5.0: regresión | Fallos reportados en multiplicadores y sliders; el log no registró solicitudes de aplicación |
| v0.5.1: compilación, regresión y nueva instrumentación | Validado por el usuario en Windows |
| v0.6.0: registro global, configuración y regresión | Validado por el usuario, excepto restauración de F11 |
| v0.6.1: corrección de restauración F11 | Validado por el usuario en Windows |
| v0.7.0: idiomas y persistencia | Todas las pruebas funcionales confirmadas por el usuario; defecto visual en indicadores |
| v0.7.1: indicadores de estado | Todas las pruebas confirmadas en Windows |
| v0.8.0: distribución e identidad | Pruebas locales, CI y Release en borrador confirmadas por el usuario |
| v0.8.1: licenciamiento y distribución | Pruebas y publicación confirmadas por el usuario, incluida la corrección ZIP |
| v0.9.0: personalización avanzada | 18/18 pruebas funcionales y Release publicada, confirmado por el usuario |
| v0.9.1: integración y diagnóstico | 18/20 pruebas confirmadas; búsqueda de actualizaciones y prueba sin conexión pendientes |
| v0.9.2: corrección de actualizaciones | 14/14 pruebas locales confirmadas y pre-release publicada |
| v1.0.0: consolidación | Candidata a estable; regresión Windows y CI pendientes |

Seguí el [plan de pruebas](PRUEBAS.md) antes de promover una nueva versión a estable.

### Ramas

- `main`: versiones estables después de las pruebas.
- `develop`: integración y validación de nuevas funcionalidades.

Antes de integrar cambios, ejecutá las pruebas y verificá que la aplicación funciona con la build objetivo. No incluyas `target/`, binarios compilados ni archivos locales de configuración en los commits.

### Integración continua y releases

El workflow [Windows x64 CI and release](.github/workflows/windows.yml) se ejecuta sobre pushes en `develop` y `main`, pull requests hacia esas ramas y ejecución manual. Usa Rust estable, ejecuta las pruebas con `--locked`, compila para `x86_64-pc-windows-msvc` y comprueba los metadatos del EXE. El workflow comprueba LICENSE y las notas, exporta el commit con git archive, conserva las dependencias con cargo vendor y valida su resolución offline. Ejecuta también las pruebas de empaquetado en Python. Ambos ZIP, SHA256SUMS.txt y RELEASE_NOTES.md quedan disponibles como artefacto durante 14 días, sujeto a la configuración de GitHub.

Para generar la Release en borrador:

1. Probá localmente y subí a `develop` todos los cambios, incluido `Cargo.lock`.
2. Verificá que el workflow termine correctamente en GitHub Actions.
3. Integrá la versión validada a `main` y subí esa rama.
4. Desde `main`, creá y publicá el tag que corresponda al valor de Cargo:

```cmd
git tag -a v1.0.0 -m "Resonance Trainer v1.0.0"
git push origin v1.0.0
```

El flujo comprueba que el tag coincide con Cargo y pertenece a `main`. Sólo si pasan las pruebas crea una Release en borrador con ambos ZIP, SHA-256 y la descripción de RELEASE_NOTES.md. Revisá las notas, archivos de licencia y fuentes antes de publicar manualmente. Actualizá RELEASE_NOTES.md junto con Cargo.toml en cada versión futura. Las dependencias vendorizadas y los avisos de terceros se incluyen como parte de la distribución; revisá sus condiciones antes de publicar. Este flujo no sobrescribe una Release ya existente. Si GitHub rechaza el paso de creación, verificá los permisos de Actions en el repositorio; el job de build sólo necesita lectura, y el de release tiene permiso de escritura de contenidos.

Para v1.0.0, una vez validadas las pruebas y CI, publicá como Release normal, sin marcar pre-release. La comparación real se puede comprobar desde v0.9.2 tras la publicación si el repositorio es público.

## Limitaciones y seguridad

Consultá [SECURITY.md](SECURITY.md) para las precauciones de uso local y [REVIEW.md](REVIEW.md) para la revisión técnica.

- No se modifica el ejecutable en disco ni se editan directamente partidas guardadas.
- EXP y Gil escalan valores base por enemigo, no los totales de dinero o experiencia del personaje. El juego calcula y entrega las recompensas al finalizar el combate.
- PD/MRP modifica el coeficiente de la fila de dificultad actual. Se limita a 100; por ejemplo, si el valor original es 1,5, ×100 se traduce en un máximo aproximado de ×66,67 efectivo.
- El motor valida identidades y conserva originales y últimos valores escritos; evita volver a multiplicar un valor ya escalado y no fuerza escrituras si detecta cambios inesperados. Límite de valores base por enemigo: 100.000.000.
- Activá antes de derrotar a los enemigos: una batalla muy breve puede terminar antes de que el sondeo externo detecte sus fuentes.
- No cambies la dificultad ni combines otros trainers o mods de recompensas durante una sesión activa. El mecanismo externo de lectura y escritura no es atómico respecto de la lógica del juego.
- La restauración se intenta al desactivar, desconectar o cerrar normalmente. Una restauración no confirmada requiere reiniciar el juego. Un cierre forzado no garantiza restauración. Reiniciar descarta cambios en memoria pero **no revierte las recompensas ya obtenidas**.
- No está garantizada la compatibilidad con nuevas builds de Steam.

## Licencia y código fuente

Este proyecto se distribuye bajo la [GNU General Public License, versión 3](LICENSE), identificador SPDX `GPL-3.0-only`. Los paquetes de distribución incluyen LICENSE y avisos de licencias de terceros. Sus componentes conservan sus respectivas licencias.

- [Código del tag v1.0.0](https://github.com/valtanders/ResonanceTrainer/tree/v1.0.0).
- El ZIP de fuentes correspondiente al ejecutable se distribuye junto al ZIP binario en [Releases](https://github.com/valtanders/ResonanceTrainer/releases/tag/v1.0.0).
- El archivo SOURCE.txt del ZIP binario indica dónde obtener ese paquete.

No se distribuyen archivos, arte ni música del juego.

## Créditos

- Katzy: tabla Cheat Engine v1.36 para Steam 1.0.2.0, build 27109489 (referencia técnica para contrastar firmas).
- neoru-droid: `FinalFantasyResonance_EN_v1.1.CT` (referencia para estructuras de Unreal Engine y fuentes de recompensas).
- [Rust](https://www.rust-lang.org/), [egui](https://github.com/emilk/egui) y sus dependencias.

Implementación propia en Rust. No se redistribuyen las tablas de referencia, sus scripts ni ejecutables del juego.
