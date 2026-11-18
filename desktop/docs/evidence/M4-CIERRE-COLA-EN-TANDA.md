# M4 · Pausa conjunta y vaciado comprobable al cerrar

Ficha del 2026-11-18. Continúa el hallazgo de las 1.001 tareas y la corrección de avisos de red. No cambia propiedad de archivos, publicaciones ni rutas.

Queue.shutdown_checked serializa solicitudes de parada, bloquea el arranque de nuevos trabajadores durante ese intervalo y envía Pause a los registrados. Cada trabajador detiene su proceso y actualiza su fila; únicamente los guardados de Pause se agrupan. Una vez que no quedan trabajadores registrados se guarda una sola imagen completa de la cola. Cancelaciones, admisiones, transiciones de ejecución y diarios de publicación conservan sus guardados inmediatos. Los eventos siguen informando cada fila. Cola vacía y segunda parada sin cambios no crean ni reescriben archivos.

El error de vaciado final se devuelve como history_save_failed y deja pendiente el commit para reintentar; conserva el principal anterior. Si se interrumpe la app antes de poder guardarlo, la admisión y los diarios anteriores siguen siendo la fuente de recuperación y los trabajos interrumpidos se abren pausados. El guardado tipado con backup no cambia. La exclusión y el indicador de parada se liberan incluso al cancelar la futura operación; la marca de pausas pendientes de confirmar permanece hasta un guardado correcto. Una parada que excede la espera existente devuelve queue_shutdown_busy; un fallo de bloqueo tampoco se interpreta como ausencia de trabajadores.

El método shutdown anterior permanece como compatibilidad. El Worker nativo usa la variante comprobada: retorna un fallo de vaciado y lo expone en snapshot.following.error. Todavía falta presentar ese error y ofrecer reintento antes de terminar desde la interfaz: el manejador de salida actual sigue solicitando salir después de esperar la parada. No se declara cumplido el aviso al usuario al cerrar ni el hito completo por esta ficha.

Pruebas ejecutadas:

- API comprobada ausente primero roja; fallo real de backup conserva bytes y todos los trabajos pausados en memoria; retirar obstáculo y reintentar confirma los mismos IDs. Repetir sin cambios no escribe.
- Reinicio después del commit fallido, sin reintento previo: las admisiones originales se recuperan como cuatro pausadas, sin archivos finales ni permisos ocupados.
- Dos paradas simultáneas conservan Cancel frente a Pause; reanudación manual posterior permitida y cancelación persistida.
- Cola vacía: sin archivos de estado/backup nuevos.
- Trabajo completado con ejecutable falso seguido de tres pendientes: cierre/reapertura conservan archivo, SHA completo, identidad, bytes y created_by_app, y las otras tres filas pausadas. Reabrir no modifica bytes, porque ya estaban confirmadas.
- Adaptador nativo primero rojo por devolver Ok y ocultar el fallo; después retorna history_save_failed y lo expone en estado, con motor sin ejecutar y datos previos intactos.
- Caso existente de 1.001 pendientes reforzado: shutdown_checked debe terminar correctamente y la reapertura conserva las 1.001 filas Paused/follow_id, sin reescribir el archivo.

Nueve pruebas de seguimiento dirigidas en 1,05 s y 1,16 s; en la suite completa, 1,21 s. Las mismas pruebas antes de agrupar Pause tardaron entre 106,77 y 164,94 s. Son observaciones de este equipo en debug y no un presupuesto prometido ni una medida de cierre de la GUI; la reducción elimina la escritura por fila de la ruta investigada. Cinco nuevas pruebas de shutdown, seis de red y regresiones existentes de cancelación/diarios/archivos correctas.

tools/check.ps1 -Shell correcto: 296 Rust ordinarias, 25 nativas, 78 UI y 16 herramientas; formato/Clippy/sintaxis/release/manifiesto/PE timestamp cero. Logs ignorados m4-shutdown-flush-red/green.log, m4-shutdown-native-flush-red/green.log, m4-shutdown-batch-targeted.log, m4-shutdown-batch-final-targeted.log y m4-shutdown-batch-full.log. No nueva apertura/instalación, dependencia, datos reales, dispositivos, firma real, push ni publicación. M3 único cerrado; M4 abierto.
