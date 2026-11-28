# M7 · Paridad de funciones con Android

24 de noviembre de 2026. La matriz registra 22 funciones obligatorias de Android que aplican a Windows. Diez están verificadas, 10 tienen implementación parcial y dos siguen pendientes de incorporar a la aplicación. Las dos funciones de Android que no aplican y los ocho requisitos de escritorio o del estándar común se revisan fuera de este cálculo.

La puntuación de la matriz es **68,18 de 100**. Se da un punto a una función completada, medio a una parcial y cero a una ausente. Las 22 tienen la misma prioridad. Las verificaciones más recientes cubren calidad y formatos, nombres y etiquetas de música y portadas. [Calidad y formatos](M3-M5-AUDIO.md#selector-en-windows) · [Archivos de prueba](M4-M5-MUSICA-PORTADA.md#álbum-en-siete-opciones-de-audio-y-portada-con-subtítulos-mkv) · [Ventana de Windows](M6-PREFERENCIAS-MUSICA.md#portada-y-etiquetas-en-la-ventana-de-windows).

El cálculo anterior daba 5 verificadas, 15 parciales y 2 sin incorporar. Los recorridos de cinco descargas y del control de audio quedan en sus filas con el alcance que se probó. Registro anterior `spikes/evidence/m7-parity-check-20261124.json`.

El nuevo recuento leyó la matriz después de verificar A03 y A07. Registro `spikes/evidence/m7-parity-srt-site-rules-20261124.json`.

El recuento de diez funciones verificadas añadió A02, A09 y A11. A16 conserva su estado parcial tras probar las plantillas en Windows. Registro `spikes/evidence/m7-parity-audio-cover-20261124.json`.

La búsqueda de Ajustes pasa a verificada. En Windows, Enter abrió el ajuste buscado en inglés y español. En el release de la bandeja, el foco permaneció visible al guardar el interruptor encontrado. [Búsqueda y teclado](M5-TEXTO-Y-ZOOM.md).

El instalador por usuario pasa a verificado en las funciones propias de Windows. M2 comprobó instalación, arranque, descarga y retirada conservando 12 archivos. El ciclo con actualización de la candidata pertenece al hito M9 y permanece abierto. [Instalación](M2-INSTALACION-REAL.md).

| Función pendiente | Trabajo que falta |
| --- | --- |
| Crear vídeo | La ventana solicita el audio original, conserva la foto si falla y puede crear la presentación con música local. Los motores fijados también guardaron y reutilizaron el audio original de una galería sintética. Queda una publicación pública compatible. |
| Claves de sitios | Acordar y probar el ámbito de entrega de credenciales con datos sintéticos. |
| Fuente oficial | Mostrar la huella pública de la firma cuando exista una versión firmada para distribución. |

Quedan el recorrido completo de ventanas, la prueba bajo carga y los criterios de accesibilidad de M7. La comparación por capturas queda fuera de este cálculo.

La prueba de conversión con FFmpeg usó un vídeo H.264 con audio AAC generado para el ensayo. La cola conservó el flujo de vídeo byte por byte al pasarlo a MKV. También creó un MP3 con una única pista de audio. Se cotejaron el original, los dos archivos creados y sus huellas después de reabrir. El conversor de la ventana quedó pendiente al detectarse actividad del usuario en primer plano. Registro `spikes/evidence/m7-real-conversion-20261121.log`.

En la prueba posterior con ventana elegí un MP4 sintético en el selector nativo y añadí ambas conversiones con el teclado. El MKV conservó los flujos de vídeo H.264 y audio AAC byte por byte. El selector a MP3 mostró el aviso de pérdida y FFprobe confirmó una pista MP3 a 192 kb/s. Historial mostró ambas tareas terminadas tras reabrir. Se verificaron sus huellas y la del original. A12 cumple su criterio. Registro `spikes/evidence/m7-conversion-window-20261121.json`.

El envío desde el teléfono se sigue en la fila W32. Windows recibió un enlace firmado de un cliente simulado, pidió aprobación y descargó el vídeo sintético. Se comprobó el aviso fuera de Ajustes y el recorrido de teclado en español al 200 %. Claude repitió los recorridos de envío con un Samsung mediante un túnel de depuración. Queda la conexión directa por red local. [Teléfono físico](M7-ENLACE-TEL-WINDOWS.md#teléfono-físico-por-la-conexión-de-depuración).
