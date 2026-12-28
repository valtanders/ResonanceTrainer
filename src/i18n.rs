//! Localization at the presentation boundary. Internal diagnostics remain canonical.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    Spanish,
    English,
}
impl Language {
    pub fn code(self) -> &'static str {
        match self { Self::Spanish => "es", Self::English => "en" }
    }
    pub fn parse(code: &str) -> Self {
        match code { "en" => Self::English, _ => Self::Spanish }
    }
    pub fn native_name(self) -> &'static str {
        match self { Self::Spanish => "Español", Self::English => "English" }
    }
}

/// Translate a fixed label. Unknown values remain unchanged.
pub fn tr<'a>(lang: Language, source: &'a str) -> &'a str {
    if lang == Language::Spanish { return source; }
    TEXTS.iter().find_map(|(es, en)| (*es == source).then_some(*en)).unwrap_or(source)
}

/// Translate stored notices and reports on demand, preserving technical values.
/// Logs remain in the original language, regardless of UI language.
pub fn message(lang: Language, source: &str) -> String {
    if lang == Language::Spanish { source.to_owned() } else { english(source, 0) }
}
fn english(source: &str, depth: usize) -> String {
    if depth >= 6 { return source.to_owned(); }
    let fixed = tr(Language::English, source);
    if fixed != source { return fixed.to_owned(); }
    // Hotkey and per-channel prefixes are technical identifiers, not translated.
    if let Some((prefix, rest)) = source.split_once(": ") {
        if matches!(prefix, "EXP" | "Gil" | "MRP") || is_key(prefix) {
            return format!("{prefix}: {}", english(rest, depth + 1));
        }
    }
    for &(pattern, translation) in TEMPLATES {
        if let Some(values) = captures(pattern, source) {
            if let Some(result) = render(translation, &values, depth) { return result; }
        }
    }
    source.to_owned()
}
fn is_key(prefix: &str) -> bool {
    let mut parts = prefix.rsplit(" + ");
    let Some(key) = parts.next() else { return false; };
    let function = key.strip_prefix('F').and_then(|s| s.parse::<u8>().ok())
        .is_some_and(|n| (1..=11).contains(&n));
    let character = key.len() == 1
        && key.as_bytes().first().is_some_and(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    let mut ctrl_or_alt = false;
    for modifier in parts {
        if !matches!(modifier, "Ctrl" | "Alt" | "Shift") { return false; }
        ctrl_or_alt |= matches!(modifier, "Ctrl" | "Alt");
    }
    function || (character && ctrl_or_alt)
}
// Match the whole input, not an arbitrary substring. The delimiter following
// each slot must be nonempty except for a trailing slot.
fn captures<'a>(pattern: &str, input: &'a str) -> Option<Vec<&'a str>> {
    let mut pieces = pattern.split("{}").peekable();
    let mut remaining = input.strip_prefix(pieces.next()?)?;
    let mut result = Vec::new();
    while let Some(delimiter) = pieces.next() {
        if pieces.peek().is_none() {
            result.push(remaining.strip_suffix(delimiter)?);
            remaining = "";
        } else {
            let (value, tail) = remaining.split_once(delimiter)?;
            result.push(value);
            remaining = tail;
        }
    }
    remaining.is_empty().then_some(result)
}
// {} inserts the original technical value; {t} translates a nested notice.
fn render(template: &str, values: &[&str], depth: usize) -> Option<String> {
    let mut output = String::new();
    let mut tail = template;
    let mut values = values.iter();
    while let Some((prefix, rest)) = tail.split_once('{') {
        output.push_str(prefix);
        let (slot, remaining) = rest.split_once('}')?;
        let value = *values.next()?;
        match slot {
            "" => output.push_str(value),
            "t" => output.push_str(&english(value, depth + 1)),
            _ => return None,
        }
        tail = remaining;
    }
    output.push_str(tail);
    values.next().is_none().then_some(output)
}

