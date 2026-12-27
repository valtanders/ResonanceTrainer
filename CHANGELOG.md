# Historial de versiones

## 0.4.0 — estabilidad y usabilidad

- Perfiles preconfigurados ×2, ×5, ×10, ×25, ×50, ×100 y ×1.
- Configuración automática con formato compatible con la versión anterior.
- Reconexión opcional, limitada por PID y siempre sin escrituras activas.
- Requiere nueva confirmación de sesión tras reconectar.
- Cuarentena de un PID vivo si hay un error del motor o restauración no confirmada.
- Registro local rotativo, errores visibles y pruebas unitarias nuevas.
- Advertencia del límite del coeficiente MRP.

**Sin cambios en engine.rs, profile.rs ni pattern.rs.** Verificación de las recompensas ×2 realizada en v0.3.1. v0.4.0 pendiente de compilar/probar en Windows.

## 0.3.1 — activación independiente

- Solicitudes por canal con espera hasta validar su fuente.
- Prueba en la build 27109489: EXP y Gil ×2; PD ×2 compatible con redondeo.
- Desactivación y repetición de resultados confirmadas en la prueba indicada.

## 0.3.0 — primera integración experimental

- Detección del proceso, validación de la build y fuentes de recompensas.
- Interfaz de tres multiplicadores independientes.
