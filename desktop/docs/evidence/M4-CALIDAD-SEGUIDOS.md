# M4 · Editar calidad de páginas seguidas

Ficha del 2026-11-18, 19:52 Bogotá. FollowStore.set_quality cambia solo la calidad de una página existente; valida opciones, rechaza fotos mientras Gallery no está integrado y conserva pendientes, conocidos, fecha, contador, intervalo y automático. No-op sin escritura, fallo sin avanzar memoria y notificación solo tras commit reutilizan el almacén existente.

Nuevo comando set_follow_quality limitado a la ventana y origen local, con preset validado y protección de cierre. La vista muestra la calidad actual, selector y Guardar calidad por página, y explica que las entradas ya aceptadas conservan sus opciones. Borrador conservado ante fallo, sin guardar al cambiar el selector. Las operaciones devuelven foco al campo/botón de la página después de reactivar los controles; se conserva la posición de lectura. Recursos y Funciones EN/ES; sin dependencia o ajuste global nuevos.

Ejecutado:

- API ausente primero roja; prueba de calidad de audio MP3 128, no-op, escritura real de backup bloqueada, lectura tras reabrir y exclusión de fotos. Pendientes, contador y opciones anteriores intactos.
- Integración de entrega: primer trabajo admitido en vídeo, cambio a audio y segundo trabajo con la calidad nueva. El primero conserva calidad/procesamiento; ambos mantienen sus opciones después de reabrir la cola. No se ejecutaron descargas en esta prueba, red aislada Offline.
- Prueba UI primero roja por ausencia del editor, después verde: cambiar selección no guarda, envío explícito solo con ID/preset, fallo mantiene borrador, error traducido y foco al selector. Las cinco pruebas anteriores de seguimiento siguen verdes.
- tools/check.ps1 -Shell correcto: 314 Rust ordinarias, 33 nativas, 93 UI y 16 herramientas; formato, Clippy, sintaxis, release y manifiesto/PE timestamp cero. Logs ignorados m4-follow-quality-red/green.log, m4-follow-quality-ui-red.log y m4-follow-quality-check.log.
- Ventana real ES con la colección de 501: desplegable por teclado Home/Down/Enter eligió 1080p; comprobar disco antes de guardar confirmó altura cero original. Tab/Enter guardó, se mostró calidad actual 1080p y el foco visible volvió al selector. Altura 1080 en disco; 501 pendientes, contador dos e intervalo 0,5 intactos; SHA de cola y sesiones sin cambio respecto a la ficha anterior. No se descargó ninguna entrada. Release 2addd1262c1d4db88bbe175f7b4865ac4da593840bb16b60f9e5802d2ae5f7bb. Se cerró la instancia; servidor de la ficha anterior sigue detenido.

No se repitió una descarga real ni nueva reapertura GUI para esta calidad: esa conservación se comprobó en la integración del motor. Sin cuentas/sitios remotos, instalación, Narrator o escala 200 %. M3 único hito cerrado, M4 abierto. Siguiente: consultar pendientes por páginas y seleccionar cuáles entregar a la cola; retirada segura/Nuevo/Gallery/sesiones por motor siguen pendientes.
