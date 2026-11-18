# M4 · Entrega idempotente de pendientes a la cola

Comprobado el 2026-11-18, 12:46 Bogotá. Continúa M4-ALMACEN-SEGUIDOS, sin abrir otra fase ni añadir UI.

## Contrato y cambio

FollowStore.deliver_pending captura la página y sus pendientes, prepara las opciones actuales mediante Settings.processing_for_link y pide admisión durable a Queue.enqueue_follow_group. Solo después confirma los enlaces en el almacén de seguimiento. Si falla el primer guardado, ningún enlace pasa a visto ni aparece en la cola. Si la cola se guarda pero falla el seguimiento, la respuesta conserva los IDs admitidos y marca acknowledgment_pending, con recuento de pendientes/overflow. El siguiente intento vuelve a confirmar esos mismos trabajos.

Cada Download lleva follow_id opcional, con default None para las filas antiguas, manuales y conversiones. La pareja de id de página y URL canónica en la cola es el recibo durable. El grupo usa follow-<id> y sus índices no se repiten entre tandas de esa página. Un recibo no se deduce de que otra descarga manual tenga el mismo enlace, ni de que un grupo tenga parecido el título.

La búsqueda de recibos y el commit de trabajos nuevos se serializan con el lock existente de la cola; ocho llamadas concurrentes obtienen los mismos IDs y solo crean una tanda. El camino compartido conserva validación de calidad, opciones, enlaces, tamaño/grupo, espacio y motor antes de admitir nuevos trabajos. Una repetición sin trabajos nuevos no guarda, no emite cambios y no llama a start: no reanuda pausados/cancelados ni restaura historial oculto. Conserva la captura original de opciones aunque las preferencias actuales cambien.

La confirmación incrementa counter solo por pendientes que pasan a vistos en ese commit. Repetirla no suma ni escribe. Aún no se implementa el indicador Nuevo de la interfaz. Al abrir la cola, follow_id debe ser seguro y tener grupo/origen coherentes, Job::Download y recibo único. Datos ambiguos/dañados se rechazan sin adoptarlos ni reemplazar el archivo. Es validación de dominio de Queue::open; no se presenta como recuperación tipada de todos los fallos.

## Pruebas ejecutadas de la ficha

Las APIs faltantes dieron la primera prueba roja. Siete casos de integración ejercitan el servicio y la cola real con motor falso y red Offline explícita, dentro de carpetas generadas:

1. La cola guarda, el backup de seguimiento no puede reemplazarse, se devuelven dos IDs con confirmación pendiente; tras cerrar/reabrir se confirman los mismos dos sin nuevas filas, eventos ni arranque de los pausados. Counter/seen pasan a dos y persisten.
2. Fallo real del commit de cola: sigue vacía, secuencia cero y bytes/memoria de seguimiento intactos.
3. Ámbito por suscripción: no adopta descarga manual ni de otra página; lote parcialmente repetido reutiliza los recibos conocidos y añade solo los nuevos con índices distintos; id malicioso no elige ruta.
4. Ocho hilos reintentan la misma tanda: dos trabajos totales, mismos IDs para todos.
5. Motor Gallery todavía no integrado: error follow_photo_engine_required y ningún pendiente marcado como visto ni trabajo creado.
6. Preferencias globales de nombre/velocidad capturadas; una repetición posterior conserva opciones, estado cancelado y ocultación sin escribir la cola.
7. Recibos duplicados, sin grupo o con id de página inseguro se rechazan al reabrir, conservando los bytes del archivo dañado.

Pasaron también las nueve pruebas de FollowStore, las seis de orden de grupos y las dos ordinarias de grupos. La prueba explícita de rendimiento de 5000 filas sigue ignorada en la suite ordinaria como antes; no se afirma que se haya repetido en esta ficha. Se corrigieron errores del fixture al usar la API privada de ajustes y el nombre equivocado de win_speed_kib, sin atribuirlos al producto.

tools/check.ps1 -Shell completo correcto: 273 Rust ordinarias de núcleo/motor, 20 nativas, 78 UI y 16 herramientas; formato/Clippy/sintaxis, release x64/manifiesto/PE timestamp cero. Logs ignorados: m4-follow-delivery-red.log, m4-follow-delivery-green.log, m4-follow-delivery-extended.log y m4-follow-delivery-check.log.

## Límites e integración pendiente

La cola acepta hasta 1000 entradas por tanda. deliver_pending selecciona hasta ese límite y devuelve pending_remaining y overflow; no descarta el resto. Los ensayos nuevos usan tandas pequeñas y 501/560 se probaron en el almacén anterior: no se presenta una entrega real de 1001 trabajos como ejecutada. El futuro controlador deberá continuar tandas y mostrar los contadores/avisos, con una prueba del límite antes de cerrar M4.

El título completo se conserva en la página; el título de presentación del grupo se limita a sus 200 caracteres existentes. Las entradas conservan sus metadatos en el seguimiento; la cola valida sus propios límites antes de aceptar. La entrega Gallery queda aplazada hasta su ejecutor de fotos y publicación múltiple. No hay sondeo de sitios, scheduler, Services/IPC/UI ni seguimiento automático disponible todavía.

Los recibos residen en las filas persistentes de la cola: la ocultación conserva esas filas y fue probada. Una futura eliminación destructiva del historial debe conservar o reconciliar los recibos antes de activarse; no se ha añadido esa eliminación. La carpeta work/layout sigue sin migrar ni limpiar por este cambio.

M3 sigue cerrado (1 de 9); M4 continúa abierto. Sin dependencia, ventana, instalación, datos privados, dispositivos, claves reales, push ni publicación. Siguiente ficha del mismo hito: sondeo acotado/cancelable y planificador de páginas, antes de conectar controles.
