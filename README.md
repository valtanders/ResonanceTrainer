# Resonance Trainer 0.4.0 — estabilidad y usabilidad

Aplicación externa de escritorio escrita en Rust para **FINAL FANTASY RESONANCE (Steam, Windows x64)**. No necesita Cheat Engine, UE4SS ni inyecta DLL. No modifica el ejecutable en disco ni edita los archivos de guardado.

## Compatibilidad y estado de las pruebas

- Versión del menú: 1.0.2.0.
- Steam App ID: 3259780; Build ID: 27109489.
- Proceso: FFRS-Win64-Shipping.exe.
- SHA-256 del archivo indicado por el usuario: `B0B3829B3ACEEBA7767656B7EDE8AFF6EB4C6E4D565E543B3ED15A3488E84221`.
- El código **bloquea** otros hashes o firmas incompatibles.
- Los offsets de EXP/Gil y el patrón MRP provienen de una referencia anterior (1.0.1.0). La versión 0.3.1 compiló y se probó en el PC del usuario: en combates equivalentes se observaron 630/660/59 (EXP/Gil/PD) sin modificar y 1260/1320/117 con ×2. Se repitió el resultado ×2 en dos combates. La diferencia de un PD es compatible con el redondeo. Estos resultados no certifican todavía la v0.4.0 ni los multiplicadores mayores.

## Compilar en tu PC

1. Instalá Rust estable para Windows desde https://rustup.rs/ (si no está instalado). Para el toolchain MSVC necesitás Microsoft C++ Build Tools con el componente Desarrollo para el escritorio con C++ y el SDK de Windows.
2. Extraé todo este ZIP en una carpeta de tu elección.
3. Ejecutá `Compilar.bat`. Ejecuta las pruebas unitarias, luego compila para Windows x64 y copia el ejecutable final `ResonanceTrainer.exe` junto al BAT.
4. Si aparece algún error, copiá el mensaje completo. No ejecutes un binario de una compilación anterior si falla.

Equivalente en PowerShell, en la carpeta que contiene Cargo.toml:

```powershell
rustup target add x86_64-pc-windows-msvc
cargo test --target x86_64-pc-windows-msvc
cargo build --release --target x86_64-pc-windows-msvc
```

Resultado: `target\x86_64-pc-windows-msvc\release\resonance-trainer.exe`.

La primera compilación descarga las dependencias. No se requiere conexión a Internet al ejecutar el trainer. Si Windows no permite abrir el proceso, usá el mismo nivel de permisos que el juego; no se modifica ni se desactiva ninguna protección del sistema.

## Novedades de la versión 0.4.0

- Perfiles rápidos ×2, ×5, ×10, ×25, ×50 y ×100, más retorno a ×1. Seleccionan los valores de los tres canales, pero no los activan. Podés ajustar cada canal después.
- Guardado automático de preferencias con espera de 600 ms al terminar de editar, escritura en archivo temporal y reemplazo de la configuración previa. Conserva la lectura de `settings.txt` de versiones anteriores. Si falla, informa y reintenta aproximadamente cada cinco segundos.
- Reconexión automática opcional: después del primer Detectar, busca el nuevo proceso cada tres segundos cuando no hay conexión. Cada nuevo proceso se identifica y valida desde cero, con un motor nuevo. Nunca vuelve a aplicar preferencias de forma automática; hay que confirmar la copia y pulsar Aplicar.
- Máximo tres intentos de conexión por PID. Si no se logra, puede reintentarse manualmente. Tras un error en una sesión todavía viva o una restauración no confirmada, bloquea la adquisición del mismo PID hasta que el juego se reinicie.
- Desconectar / Cancelar búsqueda cancela la monitorización. Una solicitud de aplicación de otra sesión se descarta.
- Registro local acotado en `%APPDATA%\ResonanceTrainer\trainer.log`, accesible desde el botón Abrir registro de diagnóstico. Se conserva una copia anterior al rotar alrededor de 512 KiB. Registra detecciones, solicitudes, avisos y errores; no guarda volcados de memoria ni partidas.
- Se conserva el motor de la v0.3.1 sin cambios, incluyendo firmas, offsets, lógica de escrituras y restauración. Se añade una advertencia cuando el límite de MRP impide el multiplicador seleccionado exacto.
- Léase [PRUEBAS.md](PRUEBAS.md) para la regresión y las pruebas con perfiles altos.

## Funciones conservadas de la versión 0.3.1

- El botón Aplicar / actualizar se habilita al conectar y confirmar la copia de guardado, incluso fuera de combate.
- Las tres solicitudes son independientes. Las que no tienen aún una fuente validada permanecen en espera, sin escribir memoria hasta validar.
- El botón permite también aplicar los tres valores a ×1. Desactivar todo cancela además todas las solicitudes pendientes.
- Los estados En espera y Activo permiten distinguir las solicitudes de la activación real. MRP no se rearma automáticamente tras invalidarse una fila.
- Cerrá la versión anterior antes de compilar y ejecutar la nueva.

## Protocolo de primera prueba

**Usá una partida de prueba o una copia de tu guardado.** No uses otras tablas, trainers o mods de recompensas a la vez. No cambies la dificultad durante la prueba.

