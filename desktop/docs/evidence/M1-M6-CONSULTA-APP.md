# Consulta de actualizaciones de Windows

20 de noviembre de 2026. Actualizaciones incluye una consulta manual aparte del motor de descargas y del interruptor de avisos. Usa el transporte HTTPS existente. La consulta lee hasta ocho páginas de 30 publicaciones en el repositorio oficial. Si alcanza el límite sin llegar al final, informa de un fallo. La búsqueda completa tiene un límite de 35 segundos. [API de publicaciones de GitHub](https://docs.github.com/en/rest/releases/releases#list-releases).

La selección toma la publicación estable de Windows más reciente por fecha y exige que su versión supere la instalada. Ignora las publicaciones Android, los borradores, las preliminares y las etiquetas de Windows sin versión estable. Solo entonces obtiene el `latest.json` del activo con su tamaño y SHA-256 esperados. La comprobación de los metadatos se limita a los dominios oficiales de GitHub y su CDN.

La aplicación respeta la política de conexiones medidas al iniciar la consulta. Su interfaz recibe la versión y los bloques preparados por el analizador de notas. Los títulos, listas, énfasis, separadores y código se representan con elementos de texto. Los enlaces externos se leen como texto. La consulta deja para el actualizador posterior la descarga del instalador y la verificación de su firma.

Las pruebas del motor usaron la respuesta sintética fijada del proyecto. Una página llena de publicaciones Android ocultaba la candidata Windows en la segunda página. La consulta encontró la candidata, ignoró una preliminar y solo pidió el manifiesto. Cuando la versión ya estaba instalada, terminó tras la lista. Un manifiesto alterado produjo un error. Pasó también la regresión del núcleo con una etiqueta preliminar mal clasificada.

Pasaron 122 pruebas de interfaz y 45 de la aplicación. Las pruebas de interfaz comprobaron la consulta explícita, el estado de comprobación, el bloqueo de un segundo clic, la retirada de notas antiguas si falla el nuevo intento y la presentación de notas sin convertir texto remoto en HTML activo. Logs `spikes/evidence/m1-m6-app-update-native-20261120.log` y `spikes/evidence/m6-app-update-ui-20261120.log`.

En la ventana Windows en inglés con ambos interruptores apagados, el botón manual quedó disponible. Pulsarlo recibió la respuesta esperada de la instancia aislada y mostró que esa copia no consulta GitHub. El caso de notas disponibles se verificó con el controlador simulado. Pasaron Clippy, la compilación y la inspección del ejecutable `99930451…4ab67b6`. Log `spikes/evidence/m1-m6-app-update-release-20261120.log`.

Quedan la consulta real con una publicación Windows válida, el aviso al arrancar, su simulación, la descarga y verificación por firma y el recorrido de instalación. Siguen abiertos M1 y M6.

## Consulta al arrancar

20 de noviembre de 2026. Después de cargar los ajustes, la app inicia una consulta de metadatos en segundo plano si está activado «Avisarme cuando haya una actualización». Rust vuelve a comprobar la preferencia y admite una sola consulta automática por proceso. Se aplica la misma política de red de la consulta manual. La copia de ensayo bloquea la consulta externa. Una consulta fallida o sin candidata deja la pantalla inicial intacta. La búsqueda manual sigue disponible con los avisos apagados.

Si hay una versión elegible y la preferencia sigue activa al recibirla, se muestran el aviso de 20 s y sus notas en Actualizaciones. «Ver actualización» lleva a esas notas. Para cumplir el texto y la acción previstos por el estándar queda enlazar la descarga, la comprobación de firma y la instalación. La simulación para copias aisladas conserva su botón propio.

Las regresiones del controlador comprobaron que no se repite la consulta, que apagar el ajuste durante una consulta evita el aviso y que una búsqueda manual posterior tiene prioridad. También verificaron que la candidata deja sus notas disponibles y que el aviso informativo muestra su acción en español e inglés. Pasaron 385 pruebas de núcleo y motor, 49 nativas, 137 de interfaz y 21 de herramientas. Log local spikes/evidence/m6-startup-update-check-20261120.log. Queda observar el aviso automático con una publicación válida.

Pasaron formato, Clippy, compilación e inspección PE. El ejecutable tiene SHA-256 8a80b7fc6b600543c271b311cf9e4a989743bdc472b1fe8b298a94b8d0eadd79. En la ventana en español abrí Actualizaciones con «Avisarme cuando haya una actualización» desactivado. El botón manual estaba disponible y recibió el aviso esperado de que la copia de prueba no consulta GitHub. La app cerró con código cero.

## Verificar un paquete ya descargado

21 de noviembre de 2026. El ensayo del actualizador 2.14.1 reconstruyó la actualización a partir de sus metadatos con `restore_update`. `verify` aceptó los bytes del instalador de prueba y rechazó una firma inválida, los bytes alterados, los bytes truncados y la versión sustituida. El ensayo también cotejó tamaño y SHA-256. Esto permite usar el transporte HTTPS limitado de QuietDLP antes de comprobar la firma con el actualizador. No se ejecutó la instalación. Quedan la clave pública del canal de distribución, conectar el flujo en la app y probarlo con la cola en uso. Registro `spikes/evidence/m6-m8-offline-updater-20261121.log`.

## Transporte del instalador

22 de noviembre. El adaptador de descarga acepta el ejecutable x64 de la versión exacta en la ruta oficial del proyecto. El transporte admite HTTPS en los hosts de releases ya autorizados y limita la respuesta al tamaño publicado, con un máximo de 256 MiB. Antes de entregar los bytes exige la longitud exacta y comprueba SHA-256. Es el paso que precede a la firma sobre esos mismos bytes.

Pasaron cuatro pruebas dirigidas con respuestas sintéticas. Se rechazaron bytes cambiados, cortos o largos y, antes de consultar, las rutas de otra versión u otro repositorio, el tamaño fuera del límite y la suma ausente. La consulta desde la ventana sigue siendo de metadatos. Quedan la clave pública de distribución, conectar la verificación de firma y probar la instalación. Registro `spikes/evidence/m6-app-installer-download-green-20261122.log`.

23 de noviembre. Repetí la verificación del actualizador sobre una copia aislada del instalador archivado de 108.956.011 bytes. El plugin 2.14.1 aceptó la firma efímera, rechazó las cuatro variantes defectuosas y el instalador original conservó su huella `ede583e5…69edc9`. El ensayo eliminó sus temporales al terminar. La instalación desde la app sigue pendiente de la clave pública de distribución y la aceptación en un Windows limpio. Registro `spikes/evidence/m6-archived-update-signature-20261123.log`.

El mismo ensayo puede usar una compilación aislada de `target` sin reemplazar `dist/build.json`. Indica el nombre de su carpeta, el SHA-256 y el tamaño del cotejo previo. La herramienta localiza el instalador x64 de la versión declarada, verifica sus bytes y firma una copia temporal con claves de prueba.

```powershell
node tools/verify-installer-signature.mjs --stage $testStage --sha256 $verifiedSha256 --bytes $verifiedBytes
```

9 de diciembre. El plugin 2.14.1 aceptó la copia del instalador `06727999…1a860` firmada con la clave de prueba esperada. Rechazó la firma malformada, la firma válida de una segunda clave de prueba, el contenido alterado, la descarga truncada y la versión sustituida. Coincidieron los SHA-256 del paquete y del registro de publicación antes y después del ensayo. El plugin se ejecutó con un servidor local y el instalador quedó sin ejecutar. Quedan la clave pública de distribución, la conexión con el flujo de instalación y la prueba de la candidata. Registro `spikes/evidence/installer-signature-m8-yt-dlp-bootloader-package-20261209.json`.
