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
