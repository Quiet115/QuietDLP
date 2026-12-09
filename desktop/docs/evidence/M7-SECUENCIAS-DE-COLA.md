# M7 · Pausas, reanudaciones y recuperación de la cola

El 21 de noviembre de 2026 ejecuté el motor de cola de Windows con seis trabajos sintéticos y una semilla fija. La secuencia generó 48 combinaciones de trabajo y operación. La cola se ejercitó con 7 pausas, 12 cancelaciones y 16 reanudaciones válidas. Después de cada tanda, cerró sin trabajos activos y conservó al reabrir los seis identificadores, su estado y el archivo preexistente.

Al recuperar la conexión, reanudé dos trabajos. La cola guardó dos salidas con sufijos distintos, comprobó ambas huellas contra sus respectivos registros y mantuvo los bytes del archivo que ya ocupaba el nombre inicial. Los otros trabajos quedaron en el estado registrado. El motor de medios fue un ejecutable de prueba y las entradas fueron sintéticas. Registro local `m7-seeded-queue-20261121.log`.

La prueba del modelo de interfaz generó 120 eventos, omitió 24 y reenvió eventos atrasados. Ante un salto, se comprobó que la vista conservaba las filas hasta recibir el estado actualizado. Después, Cola e Historial mostraron los identificadores esperados sin repeticiones. Pasaron las 44 pruebas del archivo de interfaz. Registro local `m7-seeded-queue-view-20261121.log`.

`tools/check.ps1` pasó 390 pruebas Rust de núcleo y motor y 159 de interfaz y herramientas. Pasaron también formato, Clippy y sintaxis de JavaScript. Registro local `m7-seeded-queue-check-20261121.log`.

## Transferencias activas en la ventana

En una copia aislada de QuietDLP reanudé un grupo de cinco vídeos sintéticos servido en bucle invertido. Tras observar las cinco transferencias a la vez, cancelé la primera y pausé las otras cuatro. La cola guardó los cuatro parciales de entre 122.339 y 122.350 bytes. Reanudé solo los miembros en pausa y cerré Detalles con Escape mientras descargaban.

El servidor recibió cuatro solicitudes de reanudación desde sus respectivos parciales. El historial mostró el primer trabajo cancelado y los otros cuatro terminados al 100 %. Los cuatro archivos conservaron el SHA-256 del vídeo de ensayo y su identidad individual. Se conservaron el archivo preexistente y la tarea de control fuera del grupo. QuietDLP salió con código cero y al comprobar el cierre ya no seguía activo ninguno de los 19 procesos capturados durante la descarga, incluidos los ocho del motor.

Esta secuencia en ventana se ejecutó manualmente. Queda automatizar las acciones al azar sobre la ventana, además de la prueba reproducible que ya cubre la cola y su modelo de interfaz. Registros locales `m7-queue-sequence-window-20261121.json`, `m7-queue-sequence-window-midway-20261121.json` y `m7-queue-sequence-window-summary-20261121.json`.

## Secuencia automatizada en la ventana de Windows

28 de noviembre. La compilación `daa635e3…c0f1ad` ejecutó la semilla `192062` con un servidor de vídeo en bucle invertido y una carpeta nueva de prueba. Se pulsaron los controles de la ventana WebView2 y se usó el estado nativo para comprobar resultados. Hubo cinco transferencias simultáneas y 42 acciones, entre ellas 10 pausas, 19 reanudaciones, una cancelación, cinco aperturas de Detalles y siete cambios de sección.

Al cerrar, quedaron cuatro archivos parciales de entre 314.025 y 315.448 bytes. Al reabrir, las cuatro transferencias pidieron continuar desde sus posiciones guardadas. Historial mostró cuatro trabajos terminados y uno cancelado. Cada vídeo tuvo la huella de la fuente, un nombre distinto y su propia identidad de Windows. El archivo que ocupaba el nombre de salida conservó sus bytes, junto con la tarea de control pausada.

