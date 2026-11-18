# M4 · Separación de datos y temporales pendiente

Revisión de código el 2026-11-18. No es observación de carpetas reales del usuario: no se han abierto ni movido sus datos.

DESIGN §7 dispone ajustes/historial/seguidos en `%APPDATA%/QuietDLP` y motores/caché/registros/temporales en `%LOCALAPPDATA%/QuietDLP`. El código actual de producción usa `app.path().app_data_dir()`, que Tauri 2.12.5 resuelve con el identificador `app.quietdlp.desktop`. `open_services` deriva de esa misma raíz ajustes, probe-work y data/work de la cola. Por tanto, los temporales aún comparten la raíz de datos en vez de seguir la separación de diseño. La ruta de datos no usa todavía el nombre QuietDLP definido en el documento.

Los fixtures aislados usan sus carpetas explícitas dentro del proyecto y no ejercitan esa resolución de producción. Las descargas finales se configuran con `video_dir()/QuietDLP`; eso sí coincide con la intención de usar la carpeta conocida de Vídeos. Los motores actuales están en los recursos instalados; su gestor de versiones preparado aún no está conectado.

No se cambia el directorio en silencio ni se migra basándose en que no haya habido una ventana autorizada en esta sesión. Podrían existir datos de otra ejecución; no se han inspeccionado. La limpieza duradera pendiente tampoco se resuelve borrando el árbol anterior.

Propuesta para Claude: confirmar un layout final único, separar la raíz de estado y la raíz de trabajo como parámetros del servicio y definir una migración recuperable de la ubicación anterior. Debe conservar ajustes, historial, diarios de publicación, grupos y parciales; rechazar versión futura/datos dañados/enlaces de sistema de archivos; detectar colisiones; guardar antes de cambiar la referencia y no atribuirse archivos desconocidos. La prueba se hará con stores generados y fallos de escritura/interrupción antes de considerar una migración real.

Esto es un incumplimiento de adaptación de rutas, no una vulnerabilidad explotable demostrada ni un permiso para leer/mover datos reales. Queda abierto en M4/M8. Se continúa con tareas independientes.
