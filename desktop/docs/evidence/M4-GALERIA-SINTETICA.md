# M4 · Ensayo del motor de galerías

20 de noviembre de 2026. Verifiqué el SHA-256 de gallery-dl 1.32.20 y lo ejecuté en una carpeta aislada con la configuración predeterminada externa desactivada y sin pedir credenciales. El motor consultó una página de prueba a través de un servidor en 127.0.0.1. La página contenía tres imágenes generadas y una referencia repetida. El servidor solo atendió al dominio sintético del ensayo. [Opciones del motor](https://github.com/mikf/gallery-dl/blob/master/docs/options.md).

La consulta JSON enumeró las tres imágenes una sola vez y en el orden esperado. Recibió el HTML sin solicitar las imágenes. Una segunda ejecución con el rango 1–2 guardó el PNG y el JPEG en la carpeta aislada. Ambos conservan el SHA-256 de su fuente. El servidor no recibió ninguna petición por el WebP, y el archivo de control que ya existía quedó intacto.

El ensayo ejecutó el motor fijado directamente. La app aún debe validar los resultados de la consulta, conectar el proceso a la cola y registrar la publicación individual de los archivos. Quedan las fotos de perfil, las galerías remotas, las sesiones, la cancelación y la presentación desde una galería. Registros locales en spikes/work/m4-gallery-local-20261120.mjs y spikes/evidence/m4-gallery-local-20261120.json.

## Vista previa desde QuietDLP

En Avanzado, «Buscar fotos en este enlace» consulta el enlace actual con el binario incluido. Usa el ejecutor de procesos y el límite de tiempo de la inspección. La consulta conserva el orden del motor, descarta las repeticiones y los resultados que no sean fotos, examina hasta 100 entradas y da aviso si alcanzó el límite. La interfaz recibe el recuento y hasta cinco nombres para revisar. Las direcciones de cada foto quedan fuera de la respuesta a la ventana. La consulta no conecta sesiones ni claves.

La prueba roja comprobó que faltaba el analizador. Las dos pruebas de análisis verificaron datos dañados, repetidos, archivos de audio, direcciones con credenciales, nombres de presentación y el límite, incluso cuando las primeras 100 entradas no contienen fotos. La prueba explícita abrió el ejecutable fijado, ejecutó la vista previa sobre una URL de imagen en bucle invertido y obtuvo una entrada. El socket de la prueba no recibió conexión y la carpeta temporal no dejó limpieza pendiente. Registro local m4-gallery-preview-real-20261120.log.

En la ventana de Windows, abrí Avanzado y usé un enlace sintético de bucle invertido. Escape canceló el aviso y dejó el resultado vacío. Al repetir y permitir la consulta, apareció «1 foto encontrada» y el nombre synthetic.png. Al editar el enlace desapareció la vista previa anterior. No se creó archivo de cola ni se descargó ningún archivo. Los ajustes conservaron su SHA-256 y QuietDLP cerró con código cero.

Pasaron 594 pruebas ordinarias, la prueba explícita con el motor real, formato, Clippy, compilación y la inspección PE. SHA-256 del ejecutable eea092343671ac12d17ef6c182550f42bf67d1e7cd1cbb61e3ffd03a4ec948a4. Registros m4-gallery-preview-check-20261120.log, m4-gallery-preview-ui-20261120.json y m4-gallery-preview-pe-20261120.json. Queda descargar desde la selección y publicar cada archivo desde la cola. La vista previa no valida los bytes de las fotos anunciadas.

## Descarga de las fotos elegidas · 21 de noviembre

Avanzado permite elegir cuántas fotos guardar, empezando por la primera. La ventana recibe un identificador temporal de la selección. La cola registra juntos los trabajos y descarga cada foto por separado. La transferencia comprueba el tamaño de hasta 32 MiB y la firma inicial del formato antes de publicar. La publicación calcula la huella, registra el diario y evita sobrescribir archivos. Los trabajos en pausa vuelven a solicitar la foto completa. Los enlaces de cada foto quedan en los trabajos pendientes o reintentables y se retiran al confirmar la publicación. La ventana recibe el enlace de la galería y los nombres, y puede mostrar los errores de cada trabajo.

La prueba de cola enumeró cuatro resultados y admitió los tres primeros. Guardó dos respuestas de prueba con huellas intactas, rechazó la respuesta HTML y conservó el archivo con el que coincidía el nombre. El servidor recibió tres peticiones. Reabrir la cola conservó los tres estados y las respuestas a la interfaz excluyeron las direcciones de las fotos. También pasó la prueba de vista previa con el motor fijado.

En la ventana de Windows, la vista previa mostró una foto sin pedir sus bytes. La descarga se reintentó tras sustituir el primer servidor local, que no respondió en el entorno de ejecución. El servidor de sustitución recibió una petición y el historial mostró «Terminada · 100 %». El PNG guardado tiene 627 bytes y SHA-256 `3e64eda58529aff10d628175793ba4a8611bb929e81c7bfe868ee427630f2c75`, igual al original. La recompilación situó «Descargar foto» antes de los nombres de ejemplo y se comprobó que el botón quedaba visible al recibir la vista previa. El historial volvió a mostrar la foto al reabrir.

Pasaron 596 pruebas ordinarias, formato, Clippy, compilación de Windows e inspección PE. SHA-256 de la compilación final `7c8336c690796c964e9059d857c537d45066aa058a9dec4f0dffea22b2ae465b`. Registros locales `m4-gallery-queue-real-20261121.log`, `m4-gallery-download-ui-20261121.json` y `m4-gallery-download-final-20261121.log`.

Quedan probar galerías remotas y ampliar la selección y la compatibilidad con redirecciones, sesiones, fotos de perfil y presentación desde una galería. La detección inicial se limita a 100 resultados y la comprobación del archivo se basa en su cabecera.

## Fotos desde el formulario principal

El selector de tipo de contenido ofrece «Fotos» en Simple y Avanzado. Al elegirlo, el formulario muestra «Buscar fotos» y usa la misma selección y cola que Avanzado. Tras aceptar la descarga, la ventana retira el enlace procesado de los recibidos. El cambio mantiene pendiente la detección automática de fotos al enviar un enlace como vídeo.

En la ventana Windows de prueba, abrí el selector, elegí Fotos con Fin y Enter y comprobé que seguía en Simple. Verifiqué el aviso al consultar el enlace local, «1 foto encontrada» y el botón «Descargar foto». La tarea se añadió a la cola. El servidor de ese ensayo no recibió la solicitud desde la app y la cola mostró el aviso de reintento. Se había comprobado la transferencia de la misma imagen en Avanzado. Queda probar la descarga completa al entrar por Simple.

Una regresión comprobó que Historial rechazaba BMP aunque la descarga de galerías admite ese formato. La comprobación de extensión usa ahora la misma lista para descargar y abrir fotos registradas. La prueba con un abridor simulado confirmó que recibe la ruta verificada de la salida. Registros locales `m4-photo-history-output-red-20261121.log` y `m4-photo-history-output-green-20261121.log`.

En el ejecutable `8735e480…b86e97e2` repetí el flujo Simple con el servidor de la foto y la ventana lanzados desde el mismo ensayo. La vista previa mostró una foto. Al aceptar, el cuadro de enlace quedó vacío, la entrada recibida desapareció y el selector permaneció en Fotos. La descarga quedó esperando un reintento y el servidor registró cero peticiones. Una solicitud de diagnóstico al mismo destino devolvió el rechazo de Windows del acceso al socket. Cerré normalmente y la tarea quedó en pausa. Registro `spikes/evidence/m4-simple-photo-window-20261121-ye3278.json`.

El mismo recorrido pasó con el ejecutable `0461cec5…288db` y el servidor de bucle invertido en el mismo entorno de Windows. En Simple elegí Fotos con Fin y Enter, acepté el acceso al enlace local y descargué la foto de la vista previa. Historial mostró «Terminada · 100 %». El servidor recibió un `GET`, los 627 bytes guardados tienen la huella del PNG original y la ventana cerró con código cero. Registro `spikes/evidence/m4-simple-photo-window-20261121-ogp5eS.json`.

## Ofrecer fotos al leer un enlace sin vídeo

Cuando se pide leer los detalles de un vídeo, QuietDLP consulta el motor de galerías si el primero reconoce que falta vídeo o que el enlace queda fuera de su alcance. Si encuentra fotos, cambia el formulario a Fotos y muestra la selección. Descargar sigue siendo una acción del usuario. Al introducir otro enlace se recuperan las preferencias de vídeo o audio. La selección explícita de Fotos sigue disponible.

La regresión con dos ejecutables de prueba comprobó cinco casos. Un enlace dio una foto, un vídeo válido conservó sus datos, una galería vacía conservó el mensaje original y los fallos de sesión o red se devolvieron sin ofrecer fotos. Los motores de la prueba solo consumieron datos sintéticos. Pasaron 605 pruebas ordinarias, formato, Clippy, compilación e inspección PE. Queda probar la detección con una galería remota en la ventana. Registros `spikes/evidence/m4-photo-fallback-red-20261121.log`, `spikes/evidence/m4-photo-fallback-verified-20261121.log` y `spikes/evidence/m4-photo-fallback-check-20261121.log`.

## Crear un vídeo con una galería guardada

21 de noviembre. En Avanzado, Detalles de Historial ofrece «Crear vídeo con esta galería» cuando cada foto terminó y tiene un archivo registrado. Se elige la música en Windows y se revisa el orden antes de añadir el vídeo a la cola. La selección usa las reglas de la presentación local, de una a 30 fotos en PNG, JPEG, WebP o BMP. Rust verifica las huellas y la identidad de los archivos al abrir la selección y al tomar la copia para procesar. Si falla una verificación, la tarea conserva los originales y devuelve un aviso. La acción usa música local. Queda incorporar el audio de la publicación original.

La regresión nativa comprobó el orden con dos archivos, rechazó una galería incompleta y una foto modificada después de seleccionarla. Las pruebas de interfaz comprobaron la acción en Avanzado, el orden de revisión y la conservación de una selección previa al cancelar el selector. También pasó la prueba de FFmpeg para cuatro fotos y audio local, incluidos el orden de los fotogramas y la persistencia de la salida.

En una copia aislada de Windows, abrí los detalles de una foto descargada en el ensayo anterior. Elegí el WAV sintético en el selector, revisé la foto y creé la presentación con Tab y Enter. La cola mostró «Terminada · 100 %». FFprobe confirmó H.264 y AAC, 320 × 180 y 3 segundos. El MP4 de 59.730 bytes coincide con el SHA-256 registrado en Historial. La foto, el audio y la cola del ensayo de origen conservaron sus huellas. La ventana cerró con código cero. La compilación probada tiene SHA-256 `ffb07b22…41ec5b0`.

Registros `spikes/evidence/m4-gallery-slideshow-verified-20261121.log`, `spikes/evidence/m4-gallery-slideshow-final-release-20261121.log` y `spikes/evidence/m4-gallery-slideshow-window-20261121.json`.

## Galerías de hasta 1.000 archivos

21 de noviembre. QuietDLP revisa hasta 1.000 archivos de una galería, el límite de un grupo en la cola. Si el motor encuentra más, la vista previa dice cuántos archivos revisó. En selecciones grandes ofrece las primeras 100 fotos como cantidad inicial y permite elegir hasta el total que encontró.

El ensayo recibió 1.001 entradas de prueba, marcó la vista previa como limitada y conservó los nombres del principio. La cola rechazó pedir 1.001 fotos y guardó 1.000 en el orden original. Volvió a abrir el grupo con las 1.000 entradas y sin archivos de salida, con la red de prueba en estado desconectado. Queda repetir con una galería remota. Registro `spikes/evidence/m4-gallery-limit-check-20261121.log`.

Con el ejecutable `86ec0206…f203b`, repetí la descarga en Simple y conservé los 627 bytes de la foto local. La prueba con una colección pública mostró las tres fotos y admitió solo la primera al bajar la cantidad con el teclado. La transferencia devolvió `gallery_transfer_failed` y no publicó ningún archivo. La solicitud de diagnóstico que pedía solo las cabeceras se agotó a los diez segundos y no dio un código HTTP. La causa del fallo remoto queda abierta. Registros `spikes/evidence/m4-simple-photo-window-20261121-AehpAw.json` y `spikes/evidence/m4-public-gallery-20261121.json`. [Colección de dominio público](https://commons.wikimedia.org/wiki/Category:Featured_pictures_of_paintings_by_Albert_Bierstadt).

La comprobación HTTP responde con avisos distintos cuando el enlace de la foto redirige, el sitio deniega el acceso, la foto desapareció o el sitio recibe demasiadas solicitudes. La prueba local ejercitó el descargador y comprobó los códigos 302, 403, 404, 429 y 500. El caso 500 conserva el aviso general. Queda repetir el recorrido remoto para conocer su respuesta. Registros `spikes/evidence/m4-photo-http-errors-red-20261121.log` y `spikes/evidence/m4-photo-http-errors-green-20261121.log`.

La siguiente prueba local siguió uno y cinco saltos dentro del origen de la foto y conservó los bytes esperados. Detuvo el sexto salto y verificó que una redirección a otro puerto no llegó al segundo servidor. Las solicitudes de la cadena no enviaron una cabecera `Referer`. Registro `spikes/evidence/m4-same-origin-redirect-green-20261121.log`.

El ensayo remoto repitió la colección anterior con el motor fijado y la cola de producción, desde la prueba de integración. La vista previa encontró tres fotos y se encoló una. El servidor respondió HTTP 429 y la entrada quedó fallida con `errRateLimit`, sin publicar un archivo. El motivo concreto del límite queda sin comprobar. Registro `spikes/evidence/m4-public-gallery-repeat-20261121.log`. [Colección de ensayo](https://commons.wikimedia.org/wiki/Category:Featured_pictures_of_paintings_by_Albert_Bierstadt).

## Fotos de perfil

21 de noviembre. En Fotos se puede elegir entre las fotos del enlace y la foto de un perfil compatible. Avanzado ofrece también el banner. Rust reutiliza el analizador de enlaces portado de Android, transforma el enlace en el destino de la foto o el banner y pide un único resultado al motor. La aplicación vuelve a usar la vista previa y la cola de fotos. Los avisos distinguen un enlace no compatible de un perfil cuyo banner no está disponible.

La prueba del adaptador verificó cada destino con un motor simulado y rechazó un enlace ajeno y el banner de un tipo de perfil sin esa opción. En otra prueba el servidor de bucle invertido respondió a dos solicitudes. QuietDLP publicó las imágenes con nombres distintos. Al reabrir, la cola conservó los dos archivos y coincidieron sus bytes y huellas. Quedan el recorrido visual y la extracción con el motor real. Registros `spikes/evidence/m4-profile-photo-green-20261121.log` y `spikes/evidence/m4-profile-photo-publication-green-20261121.log`.

El motor real fijado reconoció los trece destinos de los vectores al consultar su configuración de extractores. Clasificó nueve como foto de perfil y cuatro como fondo. El ensayo identificó el extractor que atendería cada ruta. Queda descargar los bytes de una foto y un banner públicos con ese motor. Registro `spikes/evidence/m4-profile-extractor-recognition-20261121.json`.

En la ventana del ejecutable `6c06042a…3b4dbe92` elegí Fotos y Foto de perfil en Simple. Pegué un enlace sintético incompatible y Enter mostró el aviso de perfil. En Avanzado seleccioné Banner de perfil. Volver a Simple restauró «Fotos del enlace». La ventana en inglés cerró normalmente y quedaron cero archivos de salida. Pasaron 648 comprobaciones ordinarias, formato, Clippy e inspección PE. Registro `spikes/evidence/m4-profile-window-20261121.json`.

El 22 de noviembre reabrí la misma copia aislada, cambié el idioma desde Ajustes y amplié el contenido de WebView2 al 200 %. Tab llegó a «Buscar en el enlace», con el borde de foco visible. Espacio, Fin y Enter seleccionaron «Foto de perfil». Quedaron visibles el nombre de la opción y el botón «Buscar fotos». Ctrl+0 restauró el zoom, la copia cerró y quedó guardado el español. Queda descargar una foto y un banner con el motor real. Registro `spikes/evidence/m4-m5-profile-window-zoom.json`.

## Descarga de una foto de la colección pública

El 22 de noviembre, una petición HEAD a la primera imagen de dominio público con una cabecera que identifica QuietDLP e incluye la URL de su repositorio obtuvo HTTP 200. Añadí el mismo contacto al cliente de fotos. Una prueba local falló con la cabecera anterior y pasó con la nueva. También conservó el tratamiento de los códigos de error, incluido HTTP 429. [Política del servidor sobre identificación de clientes](https://foundation.wikimedia.org/wiki/Policy:Wikimedia_Foundation_User-Agent_Policy/en).

La prueba de integración con el motor fijado encontró tres fotos, encoló una, publicó sus 5.874.628 bytes y reabrió el historial con la misma salida verificada. La respuesta anterior HTTP 429 pudo depender de otros factores. Esta prueba acredita una descarga de la colección con la cabecera actual. El siguiente recorrido desde la ventana utiliza una carpeta de datos aislada. [Colección pública de ensayo](https://commons.wikimedia.org/wiki/Category:Featured_pictures_of_paintings_by_Albert_Bierstadt).

Registros `spikes/evidence/m4-public-gallery-contact-head-20261122.json`, `spikes/evidence/m4-photo-contact-agent-green-20261122.log` y `spikes/evidence/m4-public-gallery-contact-agent-20261122.log`.

En la ventana aislada, Simple mostró tres fotos. Bajé la cantidad a una con el teclado. La fila mostró «Terminada · 100 %» y siguió así al reabrir QuietDLP. La salida y el registro de la cola coinciden con el SHA-256 de la prueba de integración, `c622e8a35103718b55792b356c4379b778b504042b9be8c806c7fc6406d1b913`. La aplicación se cerró con código cero en las dos ejecuciones. Queda repetir la descarga remota en Avanzado y comprobar el límite con una colección grande. Registro `spikes/evidence/m4-public-gallery-window-20261122.json`.

## Vista previa de una colección grande

El 22 de noviembre, una colección pública de más de 1.000 fotografías alcanzó el límite de 8 MiB con la salida completa de gallery-dl. El motor fijado puede emitir una línea JSON con la URL, el nombre y la extensión de cada archivo. QuietDLP solicita esos tres campos, desactiva las descargas y excluye los extractores secundarios. Mantiene su presupuesto de captura, la comprobación de enlaces y el límite de 1.000 entradas. Una prueba en 127.0.0.1 confirmó que el motor solo pidió la página y devolvió tres registros en 169 bytes. [Opciones del motor fijado](https://raw.githubusercontent.com/mikf/gallery-dl/v1.32.20/gallery_dl/option.py).

La prueba directa de la colección grande terminó en 35,01 s, aceptó 997 fotos de las primeras 1.000 entradas e informó que había más resultados. No quedaron archivos en la carpeta de vista previa. La colección de tres fotos volvió a descargar una y la conservó al reabrir. La ventana de Avanzado se cerró sin buscar al detectarse actividad del usuario y queda pendiente ese recorrido. [Colección pública grande de ensayo](https://commons.wikimedia.org/wiki/Category:Featured_photographs_in_the_public_domain).

Registros `spikes/evidence/m4-large-public-gallery-preview-20261122.log`, `spikes/evidence/m4-gallery-compact-engine-20261122.json`, `spikes/evidence/m4-large-public-gallery-preview-compact-20261122.log` y `spikes/evidence/m4-small-public-gallery-compact-20261122.log`.

La comprobación general posterior a la corrección pasó 670 pruebas ordinarias, formato, Clippy, compilación de producción e inspección PE x64. Registro `spikes/evidence/quietdlp-m4-gallery-compact-final-check-20261122.log`.

## Descarga de una foto en Avanzado

El 23 de noviembre abrí una copia aislada con la misma colección pública. «Buscar fotos en este enlace» encontró tres desde el formulario de vídeo. Reduje la cantidad a una y la descargué. Historial mantuvo «Terminada · 100 %» tras reabrir sin enlace de entrada. La foto conservó sus 5.874.628 bytes y el SHA-256 de la prueba en Simple. La cola conservó una fila y su huella. Registro `spikes/evidence/m4-public-gallery-advanced-window-20261123.json`.

En otra apertura, envié la misma dirección a «Leer detalles del contenido» desde Vídeo. QuietDLP cambió automáticamente a Fotos, mostró tres resultados y ofreció elegir la cantidad. Cerré sin añadir otra descarga. La cola conservó la misma fila y su huella. A04 queda comprobada en la matriz. Registro `spikes/evidence/m4-public-no-video-fallback-20261123.json`.

## Foto y banner de un perfil público

En la ventana aislada elegí «Banner de perfil» en Avanzado y «Foto de perfil» en Simple para la cuenta oficial de Bluesky. Cada búsqueda mostró una sola imagen. El banner guardó 58.042 bytes y la foto 256.555. FFprobe identificó dos JPEG distintos, de 1.000 × 750 y 1.023 × 1.023. Al reabrir, Historial mostró las dos descargas terminadas y la huella de la cola siguió igual. La prueba de integración repitió ambas descargas con el motor fijado y cotejó las huellas al reabrir. A05 queda comprobada en la matriz. Registros `spikes/evidence/m4-m7-public-profile-bluesky-20261123.log`, `spikes/evidence/m4-m7-public-profile-window-20261123.json` y `spikes/evidence/m4-m7-public-profile-images-20261123.json`. [Perfil oficial de Bluesky](https://bsky.app/profile/bsky.app).

## Entrada de señalización del límite

26 de noviembre. Una prueba del lector de galerías falló al encontrar una línea JSON incompleta después de las 1.000 entradas válidas. La línea adicional solo indica que se alcanzó el límite. La corrección conserva las 1.000 fotos y el aviso de límite. Una entrada malformada dentro de la vista previa sigue produciendo un error. Pasaron las dos pruebas del lector. Registros `spikes/evidence/m4-gallery-limit-sentinel-red-20261126.log` y `spikes/evidence/m4-gallery-limit-sentinel-green-20261126.log`.
