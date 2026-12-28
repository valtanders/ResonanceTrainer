## Resonance Trainer v0.9.2

### English

Patch release fixing the manual update checker in About.

- HTTP 404 is now reported as no publicly accessible stable release, rather than a connection failure. Private repositories and repositories with only pre-releases may return this status.
- A Releases link opens the page in the browser, where authorized users can sign in.
- Separate localized messages for authentication/access errors, API limits, server failures and unexpected HTTP responses.
- Offline unit tests for HTTP status classification and stable version comparison.
- Existing reward engine, preferences, history, profiles, hotkeys and reconnect behavior are unchanged.

The checker remains manual and read-only. No tokens, automatic downloads or installations. Live comparison requires a publicly accessible stable release.

**Compatibility:** Windows x64, Steam build 27109489. Back up your save and use only in your own local game.

**Downloads:** Windows ZIP, corresponding-source ZIP including Cargo.lock and vendored dependencies, and SHA256SUMS.txt. The executable is not Authenticode-signed; SmartScreen may display a warning. Verify provenance and keep Windows protections enabled.

- [Source at tag v0.9.2](https://github.com/valtanders/ResonanceTrainer/tree/v0.9.2)
- [GPL v3 license](https://github.com/valtanders/ResonanceTrainer/blob/v0.9.2/LICENSE)

### Español

Versión correctiva del comprobador manual de actualizaciones en Acerca de.

- HTTP 404 se informa como ausencia de una Release estable accesible públicamente, no como una falla de conexión. Los repositorios privados y aquellos con sólo pre-releases pueden devolver este estado.
- Enlace directo a Releases en el navegador, donde los usuarios autorizados pueden iniciar sesión.
- Mensajes localizados y diferenciados para errores de autorización, acceso, límites de la API, fallas del servidor y respuestas HTTP inesperadas.
- Pruebas unitarias sin conexión para clasificación HTTP y comparación de versiones estables.
- Sin cambios en el motor de recompensas, preferencias, historial, perfiles, atajos ni reconexión.

La consulta sigue siendo manual y de sólo lectura. No solicita tokens, descarga ni instala actualizaciones. La comparación real requiere una Release estable accesible públicamente.

**Compatibilidad:** Windows x64, Steam build 27109489. Hacé una copia del guardado y usá el trainer únicamente en tu propia partida local.

**Descargas:** ZIP para Windows, ZIP de las fuentes correspondientes con Cargo.lock y dependencias vendorizadas, y SHA256SUMS.txt. El ejecutable no tiene firma Authenticode; SmartScreen puede mostrar una advertencia. Verificá su origen y mantené las protecciones de Windows habilitadas.

- [Código fuente del tag v0.9.2](https://github.com/valtanders/ResonanceTrainer/tree/v0.9.2)
- [Licencia GPL v3](https://github.com/valtanders/ResonanceTrainer/blob/v0.9.2/LICENSE)

**Full Changelog / Historial completo:** https://github.com/valtanders/ResonanceTrainer/compare/v0.9.0...v0.9.2

**Also included from v0.9.1:** local session history and statistics, profile import/export without overwriting, and a copyable diagnostic summary. History counts completed sessions and writes, not battles or earned rewards.

**También incluido desde v0.9.1:** historial local de sesiones y estadísticas, importación/exportación de perfiles sin sobrescritura y resumen de diagnóstico copiable. El historial cuenta sesiones finalizadas y escrituras, no batallas ni recompensas.
