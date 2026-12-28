## Resonance Trainer v1.0.0

### English

First stable release of the standalone Rust trainer for FINAL FANTASY RESONANCE, consolidating the features introduced during the 0.x development cycle.

- Independent EXP, Gil and mastery point multipliers with quick and named profiles.
- Spanish/English interface, compact mode, always-on-top option and configurable global hotkeys (F6–F11 by default).
- Build verification, explicit session consent and reconnect without automatically rearming multipliers.
- Local session history, import/export of profiles, copyable diagnostics and manual release checks.
- Single-instance protection for the same app data directory; queued Apply requests revalidated at consumption; explicit unavailable worker status.
- Bounded preference reads and protected saves; idle interface refresh reduced without changing battle polling.
- Stronger distribution validation, regression tests and security documentation.

**Compatibility:** Windows x64, Steam build 27109489 only. Backup your save and use only in your own local game. No in-game executable or save file is edited on disk. Reconnection and restoration remain subject to the limitations documented in README and SECURITY.md.

**Downloads:** Windows ZIP, corresponding-source ZIP (including Cargo.lock and vendored dependencies), SHA256SUMS.txt. The executable is unsigned; verify provenance and keep Windows protections enabled. The update checker does not install anything and only compares publicly accessible stable releases.

### Español

Primera versión estable del trainer independiente en Rust para FINAL FANTASY RESONANCE, que consolida las funciones desarrolladas durante el ciclo 0.x.

- Multiplicadores independientes de EXP, Gil y PD, perfiles rápidos y personalizados.
- Interfaz español/inglés, modo compacto, siempre visible y atajos configurables (F6–F11 por defecto).
- Verificación de build, consentimiento explícito por sesión y reconexión sin reactivar multiplicadores.
- Historial local de sesiones, importación/exportación de perfiles, resumen de diagnóstico copiable y búsqueda manual de versiones.
- Protección de instancia para el mismo directorio de datos; revalidación de Aplicar al consumir el comando; aviso de motor no disponible.
- Lectura de preferencias acotada, guardado protegido y menor frecuencia de refresco inactivo sin cambiar el sondeo del combate.
- Validación de distribución, pruebas de regresión y documentación de seguridad.

**Compatibilidad:** Windows x64, sólo Steam build 27109489. Hacé una copia del guardado y usá únicamente en tu partida local. No se edita el ejecutable del juego ni los guardados en disco. La reconexión y la restauración siguen sujetas a las limitaciones documentadas.

**Descargas:** ZIP de Windows, ZIP de fuentes correspondientes (Cargo.lock y dependencias vendorizadas), SHA256SUMS.txt. El ejecutable no tiene firma Authenticode; verificá su origen y mantené las protecciones de Windows habilitadas. La búsqueda de actualizaciones no instala nada y sólo compara releases estables accesibles públicamente.

- [Source / Código fuente](https://github.com/valtanders/ResonanceTrainer/tree/v1.0.0)
- [GPL v3 license / Licencia GPL v3](https://github.com/valtanders/ResonanceTrainer/blob/v1.0.0/LICENSE)

**Full Changelog / Historial completo:** https://github.com/valtanders/ResonanceTrainer/compare/v0.9.2...v1.0.0
