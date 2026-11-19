# M4 · Retirada segura de páginas seguidas

Ficha del 2026-11-18, 21:16 Bogotá. No cierra M4.

Dejar de seguir requiere una revisión con el número actual de pendientes y confirmación explícita. Explica que se descartan esos pendientes y se detienen las revisiones/admisiones futuras; trabajos ya aceptados y archivos continúan intactos. Cancelar recibe el foco inicial, Enter cancela y devuelve el foco al botón de origen. Fallo de guardado conserva la página y la revisión para reintentar. Controles antiguos y doble envío no ejecutan otra retirada. EN/ES y Funciones actualizados.

El motor guarda retirada e identidad reservada en el mismo commit atómico. Un ID retirado no puede reutilizarse, tampoco después de reiniciar o mediante el alta sondeada: evita que recibos de cola anteriores se asignen a otra suscripción. Se conserva exclusivamente el ID reservado, sin duplicar la página ni sus enlaces pendientes. Una nueva alta de la misma URL usa otro ID y establece su propia referencia inicial. Libros anteriores sin el campo de IDs retirados siguen legibles; un ID simultáneamente activo y retirado se rechaza conservando bytes.

Retirada y entrega a cola comparten exclusión: al devolver éxito la retirada, una entrega concurrente ya terminó o queda rechazada. No hay admisiones posteriores bajo el ID retirado. Una revisión activa observa el commit, cancela el sondeo y no puede reintroducir la página con su respuesta tardía. El planificador omite solamente la ausencia de página y continúa con las demás; no oculta errores de disco que también tengan tipo NotFound. El comando nativo exige main/origen local y servicio abierto.

Ejecutado:

- API de retirada ausente primero roja; cinco pruebas nuevas verdes: compatibilidad/invariante, retirada/reapertura/recibos separados/archivo intacto, fallo real de backup sin cambios ni notificaciones y reintento, cancelación de sondeo activo y continuación de otra página, y 24 carreras entrega-retirada sin nuevas filas después de devolver la retirada.
- 49 pruebas dirigidas de seguimiento correctas: almacén, entrega, revisión, planificador y retirada.
- UI primero roja por acción ausente, después ocho pruebas de seguimiento correctas. Nueva prueba recorre ambos idiomas, abrir/cancelar sin comando, foco en Cancelar, fallo/revisión/reintento, desaparición solo tras éxito, foco en Actualizar y controles antiguos revocados.
- `tools/check.ps1 -Shell`: 323 Rust ordinarias, 33 nativas, 101 UI y 16 herramientas correctas, formato/Clippy/sintaxis/release/manifiesto/PE timestamp cero. Logs ignorados `m4-follow-remove-red/green/targeted.log`, `m4-follow-remove-ui-red/green.log` y `m4-follow-remove-check.log`.
- Ventana real ES, release SHA `a7a266df0b0413733c1e849129c7959883aef43c169d38ade3093b309d5a56d3`: abrir revisión muestra 499 pendientes y texto completo dentro de la ventana, Cancelar con foco visible; Enter cancela y devuelve el foco a Dejar de seguir. Cola, seguimiento y sesiones conservan exactamente sus bytes. Ventana cerrada al terminar; no se ejecutó la confirmación destructiva desde la GUI.

Decisión: retirar no cambia las marcas Nuevo de trabajos ya aceptados. Android hace una segunda escritura para limpiarlas; aquí se preservan hasta una acción explícita para no ocultar un cambio parcial si falla uno de los dos almacenes. La acción global de marcas y su presentación en historial siguen como siguiente ficha. No hay transacción nueva entre almacenes.

Sin comprobar: confirmación efectiva/fallo/reinicio desde ventana real (sí por interfaces públicas del motor y controlador), Narrator, zoom 200 %, sitios remotos. La confirmación de descarte mediante control de Windows queda para una sesión con confirmación de Sebas en ese momento; esto no bloquea otras fichas. No se instalaron paquetes, no hubo cuentas, dispositivos, instalador nuevo ni publicación. M3 continúa como único hito cerrado.
