# M4 · Ensayo de presentación con fotos y audio

20 de noviembre de 2026. Generé dos imágenes de proporciones distintas y un tono de 0,75 s. Un ejecutable de ensayo llamó a `slideshow_command` y usó FFmpeg y FFprobe con los SHA-256 fijados en el proyecto. El ensayo trabajó en una carpeta de datos sintéticos.

La presentación de dos imágenes duró 4 s y la de una sola imagen, 2 s. Cada archivo contenía vídeo H.264 de 320 × 180 en YUV420P y audio AAC. Las muestras del centro fueron roja al inicio y azul después de la transición. El borde de la segunda imagen era negro. La pista siguió después de los 0,75 s de la fuente y, con el fundido activado, una muestra de 0,10 s bajó de −21,1 dB al principio a −45,4 dB al final.

El ensayo usa el generador de argumentos del núcleo con el motor real. Quedan la selección de fotos y audio, la integración con la cola, la publicación de la salida y los casos de cancelación o reapertura. Evidencias `spikes/evidence/m4-slideshow-render-20261120.log`, `spikes/evidence/m4-slideshow-output-20261120.json` y `spikes/evidence/m4-slideshow-fade-20261120.log`.