const TEXTS: &[(&str, &str)] = &[
    ("No hay una versión estable accesible públicamente (HTTP 404).", "No publicly accessible stable release (HTTP 404)."),
    ("El repositorio puede ser privado o contener sólo versiones preliminares. Revisá Releases en tu navegador.", "The repository may be private or only have pre-releases. Check Releases in your browser."),
    ("Abrir Releases en el navegador", "Open Releases in browser"),
    ("GitHub requiere autorización (HTTP 401).", "GitHub requires authorization (HTTP 401)."),
    ("GitHub rechazó la consulta (HTTP 403). Puede ser un límite de la API o una restricción de acceso.", "GitHub rejected the request (HTTP 403). An API limit or access restriction may apply."),
    ("Límite de consultas de GitHub alcanzado (HTTP 429). Reintentá más tarde.", "GitHub request limit reached (HTTP 429). Try again later."),
    ("Historial de sesiones", "Session history"),
    ("Cargando historial…", "Loading history…"),
    ("El historial puede no estar guardado. Revisá el archivo local y reiniciá el trainer.", "History may not be saved. Check the local file and restart the trainer."),
    ("Últimas 200 sesiones finalizadas. Incluye restauraciones; no mide batallas ni recompensas obtenidas.", "Last 200 completed sessions. Includes restoration writes; does not measure battles or earned rewards."),
    ("Todavía no hay sesiones finalizadas registradas.", "No completed sessions recorded yet."),
    ("Más recientes", "Newer"),
    ("Más antiguas", "Older"),
    ("Restauración incierta", "Uncertain restoration"),
    ("Desconexión manual", "Manual disconnect"),
    ("Juego cerrado", "Game closed"),
    ("Error de sesión", "Session error"),
    ("Trainer cerrado", "Trainer closed"),
    ("Formato de historial desconocido.", "Unknown history format."),
    ("El historial supera el tamaño permitido.", "History exceeds the allowed size."),
    ("Importar / exportar perfiles", "Import / export profiles"),
    ("Ruta absoluta del archivo:", "Absolute file path:"),
    ("Exportar perfiles", "Export profiles"),
    ("Importar perfiles", "Import profiles"),
    ("Exportar crea un archivo nuevo. Importar combina perfiles sin reemplazar los existentes; un conflicto cancela la operación.", "Export creates a new file. Import merges profiles without replacing existing ones; a conflict cancels the operation."),
    ("Ingresá una ruta absoluta válida.", "Enter a valid absolute path."),
    ("Perfiles exportados correctamente.", "Profiles exported successfully."),
    ("No hay perfiles nuevos para importar.", "No new profiles to import."),
    ("Buscar actualizaciones", "Check for updates"),
    ("Consultando GitHub…", "Checking GitHub…"),
    ("Sólo consulta la Release pública de GitHub cuando lo solicitás; no descarga ni instala actualizaciones.", "Checks the public GitHub release only when requested; does not download or install updates."),
    ("Versión local no válida.", "Invalid local version."),
    ("GitHub devolvió una versión no reconocida.", "GitHub returned an unrecognized version."),
    ("No se encontró Windows PowerShell.", "Windows PowerShell was not found."),
    ("La consulta de versiones agotó el tiempo de espera.", "The update check timed out."),
    ("No se pudo consultar GitHub. Revisá la conexión o reintentá más tarde.", "Could not reach GitHub. Check your connection or retry later."),
    ("No se recibió una versión.", "No version was received."),
    ("La consulta de versiones se interrumpió.", "The update check was interrupted."),
    ("Copiar resumen de diagnóstico", "Copy diagnostic summary"),
    ("Resumen de diagnóstico copiado.", "Diagnostic summary copied."),
    ("Perfiles personalizados", "Custom profiles"),
    ("No se sobrescribirá el archivo de perfiles. Revisalo antes de reintentar.", "The profile file will not be overwritten. Check it before retrying."),
    ("Reintentar lectura", "Retry loading"),
    ("Perfil guardado:", "Saved profile:"),
    ("Ninguno", "None"),
    ("Cargar perfil", "Load profile"),
    ("Nombre:", "Name:"),
    ("Guardar como nuevo", "Save as new"),
    ("Actualizar valores", "Update values"),
    ("Renombrar perfil", "Rename profile"),
    ("Perfil renombrado. Los valores guardados no cambian.", "Profile renamed. Saved values are unchanged."),
    ("Eliminar perfil", "Delete profile"),
    ("¿Eliminar el perfil seleccionado?", "Delete the selected profile?"),
    ("Confirmar eliminación", "Confirm deletion"),
    ("Cancelar", "Cancel"),
    ("Cancelar cambios", "Discard changes"),
    ("Perfil cargado. Pulsá Aplicar para activarlo.", "Profile loaded. Press Apply to activate it."),
    ("Perfil guardado. No modifica recompensas.", "Profile saved. Rewards are unchanged."),
    ("Perfil actualizado. No modifica recompensas.", "Profile updated. Rewards are unchanged."),
    ("Perfil eliminado. La selección actual no cambia.", "Profile deleted. The current selection is unchanged."),
    ("Guardar o cargar un perfil sólo afecta las preferencias; Aplicar sigue siendo necesario.", "Saving or loading a profile only affects preferences; Apply is still required."),
    ("El nombre del perfil contiene caracteres de control.", "Profile names cannot contain control characters."),
    ("El nombre del perfil debe tener entre 1 y 32 caracteres.", "Profile names must contain 1 to 32 characters."),
    ("Ya existe un perfil con ese nombre.", "A profile with that name already exists."),
    ("Se alcanzó el límite de 32 perfiles.", "The 32-profile limit has been reached."),
    ("Perfil no encontrado.", "Profile not found."),
    ("Formato de perfiles desconocido.", "Unknown profile format."),
    ("El archivo de perfiles supera el tamaño permitido.", "The profile file exceeds the allowed size."),
    ("Idioma", "Language"),
    ("Acerca de", "About"),
    ("Código fuente de esta versión", "Source code for this version"),
    ("Licencia:", "License:"),
    ("Trainer externo para FINAL FANTASY RESONANCE.", "Standalone trainer for FINAL FANTASY RESONANCE."),
    ("Proyecto independiente, no afiliado a Square Enix ni a Valve.", "Independent project, not affiliated with Square Enix or Valve."),
    ("Usá una copia del guardado y únicamente en tu partida local.", "Back up your save and use only in your own local game."),
    ("Repositorio en GitHub", "GitHub repository"),
    ("Versiones y descargas", "Releases and downloads"),
    ("Reportar un problema", "Report an issue"),
    ("Cerrar", "Close"),
    ("Vista compacta", "Compact view"),
    ("Siempre visible", "Always on top"),
    ("Mantiene la ventana sobre otras; no es un overlay del juego.", "Keeps the window above others; this is not an in-game overlay."),
    ("Habilitar", "Enable"),
    ("Elegido:", "Selected:"),
    ("Efectivo ×1", "Effective ×1"),
    ("Sin conexión · sin armar", "Disconnected · not armed"),
    ("Estado no confirmado", "Unconfirmed state"),
    ("Normal ×1", "Normal ×1"),
    ("Sin estado de sesión actual", "No current session state"),
    ("Selección sin aplicar", "Unapplied selection"),
    ("Selección coincide con la solicitud", "Selection matches request"),
    ("Escrituras verificadas: —", "Verified writes: —"),
    ("Desconectando…", "Disconnecting…"),
    ("Motor sin reporte reciente", "No recent engine report"),
    ("Juego verificado", "Game verified"),
    ("Validando juego…", "Verifying game…"),
    ("Esperando juego / reconexión", "Waiting for game / reconnect"),
    ("Sin conexión", "Disconnected"),
    ("Detectar juego", "Detect game"),
    ("Desconectar", "Disconnect"),
    ("Cancelar búsqueda", "Cancel search"),
    ("Reconexión automática", "Auto reconnect"),
    ("Vuelve a detectar el juego, sin reactivar multiplicadores.", "Detects the game again without reactivating multipliers."),
    ("Recompensas de batalla", "Battle rewards"),
    ("Perfiles", "Presets"),
    ("Experiencia", "Experience"),
    ("Dinero", "Money"),
    ("Maestría", "Mastery"),
    ("PD / MRP", "MRP"),
    ("PD/MRP bloqueado si la firma o la fila de dificultad no se valida.", "MRP blocked if the signature or difficulty row fails validation."),
    ("Atajos globales", "Global hotkeys"),
    ("Desactivados", "Disabled"),
    ("Deshabilitar", "Disable"),
    ("Configurar teclas", "Configure hotkeys"),
    ("Habilitar atajos globales", "Enable global hotkeys"),
    ("F6–F8 (por defecto) sólo cambian las casillas; Aplicar confirma los valores. F1–F11 admiten modificadores opcionales. Letras y números requieren Ctrl o Alt; evitá combinaciones de edición o de otras aplicaciones.", "F6–F8 (by default) only toggle selections; Apply confirms the values. F1–F11 support optional modifiers. Letters and digits require Ctrl or Alt; avoid editing and other application shortcuts."),
    ("Configuración nueva aún no guardada.", "New configuration not saved yet."),
    ("Desactivado", "Disabled"),
    ("Registrando…", "Registering…"),
    ("Disponible", "Available"),
    ("Guardar configuración de teclas", "Save hotkey settings"),
    ("Restablecer teclas", "Reset hotkeys"),
    ("Reintentar registro", "Retry registration"),
    ("Diagnóstico · solo lectura", "Diagnostics · read-only"),
    ("resuelta", "resolved"),
    ("pendiente", "pending"),
    ("Incluye escrituras de restauración; no certifica el resultado de la batalla.", "Includes restoration writes; does not certify the battle result."),
    ("Entrá en combate para ver las recompensas base por enemigo.", "Enter battle to see base rewards per enemy."),
    ("Coeficiente MRP: aún no validado", "MRP coefficient: not validated yet"),
    ("Abrir registro", "Open log"),
    ("Confirmo la copia del guardado para esta sesión.", "I confirm I backed up my save for this session."),
    ("Aplicar / actualizar", "Apply / update"),
    ("Desactivar todo", "Disable all"),
    ("Guardar ahora", "Save now"),
    ("Detectá el juego para habilitar Aplicar.", "Detect the game to enable Apply."),
    ("Esperando un reporte vigente. No se aceptan nuevas aplicaciones.", "Waiting for a current report. New apply requests are not accepted."),
    ("Confirmá la copia para habilitar Aplicar.", "Confirm your backup to enable Apply."),
    ("Aplicá antes de derrotar a los enemigos. Guardar ahora no activa nada.", "Apply before defeating enemies. Save now does not activate anything."),
    ("Restauración no confirmada. Cerrá el juego y revisá el guardado de prueba.", "Restoration unconfirmed. Close the game and check your test save."),
    ("No cambies dificultad ni uses otros trainers. Desactivá y desconectá antes de salir.", "Do not change difficulty or use other trainers. Disable and disconnect before exiting."),
    ("Abrí el juego y elegí Detectar.", "Open the game and select Detect."),
    ("El motor no está disponible. Reiniciá el trainer.", "The engine is unavailable. Restart the trainer."),
    ("Motor no disponible", "Engine unavailable"),
    ("Solicitud descartada: venció o cambió la autorización. Volvé a pulsar Aplicar.", "Request discarded: it expired or authorization changed. Press Apply again."),
    ("Guardando preferencias…", "Saving preferences…"),
    ("Preferencias guardadas automáticamente.", "Preferences saved automatically."),
    ("Desconexión solicitada; esperando confirmación del motor.", "Disconnect requested; awaiting engine confirmation."),
    ("Perfil normal seleccionado. Pulsá Aplicar o Desactivar todo para restaurar.", "Normal preset selected. Press Apply or Disable all to restore."),
    ("Configuración de atajos guardada. No modifica recompensas.", "Hotkey settings saved. Rewards are unchanged."),
    ("Cancelando solicitudes pendientes y restaurando valores.", "Cancelling pending requests and restoring values."),
    ("No se encontró APPDATA para el registro.", "APPDATA could not be found for the log."),
    ("Preferencias cargadas; multiplicadores no activados.", "Preferences loaded; multipliers not activated."),
    ("El tamaño del módulo cargado no coincide con el ejecutable.", "The loaded module size does not match the executable."),
    ("Build verificada. Buscando unidades…", "Build verified. Searching for units…"),
    ("Array UE inválido", "Invalid UE array"),
    ("Chunk UE inválido", "Invalid UE chunk"),
    ("El array cambió durante la lectura", "The array changed during reading"),
    ("Cambió la clase de unidades. Detené el trainer y reiniciá el juego.", "The unit class changed. Stop the trainer and restart the game."),
    ("La identidad de una unidad modificada cambió; no se reutiliza su valor como base.", "A modified unit's identity changed; its value will not be reused as a base."),
    ("Multiplicadores fuera del rango 1–100.", "Multipliers outside the 1–100 range."),
    ("MRP bloqueado: firma no válida o fila de dificultad invalidada. EXP y Gil son independientes.", "MRP blocked: invalid signature or difficulty row. EXP and Gil are independent."),
    ("No se pudo verificar la escritura", "The write could not be verified"),
    ("Campo en conflicto", "Conflicting field"),
    ("La fila de dificultad cambió. MRP desactivado. Reiniciá el juego para descartar la modificación anterior.", "The difficulty row changed. MRP disabled. Restart the game to discard the previous modification."),
    ("Otro cambio afectó el coeficiente MRP. No se sobrescribió.", "Another change affected the MRP coefficient. It was not overwritten."),
    ("La fila MRP cambió durante la operación.", "The MRP row changed during the operation."),
    ("No se pudo verificar MRP", "MRP could not be verified"),
    ("El juego se cerró.", "The game closed."),
    ("Solicitud en espera: se activará cada multiplicador al validar su fuente.", "Request pending: each multiplier will activate when its source is validated."),
    ("Multiplicadores armados. Se aplican a las fuentes de recompensa.", "Multipliers armed. Applied to reward sources."),
    ("Lectura validada. Entrá en combate para comprobar EXP y Gil.", "Read validated. Enter battle to verify EXP and Gil."),
    ("Esperando la clase de unidades del juego.", "Waiting for the game's unit class."),
    ("El proceso cambió durante la conexión. Se exige una nueva detección.", "The process changed during connection. A new detection is required."),
    ("Estado inicial inesperado: conexión rechazada. Reiniciá el juego.", "Unexpected initial state: connection rejected. Restart the game."),
    ("Atajo descartado: venció o cambió la autorización.", "Shortcut discarded: authorization expired or changed."),
    ("Solicitud descartada: cambió o se cerró la sesión del juego.", "Request discarded: the game session changed or closed."),
    ("Solicitud aceptada; las fuentes pendientes se validan por separado.", "Request accepted; pending sources are validated separately."),
    ("Solicitudes pendientes canceladas.", "Pending requests cancelled."),
    ("Desconectado; restauración no confirmada. Reiniciá el juego antes de una nueva prueba.", "Disconnected; restoration unconfirmed. Restart the game before another test."),
    ("Desconectado por el usuario; búsqueda cancelada.", "Disconnected by user; search cancelled."),
    ("Juego cerrado. Esperando el nuevo proceso; multiplicadores desactivados.", "Game closed. Waiting for a new process; multipliers disabled."),
    ("Juego cerrado; multiplicadores desactivados.", "Game closed; multipliers disabled."),
    ("Esperando que abras el juego…", "Waiting for you to open the game…"),
    ("Este proceso quedó bloqueado tras un error. Cerrá y reiniciá el juego.", "This process was blocked after an error. Close and restart the game."),
    ("Validando SHA-256, módulo y firmas del juego…", "Verifying game SHA-256, module and signatures…"),
    ("Conectado. Confirmá el guardado de prueba para activar multiplicadores.", "Connected. Confirm your test-save backup to activate multipliers."),
    ("Enumeración de procesos incompleta", "Incomplete process enumeration"),
    ("Hay más de una instancia del juego. Cerrá las adicionales.", "Multiple game instances found. Close the additional instances."),
    ("Abrí el juego y volvé a detectar.", "Open the game and detect again."),
    ("El juego se cerró durante la detección.", "The game closed during detection."),
    ("No se encontró el módulo x64.", "The x64 module was not found."),
    ("Dirección de lectura inválida", "Invalid read address"),
    ("Dirección de escritura inválida", "Invalid write address"),
    ("Ejecutable PE x64 inválido", "Invalid x64 PE executable"),
    ("Patrón vacío", "Empty pattern"),
    ("Desplazamiento inválido", "Invalid displacement"),
    ("El juego u otro mod cambió el campo", "The game or another mod changed the field"),
    ("Desbordamiento", "Overflow"),
    ("Recompensa fuera del límite de seguridad", "Reward outside the safety limit"),
    ("No se encontró APPDATA", "APPDATA could not be found"),
    ("Ruta inválida", "Invalid path"),
    ("Ventana nativa no disponible", "Native window unavailable"),
    ("Ventana nativa no disponible.", "Native window unavailable."),
    ("Atajos globales desactivados.", "Global hotkeys disabled."),
    ("marcado", "enabled"),
    ("desmarcado", "disabled"),
    ("Marcar / desmarcar EXP", "Toggle EXP selection"),
    ("Marcar / desmarcar Gil", "Toggle Gil selection"),
    ("Marcar / desmarcar PD", "Toggle MRP selection"),
    ("Aplicar selección", "Apply selection"),
    ("Minimizar / restaurar", "Minimize / restore"),
    ("Sin modificadores", "No modifiers"),
    ("La ventana del trainer ya no es válida.", "The trainer window is no longer valid."),
    ("No se encontró APPDATA para el registro", "APPDATA could not be found for the log"),
    ("solicitud vencida; volvé a pulsar la tecla.", "request expired; press the key again."),
    ("Aplicar bloqueado. Detectá el juego y confirmá la copia en esta sesión.", "Apply blocked. Detect the game and confirm the backup for this session."),
    ("esperando la transición de ventana en curso.", "waiting for the ongoing window transition."),
    ("minimizar ventana en curso.", "minimizing window."),
    ("minimización confirmada.", "minimization confirmed."),
    ("restaurada y en primer plano.", "restored and in foreground."),
    ("restaurada sobre la ventana activa, sin cambiar el foco.", "restored above the active window, without changing focus."),
];

