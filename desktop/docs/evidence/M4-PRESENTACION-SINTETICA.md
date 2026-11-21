# M4 · Ensayo de presentación con fotos y audio

20 de noviembre de 2026. Generé dos imágenes de proporciones distintas y un tono de 0,75 s. Un ejecutable de ensayo llamó a `slideshow_command` y usó FFmpeg y FFprobe con los SHA-256 fijados en el proyecto. El ensayo trabajó en una carpeta de datos sintéticos.

La presentación de dos imágenes duró 4 s y la de una sola imagen, 2 s. Cada archivo contenía vídeo H.264 de 320 × 180 en YUV420P y audio AAC. Las muestras del centro fueron roja al inicio y azul después de la transición. El borde de la segunda imagen era negro. La pista siguió después de los 0,75 s de la fuente y, con el fundido activado, una muestra de 0,10 s bajó de −21,1 dB al principio a −45,4 dB al final.

El ensayo usa el generador de argumentos del núcleo con el motor real. Quedan la selección de fotos y audio, la integración con la cola, la publicación de la salida y los casos de cancelación o reapertura. Evidencias `spikes/evidence/m4-slideshow-render-20261120.log`, `spikes/evidence/m4-slideshow-output-20261120.json` y `spikes/evidence/m4-slideshow-fade-20261120.log`.

## Procesamiento local y publicación

Pasé la presentación por el adaptador de procesamiento local de QuietDLP. El adaptador reutiliza los permisos de lectura de las selecciones nativas, comprueba la identidad del original antes de copiar y trabaja sobre copias privadas. Abre cada foto con detección de secuencias desactivada y limita los formatos y protocolos que usa el motor. Admite hasta 30 fotos y 256 MiB de entradas en total, con un máximo de 50 millones de píxeles por foto.

La prueba con FFmpeg y FFprobe verificados generó cuatro fotos, en PNG, JPEG, WebP y BMP, y un WAV de un segundo. La salida duró 12,000 s y contenía H.264 de 320 × 180 y AAC. Medí el color del centro de cada tramo y confirmé el orden rojo, azul, amarillo y verde. Los cinco originales conservaron sus bytes.

Bloqueé el registro de publicación y se conservó el único archivo que ya existía. Al reintentar, el vídeo se publicó con sufijo «(2)», con identidad fuerte, progreso final del 100 % y la carpeta de trabajo vacía. La regresión de una foto sustituida rechazó el permiso anterior antes de iniciar el motor. Registros `spikes/evidence/m4-slideshow-native-red-20261120.log` y `spikes/evidence/m4-slideshow-native-final-20261120.log`.

Pasaron 585 pruebas de la batería ordinaria, además del ensayo con los dos motores reales. Formato, Clippy, compilación en la carpeta de verificación e inspección PE correctos. SHA-256 del ejecutable `88384ee007d4cd910a2fb3c88fa7393809354664b0fdcbbf3ca2a3e7dbab4ada`. Quedan los selectores de Windows y la conexión de la presentación con la cola, su pausa y recuperación.