1. Iniciá el juego y cargá la partida. Antes de activar nada, ganá una batalla sencilla sin bonificaciones excepcionales y anotá EXP, Gil y MRP normales. Si es posible, repetí contra el mismo tipo y cantidad de enemigos con la misma dificultad y equipo.
2. Abrí el trainer y pulsá "Detectar juego". La lectura inicial puede demorar. El motor calcula el hash, contrasta dos firmas de la build y resuelve las estructuras UE.
3. Entrá en una batalla. La sección "Comprobación de solo lectura" debe mostrar la clase de combate y los valores base de los enemigos detectados. La EXP y Gil mostradas son valores por unidad de batalla; no necesariamente el total final, pues el juego aplica sus propias bonificaciones.
4. Marcá que tenés una copia del guardado. **Primera prueba: únicamente EXP ×2**, dejando Gil y MRP en ×1. Pulsá "Aplicar / actualizar", esperá que indique Activo: 2x y que aumente el contador de escrituras, y terminá el combate. Compará con la recompensa natural.
5. "Desactivar todo". Probá únicamente Gil ×2, después únicamente MRP ×2, y finalmente los tres juntos. MRP requiere que se detecte una única firma válida y una fila de dificultad con coeficiente plausible. Si no se valida, se bloquea.
6. Compartí una captura de la sección de comprobación y de los resultados de batalla (sin trainer y con trainer). Así se pueden verificar o corregir los offsets de la build instalada.
7. Antes de cerrar el juego, pulsá "Desactivar todo" y luego "Desconectar". El cierre normal del trainer también intenta una restauración.

La activación no se conserva entre ejecuciones: sólo se guardan las preferencias de los tres controles. Si la aplicación se cierra a la fuerza, la restauración no está garantizada. Reiniciar el juego descarta cambios de memoria, pero **no deshace las recompensas ya ganadas**.

## Diseño técnico

- Detecta el proceso por nombre y obtiene el módulo y su ruta mediante ToolHelp.
- Restringe operaciones al binario con la huella conocida.
- Analiza el PE x64 en disco y verifica las firmas RIP relativas en el módulo vivo; no aplica parches de código.
- Resuelve FNamePool, GUObjectArray y CPP_BtlUnitParameter. Sólo considera objetos de esa clase que representan enemigos y fuerza comprobaciones de identidad antes de las escrituras.
- EXP y Gil: modifica las recompensas base por enemigo, no los totales de nivel, dinero o inventario. Las recompensas deben ser procesadas por el juego al ganar.
- MRP: modifica el coeficiente flotante de la fila de dificultad actual. Se limita el coeficiente final a 100 (al igual que la referencia). Por eso valores altos pueden quedar limitados.
- Cada multiplicador es independiente, de ×1 a ×100; ×1 equivale a normal. Se rechazan valores por enemigo fuera del rango 0–100.000.000, por prudencia.
- Mantiene originales y últimos valores escritos; evita multiplicar el valor ya escalado. No restaura direcciones cuya identidad ya no puede verificarse ni sobreescribe cambios inesperados.
- Worker separado de la interfaz; escaneo de nuevos objetos aproximadamente cada 400 ms y actualizaciones aproximadamente cada 100 ms (reales según el tiempo de lectura). Activá antes de derrotar a los enemigos. La naturaleza de sondeo externo puede hacer que encuentros muy breves no se detecten a tiempo.
- Si MRP cambia de fila de dificultad mientras está modificado, desactiva MRP y señala que la restauración de la fila anterior no se pudo confirmar. Reiniciá el juego para descartar ese cambio en memoria.
- Usa permisos de lectura y escritura únicamente sobre el proceso del juego. Las escrituras son de cuatro bytes en los datos identificados; no ejecuta código dentro del juego.

## Estado de validación

- Se inspeccionaron las dos tablas CT, sin ejecutar Lua ni ensamblador.
- Se verificaron estáticamente los offsets, firmas y datos de perfil contra los archivos aportados.
- Se incluyen pruebas unitarias de patrones, desplazamientos RIP, multiplicación sin acumulación, límites, conflictos, perfiles, preferencias, reconexión y rotación del registro.
- **La v0.4.0 no se compiló ni se ejecutó en este entorno:** no dispone de Rust/Cargo ni de Windows ni de una instalación del juego. El script Compilar.bat realiza pruebas y compilación en tu PC.
- La v0.3.1 fue validada con ×2 en tu PC; la regresión de v0.4.0, la reconexión y los multiplicadores mayores permanecen pendientes de prueba. No se garantiza compatibilidad con actualizaciones del juego.
- Los chequeos de identidad reducen el riesgo, pero el acceso externo a memoria no es atómico respecto de la lógica del juego.

## Referencias técnicas

- Katzy, Cheat Engine Table v1.36 para Steam 1.0.2.0, build 27109489, archivo aportado por el usuario: firmas usadas únicamente como verificación de versión.
- neoru-droid, `FinalFantasyResonance_EN_v1.1.CT`, archivo aportado por el usuario: identificación de estructuras UE 5.6 y fuentes de recompensas.
- Implementación propia en Rust a partir de dichos datos; no contiene las tablas, sus scripts ni ejecutables ajenos.
