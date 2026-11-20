# Consulta de actualizaciones de Windows

20 de noviembre de 2026. Actualizaciones incluye una consulta manual aparte del motor de descargas y del interruptor de avisos. Usa el transporte HTTPS existente. La consulta lee hasta ocho páginas de 30 publicaciones en el repositorio oficial. Si alcanza el límite sin llegar al final, informa de un fallo. La búsqueda completa tiene un límite de 35 segundos. [API de publicaciones de GitHub](https://docs.github.com/en/rest/releases/releases#list-releases).

La selección toma la publicación estable de Windows más reciente por fecha y exige que su versión supere la instalada. Ignora las publicaciones Android, los borradores, las preliminares y las etiquetas de Windows sin versión estable. Solo entonces obtiene el `latest.json` del activo con su tamaño y SHA-256 esperados. La comprobación de los metadatos se limita a los dominios oficiales de GitHub y su CDN.

La aplicación respeta la política de conexiones medidas al iniciar la consulta. Su interfaz recibe la versión y los bloques preparados por el analizador de notas. Los títulos, listas, énfasis, separadores y código se representan con elementos de texto. Los enlaces externos se leen como texto. La consulta deja para el actualizador posterior la descarga del instalador y la verificación de su firma.

Las pruebas del motor usaron la respuesta sintética fijada del proyecto. Una página llena de publicaciones Android ocultaba la candidata Windows en la segunda página. La consulta encontró la candidata, ignoró una preliminar y solo pidió el manifiesto. Cuando la versión ya estaba instalada, terminó tras la lista. Un manifiesto alterado produjo un error. Pasó también la regresión del núcleo con una etiqueta preliminar mal clasificada.

Pasaron 122 pruebas de interfaz y 45 de la aplicación. Las pruebas de interfaz comprobaron la consulta explícita, el estado de comprobación, el bloqueo de un segundo clic, la retirada de notas antiguas si falla el nuevo intento y la presentación de notas sin convertir texto remoto en HTML activo. Logs `spikes/evidence/m1-m6-app-update-native-20261120.log` y `spikes/evidence/m6-app-update-ui-20261120.log`.

En la ventana Windows en inglés con ambos interruptores apagados, el botón manual quedó disponible. Pulsarlo recibió la respuesta esperada de la instancia aislada y mostró que esa copia no consulta GitHub. El caso de notas disponibles se verificó con el controlador simulado. Pasaron Clippy, la compilación y la inspección del ejecutable `99930451…4ab67b6`. Log `spikes/evidence/m1-m6-app-update-release-20261120.log`.

Quedan la consulta real con una publicación Windows válida, el aviso al arrancar, su simulación, la descarga y verificación por firma y el recorrido de instalación. Siguen abiertos M1 y M6.