const TEMPLATES: &[(&str, &str)] = &[
    ("GitHub no está disponible temporalmente (HTTP {}).", "GitHub is temporarily unavailable (HTTP {})."),
    ("GitHub devolvió una respuesta HTTP {} no admitida.", "GitHub returned an unsupported HTTP {} response."),
    ("La consulta de versiones finalizó con código {}.", "The update check exited with code {}."),
    ("Sesiones finalizadas: {}", "Completed sessions: {}"),
    ("Tiempo conectado: {}", "Connected time: {}"),
    ("Escrituras totales: {}", "Total writes: {}"),
    ("Sesiones con restauración incierta: {}", "Sessions with uncertain restoration: {}"),
    ("Página {} de {}", "Page {} of {}"),
    ("No se pudo leer el historial: {}", "Could not read history: {t}"),
    ("No se pudo guardar el historial: {}", "Could not save history: {t}"),
    ("Conflicto al importar el perfil: {}", "Conflicting profile on import: {}"),
    ("No se pudieron exportar los perfiles: {}", "Could not export profiles: {t}"),
    ("Perfiles importados: {}. No se modifica la selección.", "Imported profiles: {}. The current selection is unchanged."),
    ("Nueva versión disponible: v{}", "New version available: v{}"),
    ("No hay una versión estable más reciente (publicada: v{}).", "No newer stable version (published: v{})."),
    ("No se pudo iniciar la consulta: {}", "Could not start the update check: {t}"),
    ("No se pudo comprobar la versión: {}", "Could not check the version: {t}"),
    ("Perfil guardado: EXP ×{} · Gil ×{} · PD ×{}", "Saved profile: EXP ×{} · Gil ×{} · MRP ×{}"),
    ("No se pudieron leer los perfiles: {}", "Could not read profiles: {t}"),
    ("No se pudieron guardar los perfiles: {}", "Could not save profiles: {t}"),
    ("Letras y números requieren Ctrl o Alt: {}", "Letters and digits require Ctrl or Alt: {t}"),
    ("{} — sesión bloqueada hasta reiniciar el juego.", "{t} — session blocked until the game is restarted."),
    ("Armado ×{}", "Armed ×{}"),
    ("En espera ×{}", "Pending ×{}"),
    ("Escrituras verificadas: {}", "Verified writes: {}"),
    ("Hash y firmas verificados · PID {} · Sesión {}", "Hash and signatures verified · PID {} · Session {}"),
    ("Límite PD/MRP: coeficiente máximo 100 (aprox. {}× efectivo).", "MRP limit: maximum coefficient 100 (approx. {}× effective)."),
    ("{}/6 disponibles", "{}/6 available"),
    ("Escrituras de la sesión: {}", "Session writes: {}"),
    ("Enemigos: {}", "Enemies: {}"),
    ("Módulo 0x{}", "Module 0x{}"),
    ("Clase de combate: {} · Relecturas: {}", "Combat class: {t} · Re-reads: {}"),
    ("Verificadas EXP / Gil / PD: {} / {} / {}", "Verified EXP / Gil / MRP: {} / {} / {}"),
    ("Enemigo {} · EXP {} · Gil {}", "Enemy {} · EXP {} · Gil {}"),
    ("Coeficiente MRP original: {}", "Original MRP coefficient: {}"),
    ("Para aplicar: EXP ×{} · Gil ×{} · PD ×{}", "To apply: EXP ×{} · Gil ×{} · MRP ×{}"),
    ("Perfil ×{} seleccionado. Pulsá Aplicar para activarlo.", "Preset ×{} selected. Press Apply to activate it."),
    ("Enviando EXP ×{}, Gil ×{}, PD ×{} (sesión {}).", "Sending EXP ×{}, Gil ×{}, MRP ×{} (session {})."),
    ("No se pudo abrir el registro: {}", "Could not open the log: {t}"),
    ("El registro todavía no existe: {}", "The log does not exist yet: {}"),
    ("{}: {} candidatos válidos; se requiere uno.", "{}: {} valid candidates; exactly one is required."),
    ("No se pudo leer el ejecutable: {}", "Could not read the executable: {t}"),
    ("SHA-256 diferente de la build {}. Bloqueado. Detectado: {}", "SHA-256 differs from build {}. Blocked. Detected: {}"),
    ("Firma de build inválida en RVA 0x{}. Cerrá otros trainers o mods que parcheen código.", "Invalid build signature at RVA 0x{}. Close other trainers or mods that patch code."),
    ("Se agotaron {} intentos para este proceso. Revisá el registro o pulsá Detectar para reintentar.", "{} attempts exhausted for this process. Check the log or press Detect to retry."),
    ("No se pudo enumerar Windows: {}", "Could not enumerate Windows: {t}"),
    ("Enumeración de procesos incompleta: {}", "Incomplete process enumeration: {t}"),
    ("No se pudo enumerar la lista de procesos: {}", "Could not enumerate processes: {t}"),
    ("No se pudo abrir el juego; usá el mismo nivel de permisos que Steam: {}", "Could not open the game; use the same privilege level as Steam: {t}"),
    ("Lectura incompleta en 0x{}: {}", "Incomplete read at 0x{}: {t}"),
    ("No se pudo escribir el valor: {}", "Could not write the value: {t}"),
    ("Patrón inválido: {}", "Invalid pattern: {}"),
    ("No se pudieron leer las preferencias: {}", "Could not read preferences: {t}"),
    ("No se pudieron guardar las preferencias: {}", "Could not save preferences: {t}"),
    ("No se pudo escribir el registro: {}", "Could not write the log: {t}"),
    ("No se pudo iniciar el servicio de atajos: {}", "Could not start the hotkey service: {t}"),
    ("Windows rechazó {}: {}", "Windows rejected {}: {t}"),
    ("Atajos globales configurados; {} no disponibles.", "Global hotkeys configured; {} unavailable."),
    ("Tecla inválida: {}", "Invalid key: {t}"),
    ("{} está repetido en {} y {}.", "{} is assigned to both {t} and {t}."),
    ("Marcar / desmarcar EXP {} (sólo selección; pulsá Aplicar para escribir). {}", "EXP {t} (selection only; press Apply to write). {t}"),
    ("Marcar / desmarcar Gil {} (sólo selección; pulsá Aplicar para escribir). {}", "Gil {t} (selection only; press Apply to write). {t}"),
    ("Marcar / desmarcar PD {} (sólo selección; pulsá Aplicar para escribir). {}", "MRP {t} (selection only; press Apply to write). {t}"),
    ("Marcar / desmarcar EXP {} (sólo selección; pulsá Aplicar para escribir).", "EXP {t} (selection only; press Apply to write)."),
    ("Marcar / desmarcar Gil {} (sólo selección; pulsá Aplicar para escribir).", "Gil {t} (selection only; press Apply to write)."),
    ("Marcar / desmarcar PD {} (sólo selección; pulsá Aplicar para escribir).", "MRP {t} (selection only; press Apply to write)."),
    ("restauración en curso (minimizada={}, visible={}).", "restoring (minimized={}, visible={})."),
    ("Windows no confirmó la minimización (visible={}, minimizada={}).", "Windows did not confirm minimization (visible={}, minimized={})."),
    ("desminimizada según Windows, pero primer plano no confirmado (orden solicitado={}, foco solicitado={}). Pulsá el atajo otra vez para traerla delante.", "Restored according to Windows, but foreground unconfirmed (order requested={}, focus requested={}). Press the shortcut again to bring it forward."),
    ("restauración no confirmada (minimizada={}, visible={}, primer plano={}).", "restoration unconfirmed (minimized={}, visible={}, foreground={})."),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_is_unique_and_templates_keep_every_slot() {
        let mut seen = std::collections::HashSet::new();
        for &(es, en) in TEXTS { assert!(seen.insert(es)); assert!(!en.is_empty()); }
        for &(es, en) in TEMPLATES {
            assert!(seen.insert(es));
            assert_eq!(es.matches("{}").count(), en.matches("{}").count() + en.matches("{t}").count(), "{es}");
        }
    }
    #[test]
    fn switching_language_preserves_numbers_and_original_text() {
        let original = "Hash y firmas verificados · PID 123 · Sesión 7";
        assert_eq!(message(Language::English, original), "Hash and signatures verified · PID 123 · Session 7");
        assert_eq!(message(Language::Spanish, original), original);
        assert_eq!(tr(Language::English, "Aplicar / actualizar"), "Apply / update");
        assert_eq!(message(Language::English, "Clase de combate: resuelta · Relecturas: 3"), "Combat class: resolved · Re-reads: 3");
    }
    #[test]
    fn named_profiles_and_extended_shortcuts_translate() {
        assert_eq!(tr(Language::English, "Perfiles personalizados"), "Custom profiles");
        assert_eq!(message(Language::English, "Perfil guardado: EXP ×5 · Gil ×1 · PD ×2"), "Saved profile: EXP ×5 · Gil ×1 · MRP ×2");
        assert_eq!(message(Language::English, "Ctrl + E: Marcar / desmarcar EXP marcado (sólo selección; pulsá Aplicar para escribir)."), "Ctrl + E: EXP enabled (selection only; press Apply to write).");
        assert_eq!(message(Language::English, "Alt + Shift + 5: Aplicar bloqueado. Detectá el juego y confirmá la copia en esta sesión."), "Alt + Shift + 5: Apply blocked. Detect the game and confirm the backup for this session.");
        assert_eq!(message(Language::English, "Letras y números requieren Ctrl o Alt: Marcar / desmarcar PD"), "Letters and digits require Ctrl or Alt: Toggle MRP selection");
    }
    #[test]
    fn history_transfer_and_update_messages_translate() {
        assert_eq!(message(Language::English, "Sesiones finalizadas: 3"), "Completed sessions: 3");
        assert_eq!(message(Language::English, "Conflict"), "Conflict");
        assert_eq!(message(Language::English, "Conflicto al importar el perfil: Exploración"), "Conflicting profile on import: Exploración");
        assert_eq!(message(Language::English, "No hay una versión estable accesible públicamente (HTTP 404)."), "No publicly accessible stable release (HTTP 404).");
        assert_eq!(message(Language::English, "GitHub no está disponible temporalmente (HTTP 503)."), "GitHub is temporarily unavailable (HTTP 503).");
        assert_eq!(message(Language::English, "Nueva versión disponible: v0.10.0"), "New version available: v0.10.0");
        assert_eq!(message(Language::English, "No hay una versión estable más reciente (publicada: v0.9.0)."), "No newer stable version (published: v0.9.0).");
    }
    #[test]
    fn nested_errors_and_shortcuts() {
        assert_eq!(message(Language::English, "EXP: Campo en conflicto — sesión bloqueada hasta reiniciar el juego."), "EXP: Conflicting field — session blocked until the game is restarted.");
        assert_eq!(message(Language::English, "Ctrl + F6: Marcar / desmarcar EXP marcado (sólo selección; pulsá Aplicar para escribir)."), "Ctrl + F6: EXP enabled (selection only; press Apply to write).");
        assert_eq!(message(Language::English, "F6 está repetido en Marcar / desmarcar EXP y Marcar / desmarcar Gil."), "F6 is assigned to both Toggle EXP selection and Toggle Gil selection.");
        assert_eq!(message(Language::English, "No se pudo leer el ejecutable: os error 5"), "Could not read the executable: os error 5");
        assert_eq!(message(Language::English, "No se pudo escribir el valor: os error 5 — sesión bloqueada hasta reiniciar el juego."), "Could not write the value: os error 5 — session blocked until the game is restarted.");
        assert_eq!(message(Language::English, "F7: Marcar / desmarcar Gil desmarcado (sólo selección; pulsá Aplicar para escribir). No se pudieron guardar las preferencias: os error 5"), "F7: Gil disabled (selection only; press Apply to write). Could not save preferences: os error 5");
        assert_eq!(message(Language::English, "unknown OS error 5"), "unknown OS error 5");
    }
}
