# M4 · Seguir vídeos y fotos

## Regresiones de la revisión del 7 de diciembre

8 de diciembre. Cuando reaparece una foto que la cola registró como retirada, Seguimiento vuelve a ofrecerla y conserva una sola fila con el mismo identificador de trabajo. Al abrir datos de una compilación anterior, se limpia del registro de vistos la identidad de la foto que tiene un recibo de retirada. La prueba de regresión guardó el estado antiguo, reabrió los almacenes, reutilizó el recibo y volvió a abrirlos para verificar la fila única.

Cuando se importa una página mixta y uno de los motores devuelve `follow_source_limit` o `gallery_no_photos`, la parte que devuelve entradas sirve como punto de partida. La página queda manual y muestra la causa concreta. Si el fallo de uno de los motores es temporal, la página espera a que ambos respondan. Pasó `tools/check.ps1 -Shell` con 569 pruebas de Rust, 195 de interfaz y herramientas, formato, Clippy y compilación PE x64 `b15d09f1…3dd6f`. Registro `spikes/evidence/m7-seguimiento-regresiones-20261207.log`.

## Prueba del 8 de diciembre con una página pública mixta

La ventana conservó la opción «Vídeos y fotos», sin activar la descarga automática. Guardó 35 identidades de fotos y cerró con código cero, sin novedades ni trabajos en cola. El motor de vídeo reconoció tres vídeos integrados, pero los tres remitían a la misma página en los campos que lee Seguimiento. El registro conservó esa dirección y dos pistas de audio. Queda verificar las entradas individuales de vídeo en una fuente pública mixta y los vídeos que solo enumera el motor de galerías. Registro `spikes/evidence/m7-mixed-public-window-repeat-20261208.log`.

