# M7 · Pausas, reanudaciones y recuperación de la cola

El 21 de noviembre de 2026 ejecuté el motor de cola de Windows con seis trabajos sintéticos y una semilla fija. La secuencia generó 48 combinaciones de trabajo y operación. La cola se ejercitó con 7 pausas, 12 cancelaciones y 16 reanudaciones válidas. Después de cada tanda, cerró sin trabajos activos y conservó al reabrir los seis identificadores, su estado y el archivo preexistente.

Al recuperar la conexión, reanudé dos trabajos. La cola guardó dos salidas con sufijos distintos, comprobó ambas huellas contra sus respectivos registros y mantuvo los bytes del archivo que ya ocupaba el nombre inicial. Los otros trabajos quedaron en el estado registrado. El motor de medios fue un ejecutable de prueba y las entradas fueron sintéticas. Registro local `m7-seeded-queue-20261121.log`.

La prueba del modelo de interfaz generó 120 eventos, omitió 24 y reenvió eventos atrasados. Ante un salto, se comprobó que la vista conservaba las filas hasta recibir el estado actualizado. Después, Cola e Historial mostraron los identificadores esperados sin repeticiones. Pasaron las 44 pruebas del archivo de interfaz. Registro local `m7-seeded-queue-view-20261121.log`.

`tools/check.ps1` pasó 390 pruebas Rust de núcleo y motor y 159 de interfaz y herramientas. Pasaron también formato, Clippy y sintaxis de JavaScript. Registro local `m7-seeded-queue-check-20261121.log`.

## Transferencias activas en la ventana

En una copia aislada de QuietDLP reanudé un grupo de cinco vídeos sintéticos servido en bucle invertido. Tras observar las cinco transferencias a la vez, cancelé la primera y pausé las otras cuatro. La cola guardó los cuatro parciales de entre 122.339 y 122.350 bytes. Reanudé solo los miembros en pausa y cerré Detalles con Escape mientras descargaban.

El servidor recibió cuatro solicitudes de reanudación desde sus respectivos parciales. El historial mostró el primer trabajo cancelado y los otros cuatro terminados al 100 %. Los cuatro archivos conservaron el SHA-256 del vídeo de ensayo y su identidad individual. Se conservaron el archivo preexistente y la tarea de control fuera del grupo. QuietDLP salió con código cero y al comprobar el cierre ya no seguía activo ninguno de los 19 procesos capturados durante la descarga, incluidos los ocho del motor.

Esta secuencia en ventana se ejecutó manualmente. Queda automatizar las acciones al azar sobre la ventana, además de la prueba reproducible que ya cubre la cola y su modelo de interfaz. Registros locales `m7-queue-sequence-window-20261121.json`, `m7-queue-sequence-window-midway-20261121.json` y `m7-queue-sequence-window-summary-20261121.json`.

## Ruta de destino de 310 caracteres

El 22 de noviembre, la cola descargó con yt-dlp 2026.10.26 un vídeo sintético de 5.735.106 bytes servido en bucle invertido. Con un directorio interno corto, guardó el archivo en una ruta de destino de 310 caracteres con Unicode y un emoji. Un archivo de ensayo ocupaba el nombre propuesto y conservó sus bytes. La nueva salida obtuvo otro nombre. Coincidieron el SHA-256 de la fuente, el de la salida y el registrado en el historial. La cola reabrió con el trabajo terminado. Pasó también el control con un destino de 103 caracteres.

Separé la ruta de destino del directorio interno porque, en el ensayo anterior, una ubicación interna larga no envió ninguna petición. Una prueba de lanzamiento con el mismo motor devolvió Windows 267 al usar un directorio de trabajo de 295 caracteres. El caso de la ruta final larga pasa. Sigue pendiente una raíz interna tan larga y repetir el recorrido de destino en una ventana instalada.

Registros `spikes/evidence/m7-real-queue-long-path-20261122.json`, `spikes/evidence/m7-real-queue-short-control-20261122.json` y `spikes/evidence/m7-engine-working-directory-20261122.log`.

## Conversión de AIFF a FLAC

El 22 de noviembre, la cola convirtió un tono sintético AIFF de dos segundos a FLAC con los motores fijados. FFprobe confirmó dos canales a 48 kHz con 24 bits de precisión. El SHA-256 de las muestras PCM decodificadas coincide entre los dos archivos. El original conservó su huella, la salida quedó registrada con identidad y el trabajo reapareció terminado. Se usó el ejecutable de prueba de la cola. Queda el recorrido de ese formato desde el selector de la aplicación instalada. Registros `spikes/evidence/m7-aiff-flac-queue-supported-target-20261122.log` y `spikes/evidence/m7-aiff-flac-queue-20261122.json`.

## Ruta de trabajo interna extensa

El motor devolvía Windows 267 con el directorio interno largo. En este volumen NTFS Windows ofreció un alias corto. QuietDLP lo usa para el proceso solo cuando el destino resuelve a la misma carpeta. El registro y la limpieza conservan las rutas propias originales. Si el directorio interno excede el límite y Windows no ofrece un alias válido, la app indica qué impidió el arranque. Windows puede devolver la ruta larga si el volumen no ofrece alias. [Rutas cortas en Windows](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getshortpathnamew).

El motor fijado respondió con su versión y retiró el temporal. La prueba de la cola con una ruta interna de 279 caracteres guardó el vídeo sintético en 310 caracteres con Unicode, conservó el archivo que ocupaba el nombre y reabrió con la misma huella. La ruta interna no tuvo que trasladarse. Registros `spikes/evidence/m7-long-work-alias-red-20261122.log`, `spikes/evidence/m7-long-work-alias-green-20261122.log` y `spikes/evidence/m7-real-queue-long-internal-20261122.json`.
