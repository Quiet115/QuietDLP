# M4–M5 · Subtítulos y capítulos dentro del vídeo

Comprobado el 2026-11-17, 22:12 Bogotá. Selección de idiomas anunciados por la inspección actual, pistas manuales/automáticas identificadas, MP4/MKV y capítulos dentro del vídeo conectados a opciones tipadas, cola persistida, IPC, Avanzado, detalle y Funciones EN/ES. Simple no envía estas opciones. El detalle describe los subtítulos solicitados; no promete traducción ni disponibilidad posterior del servidor.

Fuente leída: Subtitles.kt y construcción de solicitudes en DownloadService.kt. Android excluye subtítulos/capítulos al recortar porque usan los tiempos completos. Regresión Windows primero roja: aceptaba esa combinación. Corregida antes de guardar/iniciar y al ejecutar filas reabiertas; interfaz desactiva y explica opciones incompatibles. La cola rechaza peticiones contradictorias en vez de borrar opciones silenciosamente. Serialización antigua sigue cargando con defaults sin efectos nuevos.

Adaptación estricta: de uno a ocho códigos ASCII de hasta 64 bytes, únicos; solo inside/mkv. Se rechazan expresiones, argumentos, palabra especial all y live_chat. La selección UI exige la inspección del mismo enlace; los controles no conceden acceso a archivos. Más de 200 pistas anunciadas muestra aviso y limita la lista visible, sin modificar datos guardados. No se pide --write-subs junto con incrustación, para que el motor retire sus intermedios. No se habilitan sidecars ni división por capítulos: la publicación conserva el contrato actual de un archivo por trabajo.

Pruebas ejecutadas: validación pública de argumentos, compatibilidad antigua, recuperación de opciones tras reabrir cola, rechazo sin crear trabajo y petición UI que descarta controles inaplicables. Detalle en dos idiomas con nodos sintéticos. API ausente primero roja, después verde; no se ejecutó navegador o ventana. Las cuatro guías visuales se aplicaron al diseño existente con controles nativos y texto accesible; lint app de cuatro fuentes: cero fallos/avisos.

`tools/check.ps1 -Shell` final: 208 Rust ordinarias núcleo/motor, 17 nativas, 56 UI y 12 herramientas correctas, más el ensayo largo ejecutado previamente. Formato, Clippy, sintaxis y release x64/PE correctos. Sigue la advertencia de manifiesto por dependencia updater declarada aún sin integrar. Evidencia ignorada: video-options-check.log.

`tools/verify-video-options.mjs` ejecutado con autorización para loopback y datos generados: tres trabajos reales, cinco binarios con SHA verificado y plugins externos deshabilitados. MP4 con dos pistas mov_text, MKV con dos pistas subrip; idiomas spa/eng y ambos textos extraídos y cotejados. Otra página anuncia dos capítulos y produce MP4 con nombres First chapter/Second chapter y segundo inicio en 2 s. Códecs H.264/AAC conservados; no se compararon paquetes aquí. Duración 4 s (MKV 4.023 s). Identidad fuerte/hash, historial reabierto, fuente intacta y exactamente tres archivos publicados, sin sidecars. Evidencia video-options.json, fuente SHA 2f8b04e03da64517414ad7d4a2b29afdc68a566887366d607c98bf8ec2486461.