En una segunda colección, el motor de galerías enumeró cinco fotos y nueve vídeos. El motor de vídeo recibió HTTP 429. El ensayo se limitó a listar los medios. La aplicación admite solo las fotos de ese listado. Registro `spikes/evidence/m7-video-only-gallery-metadata-20261208.json`. [Colección](https://commons.wikimedia.org/wiki/Category:Video_clips).

## Vídeos individuales de galería

8 de diciembre. Seguimiento usa el motor de galerías cuando el de vídeo solo devuelve la dirección de la página y pistas de audio o indica que no puede interpretar un listado. Se ofrecen vídeos con dirección HTTPS estable y extensión reconocida. Una suscripción anterior que guardaba la dirección general registra las direcciones individuales al comprobarla por primera vez, sin añadir como novedades los vídeos de esa primera revisión. La prueba guarda y reabre la suscripción, distingue el vídeo nuevo y conserva la selección cuando falla la consulta. Otro ensayo pasa un vídeo de galería a la cola y verifica que la revisión siguiente no lo añade dos veces.

En Windows repitió la misma suscripción pública con los motores fijados. Guardó **35 identidades de fotos y tres direcciones de vídeo** en una suscripción manual. La aplicación cerró con código cero y la carpeta de salidas quedó vacía. `tools/check.ps1 -Shell` pasó con 571 pruebas de Rust, 195 de interfaz y herramientas y compilación x64 `b0f21f25…fda1b`. Registros `spikes/evidence/m7-individual-public-videos-20261208.log` y `spikes/evidence/m7-gallery-video-shell-20261208.log`.

## Recorridos anteriores

28 de noviembre. Pedido de Sebas: una página seguida debe poder descargar vídeos y fotos.

- Elección al seguir: vídeos y fotos (predeterminada), solo vídeos o solo fotos. Los vídeos salen del programa de vídeo y las fotos del de galerías, así que nada se lista dos veces.
- Se guarda como Android: `engine` YTDLP con `media` BOTH para ambos; GALLERY para fotos. Las páginas anteriores no cambian.
- Si al seguir solo se puede leer un tipo, se sigue ese y la tarjeta lo dice. En una revisión, el tipo que falla se anuncia y el otro se conserva.
- Cada foto es un trabajo de foto con su propio recibo. Un archivo de nombre único cuyo enlace solo cambia de firma no vuelve a aparecer.

Comprobado: `tools/check.ps1` (485 pruebas de Rust, 36 ignoradas; 187 de JavaScript y herramientas), 62 pruebas nativas (2 ignoradas), Clippy, y la pantalla de Siguiendo en la ventana de desarrollo.

Sin comprobar: ninguna página real ni los motores reales en este recorrido; la revisión con fallo parcial no tiene prueba propia; no se compiló release.

Límites: los vídeos que solo lista el programa de galerías no se descargan en Windows; una foto pendiente cuyo enlace caduque falla al descargar (falta resolverla de nuevo); la elección no se cambia en una página ya seguida; la vista de galería tiene su límite de lectura.

## Conservar novedades cuando falla un motor

28 de noviembre. La prueba de una suscripción mixta encontró dos escrituras en una revisión parcial: primero se publicaban las novedades sin aviso y luego se guardaba el aviso. Si la segunda escritura fallaba, la primera quedaba guardada. Ahora la revisión guarda juntos el aviso y las novedades con la misma operación atómica del almacén.

La regresión comprobó ambas direcciones con motores de ensayo: vídeos disponibles y galería ausente, y fotos disponibles con fallo del motor de vídeo. Se publicó un solo cambio por revisión. Se conservaron el modo mixto, los vistos y la novedad anterior. La nueva novedad y el aviso volvieron a aparecer al reabrir el almacén. Pasaron 23 pruebas de revisión y entrega. Registros `spikes/evidence/m7-mixed-partial-red-20261128.log` y `spikes/evidence/m7-mixed-partial-green-20261128.log`. Queda comprobar la página mixta con los motores de distribución y resolver la identidad de la foto al descargarla.

Con el motor de galerías fijado, dos consultas de metadatos de la misma colección pública devolvieron los mismos dos pares de categoría y SHA-1 en el mismo orden. Los dos pares eran distintos entre sí. El ensayo consultó solo las dos primeras filas y no descargó imágenes. Esto confirma el dato para esa colección. Quedan incorporarlo al seguimiento y verificar una rotación de enlace. Registro `spikes/evidence/m7-gallery-identities-20261128.json`.

## Renovar el enlace antes de descargar

28 de noviembre. Cuando el motor informa categoría y SHA-1 de la foto, Siguiendo conserva esa identidad en las entradas conocidas y pendientes. Una revisión reconoce la misma foto aunque cambien su firma, el servidor o la ruta. Antes de entregar una selección de fotos identificadas, QuietDLP vuelve a consultar la página una sola vez. Envía a la cola el enlace actual y guarda un recibo por suscripción e identidad. Si la galería se leyó completa y la foto ya no figura, Historial muestra que no aparece en la página seguida. Si la lectura es incompleta, la foto sigue pendiente. Las fotos sin identidad estable requieren una acción manual. La lista de pendientes muestra la página de origen de la foto.

La prueba detectó otro fallo: tras guardar una foto, QuietDLP retiraba su enlace y luego rechazaba el registro al reabrir. La regresión guardó una foto sintética, reabrió la cola y cotejó el archivo y el identificador. Otro recorrido comprobó que se pidió el enlace renovado, que una foto retirada se registró una sola vez y que una confirmación interrumpida conservó los dos recibos al reabrir. El motor de distribución leyó además tres filas sintéticas sin SHA-1, sin descargar los archivos. Registros `spikes/evidence/m7-completed-follow-photo-red-20261128.log`, `spikes/evidence/m7-refreshed-follow-photo-red-20261128.log`, `spikes/evidence/m7-refreshed-follow-photo-green-20261128.log` y `spikes/evidence/m7-gallery-metadata-20261128.json`.

Queda el recorrido mixto desde la ventana con los dos motores de distribución. Los vídeos que solo lista el motor de galerías quedan fuera del flujo implementado.

La batería final pasó 552 pruebas de Rust y 190 de JavaScript y herramientas, con formato, Clippy y comprobación PE. SHA-256 del ejecutable `fc9b3a97ed290befe34ec6e7d3c05ae8a99de9edae87de4cacc2512efccff340`. Registro `spikes/evidence/quietdlp-m7-follow-photo-shell-final-20261128.log`.

29 de noviembre. Desde Siguiendo pedí vídeos y fotos con dos fuentes públicas. La galería quedó en «Solo fotos», conservó tres identidades y avisó que no pudo leer vídeos. El canal quedó en «Solo vídeos», conservó 23 entradas de partida y avisó que no pudo leer fotos. Ambos quedaron en modo manual, sin novedades, y la cola vacía. La ventana cerró con código cero y guardó las dos páginas. Este ensayo usa los motores de distribución y cubre las dos rutas parciales. Queda una sola fuente pública que ofrezca ambos formatos. Registro `spikes/evidence/m7-native-public-follow-repeat-20261129.log`. [Colección de prueba](https://commons.wikimedia.org/wiki/Category:Featured_pictures_of_paintings_by_Albert_Bierstadt) · [Canal de prueba](https://video.blender.org/c/blender_open_movies).

## Correcciones de la revisión de M4–M7

30 de noviembre. La regresión de entrega reprodujo que una lectura vacía daba por retirada una foto pendiente. Con la corrección, una lectura vacía, un límite, filas descartadas o identidades incompletas conservan las fotos cuya presencia queda por confirmar. Una consulta completa que omite una identidad todavía permite registrar una retirada. La prueba anterior de renovación y reapertura conserva esa cobertura.

El planificador ahora aplaza el reintento automático de la página hasta su siguiente revisión. La regresión produjo antes tres intentos fallidos y después uno en tres ciclos, y comprobó que la revisión siguiente encoló las dos fotos. En una tanda mixta, el fallo de la galería dejó la foto pendiente, encoló el vídeo y devolvió el aviso. La entrega manual sigue disponible. La interfaz muestra en cada página automática el aviso de fotos por añadir manualmente, verificado en inglés y español.

Registros `spikes/evidence/m8-follow-*-20261130.log`.

En la ventana de Windows, el aviso apareció únicamente en la página automática y usó el texto correcto en español e inglés. Las dos páginas de prueba conservaron su foto pendiente, con la cola vacía y un cierre normal. Registros `spikes/evidence/m8-follow-manual-photo-native-about-20261130.log` y `spikes/evidence/m8-follow-manual-photo-native-about-paper-20261130.log`.

4 de diciembre. Claude revisó las cuatro correcciones. El aplazamiento hasta la revisión siguiente se aplica también a otros fallos de entrega automática, como la falta de espacio. La regresión de una foto retirada observó dos entradas en el contador donde debía haber una. Con la corrección, la foto retirada conserva su recibo y figura como fallida en Historial. Solo la otra foto suma al contador de aceptación y al indicador de novedades, también al reabrir la cola. Los acumulados de aceptación anteriores se conservan. Registros `spikes/evidence/m4-missing-photo-counter-red-20261204.log` y `spikes/evidence/m4-missing-photo-counter-green-20261204.log`.

Un extractor sintético enumeró 501 fotos con identidades distintas. El almacén avisó del límite de pendientes, conservó las 501 entradas y devolvió la última sola al pedir la página siguiente después de reabrir. Queda comprobar el recorrido con ese lote en la ventana. Registro `spikes/evidence/m4-follow-check-delivery-20261204.log`.

El planificador también informó dos admisiones al procesar una foto vigente y una retirada. Después de la corrección, la respuesta de entrega y el resumen automático cuentan una admisión. La prueba de reintento interrumpió el guardado de Seguimiento, reabrió la cola y confirmó los mismos recibos sin duplicarlos. Pasaron 41 pruebas de consulta, entrega y planificación. Dos pruebas de transferencia local quedaron fuera de esa ejecución. Pasó también la comprobación de la aplicación nativa. Registros `spikes/evidence/m4-automatic-removed-photo-red-20261204.log`, `spikes/evidence/m4-follow-accepted-count-20261204.log` y `spikes/evidence/m4-follow-accepted-native-check-20261204.log`.

Con espacio desconocido en la carpeta de destino, la cola rechazó una foto sintética de Seguimiento sin crear trabajo ni avanzar el contador. Al reabrir el almacén seguía pendiente. Cuando la consulta de espacio devolvió un resultado válido, la cola aceptó una sola foto y vació ese pendiente. Registro `spikes/evidence/m4-follow-unknown-space-20261204.log`.

La interfaz de QuietDLP cargada en Edge, con respuestas sintéticas de la aplicación nativa, mostró en español e inglés el aviso de más de 500 pendientes y el recuento 501. Recorrió seis páginas. La última mostró una sola foto, desactivó Siguiente y dejó el foco en Anterior. Al volver, recuperó el foco en «Revisar pendientes». En lugar de la dirección interna de la foto, mostró el enlace de la página seguida. No se solicitó ninguna descarga. El ensayo del almacén con identidades se ejecutó por separado. Queda unir ambos recorridos en una ventana instalada de Windows. Registros `spikes/evidence/m4-pending-photos-browser-es-20261204.log` y `spikes/evidence/m4-pending-photos-browser-en-20261204.log`.

## Direcciones temporales de fotos

4 de diciembre. El almacén inicial y la admisión de fotos con identidad estable registran la identidad y huellas SHA-256 de la dirección y la clave de ruta para el cotejo. La miniatura de la página seguida tampoco reutiliza la dirección de una foto identificada. La prueba partió de un registro anterior con dirección y miniatura completas, cotejó la misma foto al revisarla y volvió a abrir el almacén sin crear novedades. La segunda admisión del mismo enlace no incrementó el contador. Los registros sin coincidencia comprobada y las copias de respaldo históricas quedan fuera de esta limpieza.

En la cola de una foto identificada, la descripción de la fila usa ahora la dirección de la página seguida. El recibo guarda una huella de la dirección anterior para cotejar los reintentos, con compatibilidad de lectura para recibos anteriores. El recurso renovado sigue asociado al trabajo de foto mientras hace falta para descargar. La prueba de un fallo de guardado confirmó que los mismos recibos se reconocen después de reabrir y que el recuento nativo deduplica el pendiente con un recibo antiguo o con huella. Registros `spikes/evidence/m4-follow-seen-privacy-red-20261204.log`, `m4-follow-queue-privacy-red-20261204.log`, `m4-follow-photo-privacy-final-20261204.log` y `m4-follow-photo-privacy-native-20261204.log`.

Con los dos extractores sintéticos, el planificador leyó una fuente mixta y admitió un vídeo y dos fotos identificadas. En la revisión siguiente conservó las tres admisiones y no encoló duplicados. El recorrido comprobó la admisión sin transferir los archivos. Registro `spikes/evidence/m4-follow-mixed-automatic-20261204.log`.

Para comprobar la compatibilidad de la cola, se guardaron dos recibos y se restauró el formato anterior en uno de ellos. Tras reabrir, el reintento reconoció ambos recibos, confirmó la entrega sin duplicados y contó solo la foto disponible. Registro `spikes/evidence/m4-follow-old-queue-reopen-20261204.log`.

## Marca de novedad después de publicar una foto

4 de diciembre. Una foto publicada pierde su dirección temporal al guardar la salida. La cola la confundía entonces con una foto retirada y dejaba de mostrarla como novedad. La regresión reprodujo el fallo al reabrir. Con la corrección, una foto publicada conserva su marca de novedad y su recibo. Volver a admitirla devuelve el mismo identificador y marcar la página como vista limpia el indicador. El ensayo publicó los bytes sintéticos bajo `photo (2).gif`, conservó intacto `photo.gif` y comprobó que la cola retiró la dirección temporal. Se ejercitó el paso de publicación de la cola con bytes ya obtenidos. La transferencia HTTP con el enlace renovado sigue pendiente en esta compilación. Registros `spikes/evidence/m4-follow-published-new-red-20261204.log`, `m4-follow-published-new-green-20261204.log` y `m4-follow-published-integration-20261204.log`.

El intento de volver a comprobar la galería pública terminó durante la lectura. El motor fijado falló al resolver el servidor (Windows 11001). Quedan la fuente mixta y la fuente con audio original en la ventana. Registros `spikes/evidence/m4-follow-published-public-gallery-20261204.log` y `m4-public-gallery-network-20261204.log`.

## 501 fotos en la ventana nativa

4 de diciembre. El ejecutable Windows `1200ef42…412f` abrió una copia del almacén generado con 501 fotos e identidades sintéticas. En español, Siguiendo mostró 501 novedades y pendientes, cero aceptadas y el aviso de más de 500. «Revisar pendientes» mostró seis páginas. La última mostró solo `Item 501.gif` y desactivó «Página siguiente». Marqué una foto en la primera página y otra en la última. El recuento llegó a dos antes de volver a Siguiendo, donde las 501 seguían pendientes. Cerré con código 0. El almacén conservó su SHA-256 y la carpeta quedó sin descargas. Registro `spikes/evidence/m4-follow-501-native-integrity-20261204.json`.

## Fotos distintas que comparten una dirección

5 de diciembre. La prueba reprodujo que el almacén omitía una foto cuando otra con identidad distinta había usado la misma dirección. Ahora la consulta y el recibo distinguen ambas identidades. La prueba admitió la primera, reabrió Seguimiento, descubrió la segunda y rechazó la selección anterior. Al elegir la segunda, la cola guardó otro recibo. Después de reabrir, mostró dos novedades y permitió marcar ambas como vistas. La prueba ejercitó la admisión sin transferir archivos.

La ventana guarda la identidad de cada foto seleccionada cuando el extractor la proporciona. Una selección obsoleta recarga la lista y deja la foto nueva sin marcar. Una segunda prueba reprodujo que una lectura iniciada para la primera foto podía marcar su reemplazo como retirado. Con la corrección, ese resultado queda obsoleto, la fila nueva sigue pendiente y la cola no cambia. Registros `spikes/evidence/m4-reused-photo-address-red-20261204.log`, `m4-reused-photo-stale-red-20261204.log`, `m4-reviewed-photo-stale-20261205.log`, `m4-reviewed-photo-follow-tests-20261205.log` y `m4-reviewed-photo-frontend-20261205.log`.

Las dos transferencias con el servidor sintético local volvieron a agotar el tiempo. Al inspeccionar los datos, las fotos vigentes seguían esperando reintento. Una conexión de control al mismo equipo devolvió el error Windows 10013. El ensayo de red pública tampoco encontró DNS para la galería de prueba. Registro `spikes/evidence/m4-reviewed-photo-transfer-20261205.log`.

La ventana nativa de la compilación x64 `b5b75d7d…51a4` abrió un almacén aislado con una foto identificada. «Descargar seleccionadas» llegó al motor y mostró «No se pudieron leer las fotos del enlace». La fila siguió marcada, el almacén conservó su huella al cerrar y la carpeta de salidas quedó vacía. Pasaron 486 pruebas del núcleo y el motor al excluir 17 casos de conexiones locales, 62 nativas y 194 de interfaz y herramientas. Registro `spikes/evidence/m4-reviewed-photo-window-data-20261205.json`.

## Límite de la fuente y primera revisión de un perfil

5 de diciembre. Un extractor sintético de 1.001 fotos reprodujo que Seguimiento aceptaba una lista incompleta como punto de partida. Ahora devuelve `follow_source_limit`, igual que al superar el límite de vídeos. El alta de solo fotos queda sin guardar. En una página ya seguida, la revisión conserva los vistos y los pendientes anteriores y guarda el aviso. El ensayo de 501 fotos sigue pasando y el límite de la vista previa de galería conserva su comportamiento.

En una página mixta restaurada desde perfil, el primer intento con un solo motor disponible guardaba un punto de partida incompleto. La prueba reprodujo ese cambio. Ahora se guarda el aviso y se mantiene pendiente la primera revisión. Tras reabrir y obtener ambos resultados, el vídeo y las dos fotos que ya existían se toman como punto de partida. La siguiente revisión deja la lista de novedades vacía. Las páginas mixtas ya iniciadas conservan la revisión parcial de la parte que sí se pudo leer.

Pasaron 45 pruebas de consulta, entrega y planificación, 12 de publicación y conversión, 62 nativas y 194 de interfaz y herramientas. Quedaron fuera dos transferencias locales de Seguimiento. El control de conexión al mismo equipo devolvió Windows 10013. Registros `spikes/evidence/m4-follow-gallery-baseline-20261205.log` y `spikes/evidence/m4-follow-gallery-baseline-native-20261205.log`.

Pasaron también las 181 pruebas del núcleo, la conversión con FFmpeg y FFprobe verificados, Clippy y la inspección PE x64. La compilación tiene SHA-256 `09b508e5af7436533681d3de14b3c4092931ec78da9518c9524b6577e4899473`. Cargo mantiene el aviso previo sobre `tauri-plugin-updater`. El control de DNS público devolvió Windows 11001. Registros `spikes/evidence/m4-conversion-real-repeat-20261205.log` y `spikes/evidence/m4-gallery-baseline-core-20261205.log`.
