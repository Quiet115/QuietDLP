# M4 · Revisión acotada y cancelable de páginas seguidas

Comprobado el 2026-11-18, 15:03 Bogotá. Núcleo de la revisión implementado en FollowStore.check_with_probe; no es todavía el planificador ni una función conectada a Services/IPC/UI.

ProbeMode::Follow usa el parser de lista sin el filtro de selección de varias descargas: admite una sola entrada y una lista vacía, mientras ProbeMode::Playlist mantiene el rechazo de entradas únicas/carruseles. Reutiliza la captura separada de metadatos y diagnósticos, el límite de tamaño/UTF-8/60 s, un único permiso de sondeo y los temporales registrados. Flags fijos flat-playlist/skip-download, motor y work elegidos por el servicio, proxy literal validado; no se añaden opciones arbitrarias.

La revisión solo descubre pendientes; nunca equivale a marcar visto ni a descargar. Los fallos conocidos guardan una clave estable y last_check sin modificar vistos, pendientes, contador ni metadatos de trabajos. Los errores desconocidos se reducen a follow_check_failed antes de persistir: no se guarda una ruta o diagnóstico bruto. Una revisión que encuentra el sondeador ocupado devuelve probe_busy sin avanzar last_check ni guardar un error de página. Cancelar la futura revisión tampoco avanza la fecha ni marca datos.

La fuente de lista mantiene su máximo 1000 con indicador de desbordamiento. Si el resultado es incompleto, la revisión guarda follow_source_limit y conserva íntegros los pendientes previos; no toma la parte recibida como una lista completa ni marca URLs como vistas. Hace falta paginación/alcance del extractor para fuentes mayores antes de cerrar seguimiento completo. Esto no sustituye la prueba de entrega a cola >500 ni el aviso visual.

Se corrige el orden de presentación del adaptador: nuevas entradas antes de los pendientes antiguos, preservando orden de fuente y metadatos de los antiguos, como FollowChecker de Android. No se conserva el take(500) de Android: se mantienen todas las novedades, con overflow explícito. El codec puro anterior no cambia ni se modifica Android.

Pruebas ejecutadas de la ficha:

- API de FollowMode ausente primero roja; una entrada es válida para seguimiento y sigue inválida para selección de lista. Prueba pública de ProbeService.
- check_with_probe ausente primero rojo; éxito persiste una novedad/fecha, cero vistos/contador y repetición sin duplicado. Archivo reabierto igual.
- Fallo de red: primero rojo porque last_check permanecía en 1000 en vez de 2000; corrección registra fecha/errNetwork manteniendo todo lo demás.
- Orden: primero rojo por dejar la novedad detrás del pendiente; corrección conserva ambos y sus metadatos en orden nuevo→antiguo.
- Fuente de 1001 entradas: error explícito, pendiente antiguo/seen intactos y estado de revisión persistido.
- Contención y cancelación durante motor en espera: probe_busy y aborto no escriben nada ni adelantan fecha; el permiso se libera y el sondeador reabierto puede volver a trabajar.
- Fallo real de escritura del registro de error: bytes y memoria no avanzan; al retirar el obstáculo, el reintento registra el error/fecha.
- Reloj de revisión negativo rechazado antes de crear temporales o lanzar el sondeo. Los tiempos de prueba son argumentos; no se modifica el reloj del equipo.

Las pruebas de contención/cancelación y límites comprueban contratos del ejecutor ya existente; no se presentan como defectos de producto reproducidos en rojo. Hay siete pruebas nuevas del comprobador y una nueva de ProbeService. Los motores de esta tanda son el ejecutable falso local, sin sitios, cuentas ni datos reales. También pasaron las pruebas anteriores de almacén y entrega a cola.

tools/check.ps1 -Shell completo correcto: 281 Rust ordinarias de núcleo/motor, 20 nativas, 78 UI y 16 herramientas; formato/Clippy/sintaxis, release x64/manifiesto/PE timestamp cero. La lista vacía está cubierta por el parser puro; el recorrido nuevo por proceso se ejecutó con entrada única, no con una fuente vacía. Logs ignorados m4-follow-probe-red/green.log, m4-follow-check-red/green.log, m4-follow-check-error-red/green.log, m4-follow-order-red/green.log, m4-follow-check-final-targeted.log y m4-follow-check-full.log.

Siguiente ficha M4: planificador único dentro de la app con vencimientos, política de red, despertar por cambios y parada/cancelación. Gallery, paginación de fuentes grandes, integración nativa/UI, contador Nuevo y demás criterios siguen pendientes. M3 permanece cerrado; M4 abierto. Permiso GUI recibido y utilizado en la ficha anterior; no se vuelve a invocar la antigua caducidad como bloqueo. Sin dependencia nueva, instalación, dispositivos, cuentas reales, firma real, push ni publicación.
