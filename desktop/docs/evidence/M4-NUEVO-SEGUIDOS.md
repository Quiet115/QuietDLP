# M4 · Novedades de páginas seguidas

Ficha del 2026-11-18, 21:05 Bogotá. M4 sigue abierto; M3 continúa como único hito cerrado.

Las admisiones nuevas de seguimiento conservan una marca `fresh` en la cola hasta una acción explícita. Descargas manuales, conversiones y registros anteriores sin ese campo empiezan sin marca. Reconciliar un recibo ya existente no vuelve a marcarlo como nuevo. Abrir la pantalla no marca nada como visto.

Siguiendo muestra el total Nuevo, los pendientes, las entradas aceptadas todavía sin marcar y el contador acumulado. El total une URLs pendientes y aceptadas para no contar dos veces una entrega cuya confirmación esté pendiente. «Marcar descargas seguidas como vistas» modifica exclusivamente las marcas de esa página en un único guardado atómico. Un fallo conserva memoria, disco y secuencia de eventos; el reintento sigue disponible. No cambia archivos, pendientes, contador ni otras páginas. El comando exige ventana principal, página existente y servicio abierto.

La prueba real encontró que un aviso situado al principio de la vista podía quedar fuera de pantalla. Las operaciones de seguimiento anuncian ahora también el resultado en el área de estado visible. La regresión de ese anuncio fue roja antes de corregirlo. Textos y Funciones actualizados en EN/ES, sin dependencias nuevas.

Ejecutado:

- Dos pruebas nuevas del motor: separación entre páginas/manuales, recibos repetidos, compatibilidad anterior, reapertura y archivo sintético conservado; fallo real de backup sin eventos/cambios, reintento agrupado, no-op y rechazo de ID inseguro. API ausente primero roja.
- Prueba nativa de DTO ampliada: 501 pendientes y dos URLs aceptadas, una coincidente, suman 502; no se exponen enlaces privados de pendientes. Primero roja por API ausente.
- UI comprueba recuentos, comando explícito, fallo sin retirar marcas, anuncio visible y reintento con botón desactivado después del éxito.
- `tools/check.ps1 -Shell`: 318 Rust ordinarias, 33 nativas, 100 UI y 16 herramientas correctas; formato, Clippy, sintaxis, release y PE timestamp cero. Tras corregir solo el anuncio de interfaz se repitieron las 100 UI, toda la sintaxis, release y PE. Logs ignorados `m4-follow-new-check.log`, `m4-follow-new-ui-final.log` y `m4-follow-new-ui-release/pe.log`, además de los rojos/verdes dirigidos.
- GUI ES aislada: una selección local adicional termina Done a 1080p y queda marcada; colección con 499 pendientes, una aceptada nueva y contador cuatro muestra Nuevo 500. Registros anteriores siguen sin marca. Con el backup de cola bloqueado mediante un directorio vacío propio, pulsar marcar muestra el error de guardado en el pie de ventana y conserva exactamente bytes y marca.
- Restaurado el backup original, repetir la acción deja Nuevo 499, 499 pendientes, cero aceptadas sin marcar y contador cuatro; botón desactivado. Cerrar/reabrir muestra esos mismos valores. Siete filas de cola conservadas. Seguimiento y sesiones mantienen sus SHA originales. Los cinco vídeos de prueba conservan tamaño 2.561.895 bytes y SHA `299b61f0448f467a286341412c8aac9ed31ae0101b15b7fa05892b1fcacb43b2`.
- Release GUI final SHA `f1537d5d90e6bbf2e996be2c3295a29063d7f9ddf3d733e34ba616f2940739ba`; detalle ignorado `m4-follow-new-gui-proof.json`. Obstáculo retirado y backup restaurado antes de salir; ventana cerrada y servidor local ya detenido.

No comprobado aquí: lectores de pantalla, zoom 200 %, sitios remotos ni credenciales reales. La marca todavía no se presenta en cada fila del historial ni como contador de navegación; esta ficha no declara toda la paridad visual de Nuevo. Retirada segura de páginas, Gallery, entrega de sesiones al motor y otras fichas de M4 siguen pendientes. Instalador anterior, sin instalación ni publicación.
