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

28 de noviembre. La matriz sigue en 10 de 22 funciones verificadas, 10 parciales y dos pendientes. A06 suma el recorrido automatizado de cinco descargas simultáneas con pausa, cancelación, recuperación y colisión de nombre. En Simple y Avanzado, el motor real descargó solo dos de tres elementos seleccionados en la ventana. Quedan las listas con condiciones especiales de sesión o galería. A14 suma la elección entre seguir vídeos, fotos o ambos, comprobada por Claude en desarrollo. La revisión con fallo parcial conserva las novedades y el aviso en una escritura en las dos variantes de ensayo. Quedan resolver de nuevo una foto pendiente al descargarla y el recorrido mixto con los motores de distribución. [Estabilidad en Windows](M7-SECUENCIAS-DE-COLA.md#secuencia-automatizada-en-la-ventana-de-windows) · [Selección de listas](M4-M5-LISTAS.md#selección-parcial-en-la-ventana-de-windows) · [Seguidos](M4-SEGUIDOS-FOTOS.md#conservar-novedades-cuando-falla-un-motor).

## Criterios abiertos de la matriz

28 de noviembre. A08 queda verificada tras mostrar dos fotogramas HTTPS en la ventana con sus tiempos y foco de teclado. La matriz suma **11 de 22 funciones verificadas**, nueve parciales y dos pendientes, para **70,45 de 100**. [Recorte y fotogramas](M4-M5-RECORTE.md#recorte-completo-en-windows).

29 de noviembre. A16 queda verificada con un capítulo de créditos del servicio público en el archivo descargado desde la ventana. La matriz está en **12 de 22 funciones verificadas**, ocho parciales y dos pendientes, para **72,73 de 100**. [Capítulo de créditos](M4-M6-SPONSORBLOCK.md).

29 de noviembre. A06 queda verificada tras seleccionar con el teclado y guardar dos de tres imágenes públicas en un grupo. La matriz suma **13 de 22 funciones verificadas**, siete parciales y dos pendientes, para **75 de 100**. [Listas y galería](M4-M5-LISTAS.md#selección-parcial-en-la-ventana-de-windows).

| Fila | Comprobación que falta |
| --- | --- |
| A01 · Compartir y listo | Pegar y arrastrar un enlace desde otra aplicación. Activar `quietdlp://` desde el registro de la candidata instalada, en M9. |
| A13 · Crear vídeo | Obtener las fotos y el audio original de una publicación pública compatible, con licencia adecuada para la prueba. |
| A14 · Seguidos | Pasaron la renovación de la URL, el registro de la retirada y la reapertura con fotos sintéticas. La ventana comprobó el aviso y las seis páginas de 501 fotos pendientes. También probó los dos resultados parciales con fuentes públicas y los motores fijados. Quedan una fuente que ofrezca ambos formatos y los vídeos que solo enumera el motor de galerías. [Seguidos](M4-SEGUIDOS-FOTOS.md#501-fotos-en-la-ventana-nativa). |
| A15 · Claves de sitios | Acordar el alcance de entrega y comprobarlo con una clave sintética. |
| A17 · Sesiones | La importación de 0.1 se limita al almacén cifrado. Queda por definir el alcance de la ventana de inicio de sesión. |
| A18 · Historial | La Papelera de Windows recibió el vídeo sintético autorizado desde la ventana y conservó el historial. Faltan la copia de ruta con el portapapeles real y las rutas remotas. [Papelera](../M5-CIERRE.md). |
| A20 · Actualizaciones | Verificar la actualización instalada con la clave pública de distribución y una publicación válida. Claude asignó este último recorrido a publicación. |
| A23 · Apariencia | Pasaron Aquatic, la escala real del 175 % y el foco con Narrator activo. Quedan el cambio de tema claro u oscuro de Windows, la comprobación del audio de Narrator y la escala real al 200 %. |
| A24 · Fuente oficial | Mostrar y verificar la huella de la firma de la distribución cuando exista la publicación. |

El criterio de M7 sigue siendo el 100 % de las funciones obligatorias del alcance. 4 de diciembre: Sebas decidió dejar A20 (actualización instalada de la app) y A24 (huella de la firma) fuera del cierre de M7. Dependen de la clave pública y de una publicación, que llegan después de M9, y se comprueban al publicar. Lo demás de A20 (motores y preferencia) sigue contando en M7. W32 queda pendiente hasta comprobar la comunicación directa entre el teléfono y el PC en una red autorizada. El Samsung ya pasó por el túnel de depuración.

Con ese alcance quedan 21 funciones en el cálculo de M7. Se verificaron 14, incluida la parte de A20 que pertenece al hito. Seis tienen cobertura parcial y A15 espera integración. Aplicando la misma ponderación de medio punto a las parciales, la puntuación es **80,95 de 100**. La matriz mantiene A20 parcial para distribución y registra A24 como aplazada a publicación. [Matriz](../../replica/features.csv).

## Pruebas de aceptación de M7

| Caso | Cómo se comprueba | Resultado |
| --- | --- | --- |
| Descarga grande | Guardar un vídeo de 256 MiB y cotejar tamaño, huella e historial. | Pasó en ventana. [Descarga](M7-SECUENCIAS-DE-COLA.md#archivo-de-256-mib). |
| Formato poco común | Convertir AIFF a FLAC y comparar el audio decodificado. | Pasó desde el selector nativo de la ventana y conservó cada muestra PCM. Queda la candidata instalada. [Conversión](M7-SECUENCIAS-DE-COLA.md#conversión-de-aiff-a-flac). |
| Espacio insuficiente | Añadir un enlace local con 120.737.792 bytes libres. Comprobar el aviso, el historial y el archivo previo. | Pasó en ventana con un volumen virtual real. [Disco de prueba](M7-SECUENCIAS-DE-COLA.md#falta-de-espacio-en-la-ventana-de-windows). |
| Cancelación, colisión y reapertura | Alternar acciones en cinco descargas con tres semillas, reabrir y cotejar los parciales, las salidas y el árbol de procesos. | Pasó en ventana. [Ensayos de estabilidad](M7-SECUENCIAS-DE-COLA.md#secuencia-automatizada-en-la-ventana-de-windows). |
| Ruta larga | Guardar en un destino de más de 260 caracteres y comprobar archivo e historial. | Pasó con una ruta de 310 caracteres en el motor y otra de 282 desde la ventana. Queda la candidata instalada. [Ruta larga](M7-SECUENCIAS-DE-COLA.md#ruta-de-destino-de-310-caracteres). |
| Red interrumpida | Interrumpir una transferencia local y restaurar el servidor tras el aviso. | Pasó en ventana. La tarea retomó el parcial automáticamente. [Red](M7-SECUENCIAS-DE-COLA.md#interrupción-de-red-y-motor-alterado). |
| Motor alterado | Intentar descargar con un ejecutable sintético que no coincide con la huella esperada. | Pasó en ventana. Cero peticiones y cero tareas. [Motor](M7-SECUENCIAS-DE-COLA.md#interrupción-de-red-y-motor-alterado). |
| Accesibilidad | Recorrer los controles con teclado, lector de pantalla, contraste y escala de Windows al 200 %. | Pasaron el contraste real, la escala real al 175 %, la emulada al 200 % y el foco con Narrator. Quedan el audio de Narrator y una pantalla con 200 % de escala real. [Accesibilidad](M5-TEXTO-Y-ZOOM.md#narrator-y-escala-real-del-175-). |
| Rendimiento | Medir el arranque, CPU y memoria con historial vacío y de 5.000 filas, y verificar cinco descargas activas. | La compilación del 29 de noviembre usó 177,51 MiB con 5.000 entradas en el equipo de trabajo. Queda repetir en Windows limpio. [Mediciones](M7-LECTURA-HISTORIAL-GRANDE.md#medición-de-la-compilación-del-29-de-noviembre). |