Las dos aperturas cerraron con código cero. La comprobación cotejó 53 procesos por identificador y hora de inicio, incluidos 26 del motor, y ninguno quedó activo. El servidor quedó sin transferencias abiertas y WebView2 no notificó excepciones. Los ensayos preliminares hicieron explícita la espera a la ventana y a los parciales escritos en disco. La compilación pasó 547 pruebas Rust y 189 de JavaScript y herramientas. Registros `spikes/evidence/m7-chaos-window-LCnvXw.json` y `spikes/evidence/quietdlp-m7-current-shell-20261128.log`. Guion local `spikes/work/m7-window-chaos-20261128.mjs`.

La semilla `502883` repitió el resultado con 41 acciones y cuatro parciales de 347.092 a 353.687 bytes. Las cuatro descargas se reanudaron y terminaron. Se preservaron los nombres, el archivo preexistente y la tarea de control. Los 53 procesos observados volvieron a terminar y la ventana cerró con código cero en ambas aperturas. Registro `spikes/evidence/m7-chaos-window-nBt9ms.json`.

### Interrupción de red y motor alterado

Con la semilla `703911`, el servidor local cortó una transferencia que ya tenía 350.746 bytes escritos y rechazó diez solicitudes de ese vídeo. La ventana mostró «Esperando para reintentar» y Detalles explicó el fallo de conexión. Otras descargas siguieron activas. Al devolver el servidor, QuietDLP reanudó automáticamente desde el byte 390.010. Las cuatro descargas terminaron después del cierre y reapertura posterior. Se verificaron las huellas, los nombres y la salida de los procesos. Registro `spikes/evidence/m7-chaos-window-vhURks.json`.

Una copia de la compilación con un `yt-dlp.exe` de ensayo que no coincidía con su huella rechazó la descarga. QuietDLP explicó el problema del motor. El servidor de prueba recibió cero solicitudes y la cola y las salidas quedaron vacías. La ventana cerró con código cero. Registro `spikes/evidence/m7-damaged-engine-window-20261128.log`.

### Archivo de 256 MiB

Un servidor local generó al vuelo un MP4 sintético de 268.435.456 bytes. QuietDLP guardó el archivo, registró su identidad y mostró la tarea terminada en Historial. El tamaño y las huellas SHA-256 del archivo, la fuente y el historial coincidieron. La copia cerró con código cero. Se retiró el vídeo de prueba después del cotejo. Se conservaron el registro de ensayo y el historial sintético. Registro `spikes/evidence/m7-large-file-window-20261128.log`.

### Falta de espacio en la ventana de Windows

28 de noviembre. Con permiso de Sebas, ejecuté `daa635e3…c0f1ad` con sus datos y salida en un disco virtual de 128 MiB. Al aceptar el enlace local de prueba, QuietDLP mostró «No hay suficiente espacio libre. Libera espacio y reintenta». El aviso correspondió a un volumen real con 120.737.792 bytes disponibles. El servidor recibió cero solicitudes, el enlace siguió disponible para reintentar y la cola quedó vacía. El archivo sintético preexistente conservó sus bytes. QuietDLP cerró con código cero. El disco se desmontó y el VHD se eliminó. Registros `spikes/evidence/m7-real-low-space-window-20261128.log` y `test-data/m7-low-space-60f725633d13/result.json`.

## Ruta de destino de 310 caracteres

El 22 de noviembre, la cola descargó con yt-dlp 2026.10.26 un vídeo sintético de 5.735.106 bytes servido en bucle invertido. Con un directorio interno corto, guardó el archivo en una ruta de destino de 310 caracteres con Unicode y un emoji. Un archivo de ensayo ocupaba el nombre propuesto y conservó sus bytes. La nueva salida obtuvo otro nombre. Coincidieron el SHA-256 de la fuente, el de la salida y el registrado en el historial. La cola reabrió con el trabajo terminado. Pasó también el control con un destino de 103 caracteres.

