# M4 · Ensayo de presentación con fotos y audio

20 de noviembre de 2026. Generé dos imágenes de proporciones distintas y un tono de 0,75 s. Un ejecutable de ensayo llamó a `slideshow_command` y usó FFmpeg y FFprobe con los SHA-256 fijados en el proyecto. El ensayo trabajó en una carpeta de datos sintéticos.

La presentación de dos imágenes duró 4 s y la de una sola imagen, 2 s. Cada archivo contenía vídeo H.264 de 320 × 180 en YUV420P y audio AAC. Las muestras del centro fueron roja al inicio y azul después de la transición. El borde de la segunda imagen era negro. La pista siguió después de los 0,75 s de la fuente y, con el fundido activado, una muestra de 0,10 s bajó de −21,1 dB al principio a −45,4 dB al final.

El ensayo usa el generador de argumentos del núcleo con el motor real. Quedan la selección de fotos y audio, la integración con la cola, la publicación de la salida y los casos de cancelación o reapertura. Evidencias `spikes/evidence/m4-slideshow-render-20261120.log`, `spikes/evidence/m4-slideshow-output-20261120.json` y `spikes/evidence/m4-slideshow-fade-20261120.log`.

## Procesamiento local y publicación

Pasé la presentación por el adaptador de procesamiento local de QuietDLP. El adaptador reutiliza los permisos de lectura de las selecciones nativas, comprueba la identidad del original antes de copiar y trabaja sobre copias privadas. Abre cada foto con detección de secuencias desactivada y limita los formatos y protocolos que usa el motor. Admite hasta 30 fotos y 256 MiB de entradas en total, con un máximo de 50 millones de píxeles por foto.

La prueba con FFmpeg y FFprobe verificados generó cuatro fotos, en PNG, JPEG, WebP y BMP, y un WAV de un segundo. La salida duró 12,000 s y contenía H.264 de 320 × 180 y AAC. Medí el color del centro de cada tramo y confirmé el orden rojo, azul, amarillo y verde. Los cinco originales conservaron sus bytes.

Bloqueé el registro de publicación y se conservó el único archivo que ya existía. Al reintentar, el vídeo se publicó con sufijo «(2)», con identidad fuerte, progreso final del 100 % y la carpeta de trabajo vacía. La regresión de una foto sustituida rechazó el permiso anterior antes de iniciar el motor. Registros `spikes/evidence/m4-slideshow-native-red-20261120.log` y `spikes/evidence/m4-slideshow-native-final-20261120.log`.

Pasaron 585 pruebas de la batería ordinaria, además del ensayo con los dos motores reales. Formato, Clippy, compilación en la carpeta de verificación e inspección PE correctos. SHA-256 del ejecutable `88384ee007d4cd910a2fb3c88fa7393809354664b0fdcbbf3ca2a3e7dbab4ada`. Quedan los selectores de Windows y la conexión de la presentación con la cola, su pausa y recuperación.

## Cola y selectores de Windows

QuietDLP guarda el número de fotos y la duración elegida para la música. Las rutas de entrada y los permisos de lectura viven en memoria. Si la aplicación se cierra durante una presentación, al reabrir pide elegir otra vez el mismo número de fotos y un archivo de música. Una prueba reabrió la cola con un directorio de datos independiente y comprobó que la selección anterior no daba acceso a los archivos. También confirmó que se rechazan una selección con otro número de fotos y un permiso de conversión. El ensayo real de la cola procesó cuatro fotos sin red, reabrió el historial y conservó un solo resultado con la misma huella.

En Windows abrí «Convertir un archivo» en modo Avanzado. Elegí blue.jpg y red.png en el selector de fotos y song.wav en el de música. Moví la foto roja antes de la azul y pulsé «Crear presentación». La cola y el historial mostraron «Terminada · 100 %». Quedó un único archivo de 117.320 bytes y 6,000 s, H.264/AAC de 320 × 180. Las muestras RGB del centro fueron [252, 0, 0] a los 0,6 s y [0, 0, 254] a los 3,6 s. Las tres entradas conservaron su SHA-256. El historial registró la identidad NTFS y el SHA-256 07ab1a8c6517ca45fc2ad4e25ff27cf96b5412f5a6890d1c6e634bc410c91395 de la salida. Cerré la copia de prueba con código 0.

Pasaron 589 pruebas ordinarias, con 385 del núcleo y el motor, 49 de la capa nativa, 134 de interfaz y 21 de herramientas. También pasaron el ensayo con FFmpeg y FFprobe reales, formato, Clippy, compilación e inspección PE. El manifiesto de Cargo sigue avisando que la dependencia del actualizador aún está sin usar. SHA-256 del ejecutable de verificación: 10fdfe87e520b18820e614a1188ca54556a7d00793e4dd691827973d67cefeb2.

Registros locales en spikes/evidence con prefijos m4-slideshow-app, m4-slideshow-native-order, m4-slideshow-queue y m4-slideshow-ui. Se verificó la selección de archivos locales. Queda entregar fotos y música directamente desde una galería y repetir el recorrido en la candidata instalada.

## Audio original ya guardado

22 de noviembre. Al preparar una presentación desde Historial, la cola busca una descarga de «Audio original» terminada para el enlace exacto de las fotos. Antes de conceder la lectura, verifica identidad, tamaño y huella del archivo. La selección solo vive en memoria. Si el audio falta, está oculto o cambió, se abre el selector nativo. La pantalla de revisión muestra cuándo se usa la canción original y permite elegir otro archivo conservando el orden de las fotos.

