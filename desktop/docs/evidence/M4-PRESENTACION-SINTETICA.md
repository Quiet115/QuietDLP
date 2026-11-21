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