Separé la ruta de destino del directorio interno porque, en el ensayo anterior, una ubicación interna larga no envió ninguna petición. Una prueba de lanzamiento con el mismo motor devolvió Windows 267 al usar un directorio de trabajo de 295 caracteres. El caso de la ruta final larga pasa. Sigue pendiente una raíz interna tan larga y repetir el recorrido de destino en una ventana instalada.

Registros `spikes/evidence/m7-real-queue-long-path-20261122.json`, `spikes/evidence/m7-real-queue-short-control-20261122.json` y `spikes/evidence/m7-engine-working-directory-20261122.log`.

29 de noviembre. En la ventana `fc9b3a97…ff340` acepté una descarga sintética local con carpeta y plantilla de nombre que incluían Unicode. El archivo final midió 282 caracteres de ruta. Sus 117.320 bytes y la huella coinciden con la fuente y el registro de Historial. La ventana mostró el trabajo y cerró con código cero. Este recorrido completa la prueba en la ventana de desarrollo. Queda la candidata instalada. Registro `spikes/evidence/m7-native-long-path-20261129.log`.

## Conversión de AIFF a FLAC

El 22 de noviembre, la cola convirtió un tono sintético AIFF de dos segundos a FLAC con los motores fijados. FFprobe confirmó dos canales a 48 kHz con 24 bits de precisión. El SHA-256 de las muestras PCM decodificadas coincide entre los dos archivos. El original conservó su huella, la salida quedó registrada con identidad y el trabajo reapareció terminado. Se usó el ejecutable de prueba de la cola. Queda el recorrido de ese formato desde el selector de la aplicación instalada. Registros `spikes/evidence/m7-aiff-flac-queue-supported-target-20261122.log` y `spikes/evidence/m7-aiff-flac-queue-20261122.json`.

29 de noviembre. En la ventana `fc9b3a97…ff340` abrí el selector nativo y elegí un AIFF sintético de dos segundos. El formulario ofreció FLAC y la tarea apareció como «Terminada · 100 %». FFprobe confirmó FLAC estéreo de 24 bits a 48 kHz y 2,000 segundos. FFmpeg produjo la misma huella de las muestras PCM del original y de la salida. El original conservó su huella, la salida coincidió con el registro de la cola y la ventana cerró. Registro `spikes/evidence/m7-native-aiff-flac-20261129.json`.

9 de diciembre. Usé los motores de la instalación de ensayo `06727999…1a860` en el ejemplo `convert-queued`. La cola convirtió un AIFF sintético de dos segundos y reabrió el trabajo terminado al 100 %. FFprobe identificó FLAC mono a 48 kHz. Las 96.000 muestras PCM coincidieron byte por byte y el original conservó su huella. Retiré la instalación y comprobé que el historial y ambos archivos de ensayo seguían disponibles. El control visual de esta copia tampoco pudo abrir el selector. El selector nativo sigue acreditado por el ensayo del 29 de noviembre. Registro `spikes/evidence/m7-queue-conversion-installed-engines-20261209.json`.

## Ruta de trabajo interna extensa

El motor devolvía Windows 267 con el directorio interno largo. En este volumen NTFS Windows ofreció un alias corto. QuietDLP lo usa para el proceso solo cuando el destino resuelve a la misma carpeta. El registro y la limpieza conservan las rutas propias originales. Si el directorio interno excede el límite y Windows no ofrece un alias válido, la app indica qué impidió el arranque. Windows puede devolver la ruta larga si el volumen no ofrece alias. [Rutas cortas en Windows](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getshortpathnamew).

El motor fijado respondió con su versión y retiró el temporal. La prueba de la cola con una ruta interna de 279 caracteres guardó el vídeo sintético en 310 caracteres con Unicode, conservó el archivo que ocupaba el nombre y reabrió con la misma huella. La ruta interna no tuvo que trasladarse. Registros `spikes/evidence/m7-long-work-alias-red-20261122.log`, `spikes/evidence/m7-long-work-alias-green-20261122.log` y `spikes/evidence/m7-real-queue-long-internal-20261122.json`.
