# M4 · Seguimiento conectado al ciclo nativo

Ficha del 2026-11-18, después del planificador del motor (2ccd446). Sigue siendo M4; no añade pantallas de M5.

Services abre FollowStore en la raíz de estado existente antes de construir cola/procesos. No migra datos ni cambia el layout pendiente con Claude. El arranque recupera un backup tipado válido y suma su indicador al aviso existente; datos futuros bloquean el servicio sin degradar a defaults ni reemplazar archivos. Principal y backup dañados se conservan y producen el error de arranque existente.

El nuevo Worker nativo posee un solo FollowScheduler y sus canales de ajustes, red y parada. Setup lo arranca y comparte el mismo monitor de conectividad con la cola. Los tres caminos de guardado de ajustes (generales, reglas y calidad recordada) lo notifican después de confirmar el guardado. Sin páginas espera notificaciones, sin verificar motores ni lanzar procesos. Al aparecer una página exige Bundle.ensure, que comprueba las huellas oficiales fuera del hilo de interfaz y retiene los bloqueos de lectura. Solo después puede ejecutar el planificador. No se añade transporte HTTP ni dependencia.

snapshot incorpora un objeto following con actividad, error estable y último informe del motor: contadores, bloqueo y fallos por ID. No expone diagnósticos brutos. Aún falta que la interfaz lo consuma, muestre los avisos e implemente las acciones de páginas seguidas.

Al solicitar salir, la app siempre coordina la parada del Worker, incluso si no hay descargas activas. Peticiones repetidas de cierre esperan el mismo proceso de salida; no lanzan varias paradas ni permiten salir antes de marcar completado. Worker avisa al planificador, espera su tarea y llama al shutdown existente de la cola. Una exclusión asíncrona serializa consumidores simultáneos de shutdown. No se cambia todavía el contrato interno de parada de Queue ni su coste con muchas filas.

Pruebas nuevas del servicio nativo:

- API del almacén en Services inicialmente ausente: después, carga de página, recuperación de backup y rechazo de versión futura con bytes intactos.
- Ambos archivos dañados: arranque bloqueado, ningún default persistido ni cola expuesta.
- Worker inicialmente ausente: después, arranque único con almacén vacío, segunda llamada rechazada y parada sin lanzar/verificar motores inexistentes; cierre marcado solo al terminar y arranque posterior rechazado.
- Alta posterior al arranque: primero roja porque faltaba la comprobación; después, motor ausente o archivo alterado impiden todo sondeo/admisión. Fecha, vistos, contador, pendientes y bytes no avanzan. Son dos variantes de la misma prueba y no se ejecuta el archivo alterado.

Las 24 pruebas nativas dirigidas y Clippy de todos sus targets pasaron. Las pruebas funcionales de sondeo/red/cancelación del motor son las de M4-PLANIFICADOR-SEGUIDOS; las nuevas pruebas nativas verifican arranque/lifecycle/integridad y no equivalen a un seguimiento remoto real. No se usan cuentas ni datos del usuario.

Pendientes: controles/avisos de seguimiento y recorrido real de esa función, Gallery, fuentes de más de 1.000 entradas y optimización de escrituras por fila. M4 sigue abierto. No hay nuevo bloqueo de permiso para abrir/probar la aplicación; no se instalan paquetes, publican cambios, usan dispositivos o firman artefactos con claves reales.

Comprobación completa: tools/check.ps1 -Shell correcto, 290 Rust ordinarias, 24 nativas, 78 UI y 16 herramientas; formato/Clippy/sintaxis/release/manifiesto/PE timestamp cero correctos. Log ignorado m4-follow-native-full.log.

Ventana real del nuevo release, SHA-256 122b6eeba2f782edde19d418ffe44f82932edf9c42410705ce63debd9ff9cb27, abierta con el lanzador aislado ya autorizado. Carpeta gui-authorized-20261118-a: interfaz española, fila en pausa y pantalla Historial con «1 de 1 tareas»/«Terminada · 100%» conservadas. Alt+F4 solicitó la nueva parada; una observación inmediata todavía veía la ventana y la siguiente ya no; consulta de procesos limitada a esta instancia dio cero. No se mide un tiempo de cierre/arranque con este recorrido. El vídeo generado conserva SHA-256 299b61f0448f467a286341412c8aac9ed31ae0101b15b7fa05892b1fcacb43b2, la otra fila sigue pausada y no se creó follows.json vacío. El lanzador sin ventana produjo el aviso esperado «did not expose a targetable window»; la ventana real se seleccionó después del listado, sin relanzar a ciegas.

Este recorrido prueba apertura/cierre con seguimiento vacío y datos sintéticos conservados. No prueba una revisión remota real, seguimiento en bandeja, cierre forzado E1, Narrator, escala 200 %, rendimiento de una cola grande ni instalación. Se sigue viendo posible recorte vertical del texto de estado en filas; el ajuste M5 queda pendiente, sin declarar la revisión visual completa.

## Fuente pública y límite del listado

El 22 de noviembre, el ensayo de alta recibió 1.001 entradas repetidas y las convirtió en una sola. El alta daba por completo ese resultado. El analizador ahora mide el límite sobre lo que devolvió el motor antes de filtrar. El alta rechaza una fuente incompleta y la revisión conserva sus datos anteriores. Pasaron diez pruebas dirigidas de Seguimiento.

Con el canal público de películas libres, la dirección terminada en /videos falló con un error de red. El mismo motor reconoció la dirección principal. Con ella, QuietDLP guardó 23 entradas como referencia, reabrió el almacén y volvió a consultar sin generar pendientes ni guardar vídeos. [Canal público de ensayo](https://video.blender.org/c/blender_open_movies/videos).

Registros `spikes/evidence/m4-follow-list-limit-red-20261122.log`, `spikes/evidence/m4-follow-list-limit-green-20261122.log` y `spikes/evidence/m4-follow-public-channel-root-20261122.log`.