Una regresión de la cola rechazó un audio de otro enlace, una descarga convertida, una entrada oculta y un archivo modificado. La prueba de interfaz conservó el orden elegido al cambiar de canción. El ensayo con FFmpeg y FFprobe verificados tomó dos fotos y el WAV original del historial sintético. Produjo un MP4 H.264/AAC de 6,000 s y 117.320 bytes. Al volver a abrir, conservó los cuatro trabajos, las huellas de las entradas y la identidad de la salida. Registro `spikes/evidence/m4-gallery-original-audio-real-20261122.log`.

En la ventana aislada de Windows, en Avanzado y español, abrí una foto del historial y elegí «Crear vídeo con esta galería». Aparecieron las dos fotos en su orden y «Música original · song». Abrí y cancelé el selector alternativo. La revisión conservó la canción y pude llegar a «Crear presentación» con Tab y activarlo con Enter. Terminó al 100 %, publicó `red (video) (2).mp4` sin sobrescribir el anterior y conservó las tres entradas. El nuevo archivo coincidió con la huella del primer ensayo. QuietDLP cerró con código 0 y guardó cinco filas completas.

La batería general de esta parte pasó 653 comprobaciones ordinarias. Formato, Clippy e inspección PE correctos. SHA-256 del ejecutable `b7c59a4546b9a4619e64a2834b2f40ca40d00e908f4b92578a765ecd99be6f7b`.

## Fotos y audio desde un mismo enlace

La vista previa de una galería ofrece incluir el audio original en Avanzado. La cola guarda las fotos y la solicitud de audio en un grupo. El motor de audio usa el enlace original y el mismo proxy de la selección. La prueba sin conexión guardó las dos entradas y las recuperó en orden, rechazó la opción de audio para una vista de perfil y conservó el límite de 1.000 trabajos por grupo.

En la prueba explícita de bucle invertido, los motores fijados descargaron una foto idéntica a su fuente y un WAV de una página sintética. La presentación reutilizó ambos y conservó la salida al reabrir. En otra página sin pista, se guardó una segunda foto idéntica y el trabajo de audio terminó con el error de fuente incompatible. La foto siguió disponible para crear un vídeo con música local. El primer intento, dentro del entorno restringido, no pudo conectar con el servidor local. La repetición aprobada pasó en 8,99 s. Registro `spikes/evidence/m4-gallery-download-audio-loopback-20261122.log`.

El ensayo usó una lista de fotos sintética y el descargador de audio real. Quedan una publicación remota compatible, el nuevo control en la ventana y el recorrido en la candidata instalada.

### Galería pública sin audio en Windows

23 de noviembre. En Avanzado abrí una colección pública de pinturas de Albert Bierstadt. Seleccioné una foto y marqué «Incluir audio original si está disponible». La acción anunció una foto y una solicitud de audio. Historial conservó un JPEG de 5.874.628 bytes con SHA-256 `c622e8a35103718b55792b356c4379b778b504042b9be8c806c7fc6406d1b913`. La solicitud de audio del mismo grupo quedó fallida con «Este enlace no es compatible» y sin otro archivo. Registro `spikes/evidence/m4-gallery-audio-control-window-20261123.json`.

La regresión verificó el error anterior y el aviso corregido. Si la fuente no ofrece un medio compatible, Detalles explica que no se pudo guardar el audio original y permite recurrir a un archivo local para la presentación. Una descarga manual conserva su diagnóstico y un fallo de red mantiene su aviso. La prueba con los motores fijados volvió a completar la descarga sintética con audio y conservó la foto al fallar el audio de otra página. Registros `spikes/evidence/m4-gallery-audio-failure-red-20261123.log` y `spikes/evidence/m4-gallery-download-audio-loopback-20261123.log`.

Con el ejecutable `79b7b111…ea0b01` reanudé en Historial solo el audio y confirmé el nuevo aviso en WebView2. Escape devolvió el foco a Detalles. Desde la foto abrí «Crear vídeo con esta galería», elegí una pista WAV sintética en el selector nativo y completé la presentación. FFprobe comprobó H.264 y AAC a 1.866 × 1.080 durante 3,000 s. Las dos entradas conservaron sus huellas. El MP4 de 400.591 bytes quedó terminado en la cola. Registro `spikes/evidence/m4-gallery-audio-fallback-window-20261123.json`. Quedan el ensayo en la candidata instalada y el caso con audio de una publicación pública compatible.

### Verificar la restauración antes de usar un medio

Dos regresiones reprodujeron que una presentación podía tomar una foto o una pista todavía marcada por la Papelera si el archivo ya estaba en su ruta. La cola exige completar «Comprobar restauración» antes de conceder acceso. Una foto pendiente impide preparar la galería completa. Una pista en revisión deja disponible el selector de música local. Las pruebas conservaron el orden de las fotos verificadas y volvieron a rechazar archivos cambiados. Registros `spikes/evidence/m4-gallery-recycle-admission-red-20261123.log` y `spikes/evidence/quietdlp-recovery-and-gallery-20261123.log`.

El ensayo con los motores fijados volvió a completar la galería y su audio original disponibles en un servidor sintético. Registro `spikes/evidence/m4-gallery-verified-inputs-loopback-20261123.log`.