Los dos primeros ensayos detectaron una suposición incorrecta del fixture: el extractor HTML5 no combinaba sus pistas con capítulos JSON-LD. Se separaron páginas que anuncian realmente cada función. Otro fallo era la comprobación del prefijo de rutas extendidas de Windows en el propio test; se corrigió comparando rutas reales bajo el fixture. No se cambió producto para aceptar los resultados. La combinación subtítulos+capítulos se verificó con el motor ficticio, no con una fuente real que anuncie ambos. Las ramas de extracción se consultaron en el [código oficial fijado](https://github.com/yt-dlp/yt-dlp/blob/2026.10.26/yt_dlp/extractor/generic.py) y su [analizador común](https://github.com/yt-dlp/yt-dlp/blob/2026.10.26/yt_dlp/extractor/common.py).

Pendiente: archivos .srt separados, dividir capítulos, SponsorBlock, preferencias recordadas de subtítulos, avisar ante pistas retiradas por el servidor y QA nativa. No se tocaron cuentas, red del equipo, dispositivos, claves, registro, Android o instalador; copias duraderas conservadas. Ningún hito cerrado.

## Ensayo de archivos separados

21 de noviembre. Los motores fijados, contra dos páginas de bucle invertido, produjeron un MP4 y dos SRT en inglés y español, y otro MP4 con dos archivos de capítulos. Los SRT conservaron el texto y el primer intervalo. FFprobe leyó capítulos de 2,2 s y 2 s con vídeo H.264 y audio AAC. El original sintético conservó su SHA-256. La primera ejecución produjo además el sufijo de título del extractor HTML5. La repetición fijó el nombre del clip de ensayo para verificar el conjunto de salidas.

La cola y la ventana siguen pendientes. El próximo cambio debe registrar el conjunto de salidas antes de moverlas, conservar resultados ya publicados si se interrumpe después del primer archivo y reintentar sin pisar archivos ajenos ni duplicar entradas. Registros `spikes/evidence/m4-multiple-output-engine-20261121.json` y `spikes/evidence/m4-multiple-output-engine-repeat-20261121.log`.

En otro ensayo, Windows movió una carpeta con un vídeo y dos SRT mediante una sola operación sobre su identificador. El nombre inicialmente ocupado siguió intacto. El nombre alternativo apareció con los tres archivos y se verificaron sus bytes. Propuse a Claude que los nuevos trabajos con varias salidas usen una carpeta por trabajo dentro del destino elegido. Registro `spikes/evidence/m4-multiple-output-directory-20261121.log`.

El 22 de noviembre forcé el cierre de un proceso de ensayo en dos momentos. En el primero ya había guardado los tres archivos y su diario, pero aún estaban en la carpeta temporal. En el segundo ya había movido la carpeta, pero aún no había confirmado la publicación. Al reabrir recuperé un solo conjunto en ambos casos y comprobé la identidad de la carpeta, la de cada archivo y sus bytes. Una carpeta ajena en la ruta esperada detuvo la recuperación y conservó su contenido. Una segunda reapertura mantuvo los mismos resultados.

El ensayo usa archivos sintéticos y una operación en el mismo volumen. Quedan la recuperación tras pérdida de energía, la aprobación de la carpeta por trabajo y la integración con la cola. Registro `spikes/evidence/m4-publication-crash-20261122.log`.

## Recordar el formato y los idiomas

22 de noviembre. En Avanzado, «Recordar la selección de subtítulos» guarda el formato y los idiomas de una descarga aceptada. La opción está desactivada por defecto. Cada inspección vuelve a comprobar las pistas del vídeo y la selección solo incluye las visibles que coinciden. La app decide si son automáticas según el vídeo actual. Las preferencias se guardan en este equipo.

La prueba de guardado conjunto bloqueó la escritura y conservó calidad e idiomas anteriores. Al quitar el bloqueo, guardó ambos ajustes y los recuperó al reabrir. Pasaron 660 comprobaciones, formato, Clippy y el examen del ejecutable. SHA-256 `29d22f8446334bf737baf1722357c2d2df2d537435d86e3908dd40974b758433`.

En la ventana en español busqué «subtítulos», llegué al ajuste con Enter y lo activé con Espacio. El primer clip sintético se guardó como MKV con una sola pista SubRip en español, confirmada por FFprobe. En la segunda apertura, otra página sintética preseleccionó MKV y español después de leer los detalles. Cerré ambas copias con código 0. El servidor vio una sola petición a la pista elegida y la segunda página solo se inspeccionó. Evidencia local `test-data/m4-subtitle-window-20261122/loopback.log`.

## Aviso de subtítulos retirados

22 de noviembre. La página de ensayo anunció inglés y español al inspeccionar el vídeo y retiró inglés antes de descargarlo. QuietDLP guardó un MKV de 98.033 bytes con título acentuado. FFprobe confirmó vídeo H.264, audio AAC y una pista SubRip en español. El anuncio de finalización y la fila de Historial mostraron «Faltan subtítulos» y el 100 %. El aviso reapareció en Historial después de cerrar y reabrir. Ambas aperturas cerraron con código cero y la cola conservó su huella. La segunda apertura no consultó el servidor.

La primera ejecución había fallado al decodificar la salida con tildes del motor. La versión corregida solicita UTF-8. El motor comunica un indicador por cada pista elegida y QuietDLP guarda el aviso junto con el diario de publicación. Pasaron las regresiones de reapertura y recuperación del diario. El ensayo separado comprobó dos, una y ninguna pista. Si una pista sigue anunciada y su archivo responde 404, el motor devuelve un fallo. Pasaron 664 comprobaciones ordinarias, formato y Clippy. El ejecutable `b54f87cd…205d05` pasó la inspección PE. Registros `spikes/evidence/m4-warning-window-20261122.json`, `spikes/evidence/m4-subtitle-notice-utf8-streams-20261122.json` y `spikes/evidence/quietdlp-m4-subtitle-notice-utf8-20261122.log`. [Código del motor fijado](https://github.com/yt-dlp/yt-dlp/blob/2026.10.26/yt_dlp/YoutubeDL.py).

## Ensayo de SRT junto al vídeo

El 22 de noviembre guardé el registro de tres archivos sintéticos y forcé el cierre antes del primer movimiento, después de mover el vídeo y después de mover todo el conjunto. La recuperación verificó las identidades de volumen y archivo, los bytes y el sufijo compartido de `Video (2).mp4`, `Video (2).en.srt` y `Video (2).es.srt`. Volver a recuperar dejó exactamente los mismos tres archivos.

En el cierre tras mover el vídeo, un archivo ajeno de bytes idénticos ocupó el nombre español. Su identidad era distinta. La recuperación detuvo el conjunto antes de mover el SRT inglés. Tras retirar el archivo ajeno del ensayo, se completaron los dos movimientos sin tocar el vídeo ya publicado. El arnés usa un diario de ensayo y movimientos de Windows sin sobrescribir. Queda integrar el diario con la cola y probar las salidas reales. Registro `spikes/evidence/m4-sibling-publication-crash-20261122.log`.

### Integración en la cola

La cola guarda el vídeo y los SRT aparte en una carpeta de preparación del mismo volumen. Antes del primer movimiento registra el nombre final, la identidad y la huella de cada archivo. Si un nombre está ocupado al elegirlo, el sufijo se aplica al vídeo y a sus SRT. Si un archivo ajeno ocupa un nombre después de guardar el diario, la cola conserva el diario y pausa solo ese trabajo. Al reintentar comprueba cuáles archivos ya se publicaron y completa los pendientes.

La regresión de cola pasó con un SRT ajeno y el sufijo compartido. Una segunda prueba movió el vídeo antes de la recuperación e introdujo un SRT ajeno de los mismos bytes. La comprobación de identidad conservó ese archivo y dejó pendiente el SRT inglés. Al retirar el archivo de ensayo, dos recuperaciones consecutivas dejaron exactamente los tres archivos del trabajo. Otra prueba abrió una cola con un diario bloqueado y una segunda fila, que conservó su estado. El reintento completó el trabajo tras retirar la colisión sintética.

El motor fijado descargó un MP4 y dos pistas WebVTT desde el servidor sintético. FFmpeg produjo dos SRT con los textos en español e inglés. Coincidieron el SHA-256 del original y del vídeo publicado. Los tres nombres conservaron el sufijo « (2) », el SRT ajeno conservó sus bytes y la cola reabrió con una sola fila terminada. Registro `spikes/evidence/m4-queue-srt-live-final-20261122.log`.

### Carpeta de capítulos con archivos abiertos

En un ensayo con dos archivos sintéticos, Windows devolvió acceso denegado al renombrar su carpeta mientras ambos identificadores seguían abiertos. Ocurrió tanto con permiso de compartir lectura como con lectura y eliminación. En los dos casos permanecieron la carpeta original y sus archivos. El ensayo anterior movió el directorio después de cerrar los identificadores de los archivos. Queda revisar la alternativa de reservar una carpeta por trabajo y mover cada archivo por identidad con un diario. Registro `spikes/evidence/m4-chapter-directory-handles-20261122.log`. [Reglas de renombrado de Windows](https://learn.microsoft.com/windows-hardware/drivers/ddi/ntifs/ns-ntifs-_file_rename_information#remarks).

El 23 de noviembre, el motor fijado escribió `001 Inicio.mp4` y `002 Final.mp4` en un subdirectorio de trabajo mediante la plantilla de capítulos. El vídeo completo, cuyo título incluía « - 03 », quedó en el directorio de trabajo principal. El subdirectorio identifica las dos salidas sin depender del texto del título. FFprobe confirmó que ambas partes tienen vídeo H.264 y duran aproximadamente dos segundos. El original conservó su huella. Queda publicar esos archivos desde la cola. Registro `spikes/evidence/m4-chapter-stage-20261123.json`.

El mismo día ensayé reservar la carpeta final y mover cada capítulo por su identificador. Tras mover el primero, sustituí la carpeta final por una carpeta ajena de prueba. El diario rechazó la sustitución y conservó sus bytes. Al recuperar la carpeta original, el segundo capítulo se publicó y otro reintento mantuvo los dos archivos. La colisión inicial conservó su contenido. Este recorrido utiliza un diario de ensayo. Queda integrarlo en la cola cuando se confirme la publicación en carpeta reservada. Registro `spikes/evidence/m4-chapter-reserved-folder-20261123.log`.

### División desde la cola

En Avanzado, «Capítulos» ofrece desactivar, conservar dentro del vídeo y guardar como vídeos separados. La división usa una carpeta por trabajo. Si salen menos de dos capítulos, la cola guarda el vídeo completo y lo indica en Historial. El nombre de la carpeta usa la plantilla de descarga. La configuración predeterminada incluye el identificador del vídeo. Se mantiene la exclusión con subtítulos y con recorte para conservar tiempos coherentes.

La cola reserva el directorio con sufijo de colisión antes de mover los archivos. La carpeta puede aparecer en el Explorador mientras se completa el traslado. Historial ofrece los nombres y «Abrir carpeta de capítulos» tras verificar todos y guardar el resultado. La regresión de publicación interrumpida conservó una copia ajena de los mismos bytes y rechazó un directorio sustituido. Al volver a colocar el directorio registrado, recuperó los dos capítulos sin duplicarlos. Registro `spikes/evidence/m4-chapter-publication-20261123.log`.

Con el motor fijado y un servidor local, la cola guardó `001 Inicio.mp4` y `002 Final.mp4` en la carpeta con sufijo « (2) ». FFprobe confirmó H.264 y AAC con duraciones de 2,13 y 2,20 s. El archivo que ocupaba la carpeta anterior mantuvo sus bytes. El segundo enlace, que carecía de capítulos, guardó el MP4 completo. La cola reabrió con ambos trabajos. Registros `spikes/evidence/m4-chapters-queue-live-20261123.log` y `spikes/evidence/m4-chapters-queue-media-20261123.json`.

En el navegador con la interfaz real y datos de inspección simulados, el selector mantuvo el foco y desactivó los subtítulos al elegir la división. Pasaron 1.392 × 982 y 696 × 490 con colores forzados en la ventana estrecha. En WebView2, Historial mostró los dos nombres y el botón abrió la carpeta exacta en el Explorador. La huella de la cola se conservó. Registros `spikes/evidence/m5-chapter-dom-20261123.log` y `spikes/evidence/m5-chapter-history-window-20261123.json`.

La repetición con dos, uno y ningún capítulo confirmó que los dos últimos casos conservan el vídeo completo y el aviso. El historial portable conserva la elección de dividir y omite las rutas locales. Después de reabrir con un destino relativo, la prueba del botón abrió únicamente la carpeta registrada y rechazó su sustituta. Pasaron 696 comprobaciones ordinarias, formato, Clippy e inspección PE. Registros `spikes/evidence/m4-m6-chapters-all-cases-live-20261123.log` y `spikes/evidence/quietdlp-chapters-phone-final-20261123.log`.

## SRT separados en la ventana de Windows

El 24 de noviembre, en la compilación `94b3c6de…856690`, seleccioné «Archivos SRT separados» y marqué inglés y español con Mayús y flecha abajo. Historial mostró una descarga terminada y los dos idiomas solicitados. El vídeo y los dos SRT se guardaron con el nombre base `Prueba SRT [first-1] (2)`. El archivo que ocupaba `Prueba SRT [first-1].en.srt` conservó sus bytes. Comprobé el texto y el intervalo en ambos SRT y la coincidencia del SHA-256 del vídeo con la fuente.

Al reabrir con otro enlace de prueba, la inspección recuperó el formato SRT e inglés y español ya seleccionados. El servidor recibió solo la petición a la segunda página durante esa apertura y la cola conservó sus bytes. Se usaron una carpeta aislada y un servidor local con contenido sintético. Registro `spikes/evidence/m4-srt-native-window-20261124.json`.
