# Revisión técnica / Technical review — v1.0.0

Alcance: revisión estática del código disponible de v0.9.2, sin ejecutar el juego ni inspeccionar nuevas builds. Cambios deliberadamente acotados para preservar las pruebas del usuario.

| Área | Hallazgo / decisión | Verificación |
|---|---|---|
| Instancias | Dos procesos podían apuntar al mismo juego y escribir archivos locales. Guard exclusivo por APPDATA, con cierre por el SO. | Test de contención y reapertura; prueba manual entre procesos. |
| Autorización | El botón no repetía la comprobación de consentimiento al consumir el comando. Unificada con F9; caducidad 2 s. | Tests de sesión, consentimiento, busy y expiración. |
| Estado de sesión | Un reporte posterior a una pausa podía conservar consentimiento antiguo. Se invalida tras reporte vencido. Canal del worker cerrado se informa como no disponible. | Tests de reporte obsoleto y regresión. |
| Preferencias | Lectura sin límite y posible sobrescritura tras un error de lectura. Se acota a 64 KiB, se preserva el archivo ilegible al guardar y se evitan escrituras iguales. | Tests de datos inválidos y guardado; formatos de texto anteriores conservados. |
| Interfaz | Refresco de 150 ms aun inactiva. 500 ms desconectada sin actividad, 150 ms en trabajo. | Regresión de UX; no se afirma un ahorro de CPU medido. |
| Motor/Windows | Se revisaron la identificación de build, manejo de punteros, límites, validación de escrituras y restauración. Sin cambios de firmas, offsets, polling ni algoritmos para esta versión. | Regresión en build conocida; no se certifica atomicidad ni ausencia de fallos. |
| Distribución | El empaquetador no comprobaba por sí mismo el título de notas ni cada checksum vendorizado. Se añaden comprobaciones antes de generar ZIP. | Pruebas Python del empaquetador. |

## Riesgos y límites pendientes

- La interacción con memoria de otro proceso no es transaccional. Identidades y valores pueden cambiar mientras el juego se ejecuta; sólo se intenta restaurar valores cuya identidad sigue siendo válida. Una interrupción abrupta puede impedir la restauración.
- No se ha realizado una auditoría independiente de seguridad, fuzzing completo, medición de rendimiento en Windows ni pruebas contra otras builds.
- La protección de instancia no coordina versiones anteriores, herramientas externas o directorios APPDATA distintos.
- La comprobación real de releases requiere una release estable pública. Con repositorio privado se espera HTTP 404.
- Cargo.lock debe actualizarse en la compilación local y revisarse antes de CI. No se cambiaron dependencias; la API de locking requiere Rust 1.89+.
- Publicar sólo después de completar la regresión local y CI. Ver PRUEBAS.md, SECURITY.md y RELEASE_NOTES.md.

## English summary

Static review of the v0.9.2 code led to targeted changes in single-instance protection, queued-request authorization, stale worker/report handling, bounded settings I/O, idle UI refresh and packaging checks. The game-memory engine, build signatures, polling and reward calculations were intentionally left unchanged. This review is not an independent security certification, does not include Windows performance benchmarks or tests of future game builds, and does not guarantee restoration after abnormal termination. Windows regression testing and CI are required before publishing v1.0.0.
