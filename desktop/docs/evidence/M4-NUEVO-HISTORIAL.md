# M4 · Nuevo en historial y marcado global

Ficha del 2026-11-18, 21:35 Bogotá. M4 sigue abierto; M3 es el único hito cerrado.

Las filas de cola/historial y Detalles muestran Nuevo solo en trabajos seguidos que conservan esa marca persistida. Abrirlos no los marca como vistos. La navegación cuenta páginas activas con novedades, incluyendo pendientes y descargas aceptadas sin duplicar URLs. Se actualiza por eventos de almacén/cola, sin sondeo en reposo ni una consulta por avance de progreso; las invalidaciones concurrentes se agrupan. Si falla la lectura muestra «?» con explicación accesible en lugar de simular cero.

Siguiendo permite marcar todas las descargas seguidas como vistas, incluidas las de páginas retiradas. Es una sola escritura atómica de cola antes de memoria/eventos; conserva trabajos manuales, pendientes, contadores y archivos. La acción por página mantiene su alcance anterior. El botón global se desactiva cuando no quedan entradas aceptadas nuevas y devuelve el foco a Actualizar tras éxito. EN/ES desde el inicio.

Ejecutado:

- Regresiones primero rojas por API/exportaciones ausentes. Prueba pública del motor: tres entradas seguidas de dos ámbitos, incluido uno retirado, fallo real de backup sin cambios de bytes/secuencia/marcas, reintento, trabajo manual intacto, no-op y reapertura. DTO nativo comprueba unión sin duplicados y contador global aun sin páginas activas. UI comprueba fila/Detalles, ambos idiomas, consulta agrupada/fallo y acción global sin páginas activas.
- `tools/check.ps1 -Shell`: 324 Rust ordinarias, 33 nativas, 105 UI y 16 herramientas correctas; formato, Clippy, sintaxis, release y PE timestamp cero. Log ignorado `spikes/evidence/m4-follow-new-history-check-final.log`.
- La primera ejecución completa detectó un defecto del arnés de la prueba concurrente de retirada: el hilo estándar no entraba en el contexto Tokio cuando ganaba la admisión. Se corrigió el arnés, sin cambiar producto: una admisión ganadora forzada y 23 carreras, comprobando también el error esperado si gana la retirada. Cinco pruebas dirigidas y la suite completa posteriores correctas. Se conserva el log fallido `m4-follow-new-history-check.log`; la evidencia anterior de 24 carreras debe leerse con esta corrección.
- Ventana real ES, release SHA `9bda608ae4f65615393afa66476180a65c9181dc1084071bd2c781161f97cb0e`: seleccionar solo la entrada sintética 7 entre 499 pendientes crea un Done a 1080p; historial y Detalles muestran Nuevo. Marcar todas da confirmación visible, desactiva el botón y elimina la marca de fila y Detalles. Quedan 498 pendientes, contador cinco, ocho trabajos y seis vídeos de 2.561.895 bytes con SHA idéntico al original. Navegación sigue en una página con novedades por sus pendientes. Sesiones sintéticas cifradas intactas. Prueba ignorada `m4-follow-new-history-gui-proof.json`.
- Ventana cerrada y servidor de seguimiento detenido al terminar.

Sin comprobar: GUI con página retirada, Narrator, zoom 200 %, fuentes remotas y resto de M4. El recorte vertical del estado en filas sigue pendiente de M5; Detalles presenta el texto completo. Sin dependencias nuevas, instalación, firma real ni publicación.

Orden acordado con Sebas: tras guardar esta ficha, priorizar M2, empezando por E1 de cierre forzado/reapertura/reanudación sobre la app real. Reutilizar evidencias entre M1/M2/M4/M7 solo por criterio probado y versión; instalar/desinstalar sigue pendiente. No comenzar otra función M4 antes de ese recorrido.
