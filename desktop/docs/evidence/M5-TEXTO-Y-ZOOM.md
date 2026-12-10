# M5 · Texto de estado y ampliación de interfaz

## Entrada desde dos procesos de Windows

22 de noviembre. Abrí la copia aislada en Simple y español con un enlace de ensayo codificado. La ventana conservó el espacio escapado y los dos parámetros. Un segundo proceso envió el mismo enlace y otro con una letra acentuada codificada. Salió con código 0 y quedó una sola ventana. La app conservó el primer enlace en el campo y mostró dos enlaces recibidos, contando cada dirección una vez.

Al limpiar el primero apareció el segundo con su codificación intacta. Tab llevó el foco visible al botón de limpiar y Enter retiró el segundo enlace. La cola quedó vacía y la copia cerró con código 0. El almacén aislado solo tenía el archivo de ajustes inicial. El intento restringido no completó el envío entre procesos. La repetición en el entorno del PC sí lo comprobó. SHA-256 del ejecutable `b7c59a4546b9a4619e64a2834b2f40ca40d00e908f4b92578a765ecd99be6f7b`.

El ensayo abrió los argumentos de protocolo en la copia de prueba. La asociación registrada por el instalador se comprobó en M2. Quedan la activación desde esa asociación, el portapapeles y el arrastre.

## Colores forzados en WebView2

21 de noviembre de 2026. Arranqué la copia aislada con los colores de alto contraste forzados en WebView2. En el primer recorrido, Historial perdía su marca visible al mover el foco a Varios enlaces. La corrección usa los colores del sistema para la selección, el foco y los controles desactivados. [Opciones de WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/webview-features-flags) · [Prueba de colores forzados de Chromium](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/third_party/blink/web_tests/VirtualTestSuites).

En el ejecutable `f9a32b37…97e9310`, Historial conservó su fondo azul mientras Tab dibujó el contorno alrededor de Varios enlaces. En Ajustes, Fin desplazó las pestañas hasta Acerca de y mostró el nombre del panel y el número de versión. Pasaron 51 pruebas nativas, compilación e inspección PE. El ensayo aplicó la opción al proceso de la copia de prueba. Queda el recorrido con Narrator y con un tema de contraste activado en Windows. Registros `spikes/evidence/m5-forced-colors-check-20261121.log` y `spikes/evidence/m5-forced-colors-pe-20261121.json`.

## Foco al guardar un ajuste

2026-11-20. El buscador llevó el foco al interruptor Bandeja de Windows. Antes del ajuste, guardarlo desplazaba la sección al principio y el control quedaba fuera de la vista. La ventana final conservó visible el interruptor enfocado después de pulsar Espacio y guardar. Pasaron las 125 pruebas de interfaz. [Recorrido de la bandeja](M1-M5-BANDEJA.md).

## Ventana mínima con ampliación al 200 %

2026-11-20. Reduje la ventana con el menú nativo «Size» y el teclado. La captura pasó de 1122 × 791 a 802 × 591 px incluidos los bordes. La diferencia de 320 × 200 px corresponde a pasar del tamaño de cliente inicial 1120 × 760 al mínimo configurado 800 × 560. En esa ventana, Avanzado dejaba casi toda la lista fuera de la vista al ampliar al 200 % con sus opciones abiertas.

En la ventana corta, la barra de descarga, las opciones avanzadas, la inspección y la búsqueda de historial comparten un área de desplazamiento. La navegación y la lista conservan espacio. Al volver a dibujar un selector, se conserva el desplazamiento del control enfocado.

En Avanzado al 200 %, Tab llevó el foco a Tipo de contenido, Fin cambió a Audio y el foco siguió visible tras volver a dibujar. Volví a Vídeo, recorrí las opciones y la navegación con Tab, abrí Detalles con Enter y regresé a la misma fila con Escape. En Simple, Mayús+Tab desde Historial llegó al campo de búsqueda, «xyz» ocultó la única coincidencia y Enter en Limpiar búsqueda la restauró. Ctrl+0 volvió al 100 %. Cerré con código cero y la cola sintética conservó su SHA-256.

Pasaron 125 pruebas de interfaz, compilación e inspección PE del release `79e744bf…118326`. Registros `spikes/evidence/m5-minimum-window-ui-20261120.log` y `spikes/evidence/m5-minimum-window-final-20261120.log`. Quedan Narrator, alto contraste, escalado de Windows y los demás recorridos de aceptación de M5.

## Navegación por las pestañas de Ajustes

2026-11-20. Tab entra por la pestaña activa y luego pasa a su contenido. Las flechas izquierda y derecha activan la pestaña contigua y enlazan los extremos. Inicio y Fin abren la primera y la última. El foco permanece en la pestaña elegida y la fila se desplaza para mostrarla. Cada panel tiene el nombre de su pestaña. Los resultados del buscador aparecen en una región aparte. [Patrón de pestañas de W3C](https://www.w3.org/WAI/ARIA/apg/patterns/tabs/).

En la ventana en inglés y modo Avanzado, Tab pasó del buscador a Downloads. Fin abrió About. Las flechas recorrieron ambos extremos. Tab pasó de About a su contenido, Mayús+Tab volvió a la pestaña e Inicio abrió Downloads. En la misma sesión, la búsqueda «import settings» y Enter enfocaron el botón de importación. Se observó el contorno de foco y el nombre del panel en el árbol de accesibilidad. Queda el recorrido con Narrator.

Pasaron 120 pruebas de interfaz, compilación e inspección PE del ejecutable `075f6d5d…e4280ed`. Logs `spikes/evidence/m5-settings-tabs-ui-20261120.log` y `spikes/evidence/m5-settings-tabs-release-20261120.log`.

## Texto y ampliación al 200 %

Comprobado el 2026-11-18, 22:09 Bogotá. M5 sigue abierto; M3 es el único hito cerrado (1 de 9).

La ventana real mostraba recorte vertical en las líneas de estado de las filas. El contenedor de título/estado/progreso ahora distribuye esos elementos en columna, con separación de 4 px e interlineado de 1,5. Conserva las filas virtualizadas de 88 px, la elipsis de títulos y el acceso al texto completo en Detalles.

La ampliación de teclado estaba desactivada por defecto en Tauri para Windows. Se habilitó zoomHotkeysEnabled en la ventana principal, sin nuevos permisos IPC ni dependencias. Funciones explica Ctrl y +/− para ampliar/reducir y Ctrl+0 para restablecer, en EN/ES. Esta ficha prueba zoom del contenido WebView2; no acredita haber cambiado ni probado la escala de pantalla de Windows.

Al ampliar al 200 % se reprodujeron otros dos fallos: la barra de descarga ocupaba casi todo el espacio y los botones laterales se comprimían hasta sacar texto fuera de sus bordes. En vistas de poca altura CSS, las barras de descarga e historial tienen altura acotada y desplazamiento; navegación y lista se desplazan independientemente. Los botones laterales conservan su altura natural. El foco de teclado desplaza cada zona hasta el control correspondiente.

Recorrido ejecutado sobre el release SHA-256 `521bb534d21d7fffd164273bf9d11084f92af9e3c05166a5b6d08106e76e098c`, con datos sintéticos aislados y ventana de 1122 × 791 px físicos (cliente nominal 1120 × 760):

- Al 100 %, dos filas pausadas muestran el estado completo y los controles de descarga mantienen sus etiquetas separadas.
- Cinco pulsaciones de Ctrl+plus desde el tamaño inicial llevan al 200 %. Estados En pausa y Terminada · 100 % legibles; la lista conserva espacio disponible.
- Desde Historial, Tab recorre Varios enlaces y Siguiendo. La navegación se desplaza para mostrar el botón enfocado con su texto dentro del borde. En la versión previa al último ajuste se comprobó además la apertura de Siguiendo con Enter; esa apertura no se repitió tras el ajuste de altura del botón.
- El siguiente Tab y Enter abren Detalles del primer trabajo. El diálogo ampliado muestra título, estado, texto de ayuda y Cerrar sin recorte; Escape vuelve al historial. No se ocultaron ni borraron trabajos.
- Buscar crash-test deja 1 de 7 tareas. Dos Tab alcanzan Limpiar búsqueda y desplazan la barra hasta el botón; Enter restaura 7 de 7. Ctrl+0 vuelve al tamaño original, comprobado visualmente.
- Cierre normal: nueve trabajos y siete vídeos de 2.561.895 bytes/SHA idéntico al vídeo fuente. Ajustes, seguimiento y sesiones conservan exactamente sus bytes respecto a la evidencia E1. Sin procesos de la app al terminar.

Validación: 105 pruebas UI, sintaxis JS y 33 pruebas nativas tras habilitar zoom; 105 UI repetidas tras el primer ajuste de barras. El último cambio exclusivo CSS (altura natural de botones) se comprobó mediante nueva compilación release, inspección PE correcta con timestamp cero, lint visual estático sin hallazgos en 16 archivos y el recorrido real anterior. No se añadieron pruebas que repitan declaraciones CSS. La suite completa anterior (324 Rust ordinarias/33 nativas/105 UI/16 herramientas) corresponde al producto previo; no se presenta como repetida en esta ficha visual. Persiste el aviso conocido de dependencia de actualizador aún sin integrar.

Evidencias ignoradas: m5-row-text-check.log, m5-row-zoom-check.log, m5-row-zoom-final-check.log, m5-row-zoom-nav-check.log, m5-row-zoom-nav-pe.json, m5-row-zoom-nav-design-lint.json y m5-row-zoom-gui-proof.json. Inspección de la app de escritorio mediante Computer Use, sin inspector DOM de navegador ni modificación de ajustes de Windows.

Pendientes: ancho mínimo de 800 px no confirmado (los intentos de redimensionar no dieron una medida fiable), Narrator, alto contraste y todas las paletas/modos, carga real de 5.000 filas y pruebas de rendimiento. No se probó en esta ficha una descarga activa con barra de progreso. Los controles avanzados aún requieren revisión conjunta a 200 %. No se declara completa la accesibilidad ni M5.

El instalador fijo para el ensayo M2, fuente c3d6a98/SHA 4bcce51d…25261ba, permanece idéntico y no contiene esta ficha visual posterior. La instalación sigue esperando la confirmación concreta de Sebas; no hay permiso general del PC pendiente ni publicación realizada.

## Foco del buscador de Ajustes

2026-11-19. Al elegir un resultado, el buscador abre el apartado y enfoca el ajuste. Sesiones y Reglas por sitio enfocan sus secciones y toman sus nombres accesibles de los encabezados. Pasaron 113 pruebas de interfaz, incluidas las que comprueban los destinos y los nombres de esas secciones. Log `spikes/evidence/m5-settings-focus-20261119.log`.

En la ventana aislada, elegí el resultado «Importar ajustes» con el ratón y vi el foco en su botón. Espacio abrió el selector. Tras confirmar la importación, Mayús+Tab movió el foco a «Exportar ajustes». Probé también que buscar «perfil» muestra la etiqueta del apartado una sola vez por resultado. Quedan la activación del resultado usando solo el teclado, el recorrido de Sesiones y Reglas por sitio y la prueba con Narrator.

Enter en el buscador abre el primer resultado y emplea la misma ruta de foco que el clic. La acción espera a que termine la composición de texto. Probé el primer resultado para «importar ajustes», «import settings» y «restaurar» en ambos modos. Pasaron las 115 pruebas de interfaz. Log `spikes/evidence/m5-settings-enter-20261119.log`.

En la ventana del release `3327c6b0…f9ec086`, puse «importar ajustes» en el buscador. Con el cursor en ese campo pulsé Enter y se abrió Perfil de ajustes. El anillo de foco quedó en «Importar ajustes». El selector de archivos permaneció cerrado hasta que el botón recibiera otra acción. La prueba de Narrator queda pendiente.

## Selector de fotos en español

22 de noviembre. Abrí el ejecutable `6c06042a…3b4dbe92` con datos aislados y cambié el idioma desde Ajustes. Con Fotos activado amplié el contenido al 200 %. Tab llegó a «Buscar en el enlace» y mostró su borde de foco completo. Con Espacio, Fin y Enter elegí «Foto de perfil». La barra conserva un desplazamiento propio y «Buscar fotos» quedó visible. Volví al zoom inicial y cerré. La copia guardó el idioma español y conservó vacía la carpeta de salidas. Esta prueba ejercitó el zoom del contenido. Quedan Narrator y la escala de Windows. Registro `spikes/evidence/m4-m5-profile-window-zoom.json`.

El 24 de noviembre, con `fa9ea60c…c7e3f` y WebView2 al 200 %, Tab desplazó el formulario hasta Formato de audio y dejó visible el borde de foco. Elegí WAV por teclado. Al avanzar, el foco saltó la portada deshabilitada y llegó a Nombres y etiquetas de música. Espacio cambió la casilla con el foco visible y la línea entre el formulario y la cola permaneció fija. Ctrl+0 restableció la ampliación y el perfil conservó sus bytes. Registro `spikes/evidence/m5-audio-zoom-window-20261124.json`.

## Teclado con colores forzados y vista reducida

28 de noviembre. Con la compilación `4025addd…d2424`, WebView2 emuló colores forzados y una vista de 560 × 380 con escala de dispositivo de 2. Tab y Espacio abrieron Ajustes. El buscador enfocó el interruptor de progreso de la barra de tareas al pulsar Enter. En Historial, Mayús+Tab llegó al buscador y el filtro dejó una coincidencia de 5.000 filas. Espacio abrió Detalles y Escape devolvió el foco a la fila. La vista no tuvo desbordamiento horizontal y el historial conservó sus 5.000 filas al cerrar. Registro `spikes/evidence/m7-native-keyboard-accessibility-final-20261128.log`.

El contraste del sistema estuvo activado brevemente durante el ensayo de Windows. Se restauró a desactivado y el control de Configuración volvió a mostrar «None». La ventana de QuietDLP no registró la transición a colores forzados del sistema durante ese ensayo. Quedan las pruebas de Narrator, contraste y escala del sistema al 200 % con el primer plano libre.

## Contraste real de Windows

28 y 29 de noviembre. Abrí la compilación aislada `fc9b3a97…ff340` y apliqué Aquatic desde los ajustes de Windows. QuietDLP adoptó los colores de contraste con la ventana ya abierta. Tab dejó visible el foco en Avanzado, y se mantuvieron legibles la cola, la navegación y Opciones de descarga. WebView2 registró el paso de `forced-colors: inactive` a `active` con escala del 125 % y sin desbordamiento horizontal. Al retomar tras la interrupción volví al ajuste original «None» y comprobé que el acceso rápido permanecía desactivado. Quedan Narrator y escala real del 200 %. Registro `spikes/evidence/m5-closing-window-20261126-jEQktg-accessibility.jsonl`.

29 de noviembre. Windows mostró Narrator desactivado. La prueba se aplazó porque el escritorio estaba en uso y la copia aislada se cerró. El control de portapapeles indicó que estaba ocupado, sin leer su contenido. Ctrl+V y copia de ruta quedan pendientes.

### Narrator y escala real del 175 %

10 de diciembre. Narrator emitió audio mientras QuietDLP conservó el primer plano durante ocho segundos. El teclado enfocó Advanced mode, Buy me a kebab, Settings, Media link, Quality y Media type. Se registró el nombre de cada control desde Windows y se contaron 278.735 muestras audibles del proceso de Narrator. El ensayo conserva solo los contadores de señal. El texto pronunciado y los avisos de progreso por voz siguen pendientes. Se cerraron Narrator y la copia aislada, con el ejecutable `ae957289…1b1e4`. La pantalla de este equipo sigue sin ofrecer el 200 % como escala estándar. Registro `spikes/evidence/m7-narrator-audio-20261210.json`.

29 de noviembre. Cuando el escritorio quedó libre, activé Narrator desde Configuración. Se observó su proceso y el rectángulo de lectura dentro de QuietDLP. Tab movió el foco de teclado a Ajustes y WebView2 confirmó el botón. Windows mostró el aviso de novedades de Narrator. Queda comprobar el audio de las etiquetas y los avisos de progreso. El interruptor volvió a «Off» y se comprobó que Narrator ya no estaba en ejecución.

La pantalla de 1.920 × 1.080 ofreció ajustes estándar de 100, 125, 150 y 175 %. Probé el 175 % en la ventana abierta. La vista pasó de 1.120 × 760 a 1.083 × 580 píxeles CSS. Se mantuvo el foco visible en Enlace multimedia y no hubo desbordamiento horizontal. Restauré el 125 % original y WebView2 volvió a registrar 1.120 × 760. El 200 % solo se ejercitó en la emulación anterior. Registro `spikes/evidence/m5-closing-window-20261126-8M3RXO-accessibility.jsonl`.

## Contraste de los campos de edición

9 de diciembre. Los contornos de los campos compartían el color tenue de las líneas divisorias. Separé ambos colores para que se distingan los campos de texto, selectores y áreas de edición. En las seis paletas integradas, el cálculo desde la hoja de estilos dio un mínimo de 3,74:1 entre el contorno y el fondo adyacente. El acento usado en el foco y en texto de controles dio un mínimo de 4,80:1. Las paletas propias usan el color de texto que QuietDLP ya valida. En alto contraste, los contornos toman el color de botones de Windows. Sigue pendiente la prueba de Narrator con audio y la escala real al 200 %. [Contraste de texto](https://www.w3.org/WAI/WCAG22/Understanding/contrast-minimum.html) · [Contraste de controles](https://www.w3.org/WAI/WCAG22/Understanding/non-text-contrast.html).

## Avisos de progreso en Detalles

En el ejecutable Windows `ae957289…1b1e4`, WebView2 mostró el aviso del 25 % y el de finalización al 100 % con la descarga sintética en marcha. El árbol de accesibilidad mostró la región de estado dentro del diálogo. El foco se mantuvo en Detalles y QuietDLP cerró con código cero. Quedan el audio de Narrator, Windows al 200 % y repetir el recorrido cuando se instale la candidata. Registro `spikes/evidence/m7-details-m8-gallery-memory-webview-20261209.json`.

9 de diciembre. El diálogo modal dejaba la región de avisos de la cola fuera de la parte activa de la página. Añadí una región de estado dentro de Detalles. Envía el aviso de la tarea abierta al diálogo y mantiene en la cola los avisos de las demás tareas. La regresión falló antes del cambio. Después pasaron las 202 pruebas de interfaz y herramientas.

Chromium sin ventana abrió el diálogo con dos tareas de prueba. En español e inglés, la región interior recibió el aviso al 25 % y al terminar. Una actualización dentro del mismo tramo y el avance del otro trabajo no sustituyeron el aviso de la tarea abierta. El foco quedó dentro del diálogo y, al cerrarlo, el siguiente aviso volvió a la cola. El árbol de accesibilidad confirmó el aviso del 25 % en la región `status` del diálogo y la exclusión de la región de fondo. El ensayo usó la interfaz del proyecto y eventos de la cola simulados. Quedan por comprobar WebView2 instalado, el audio de Narrator y la escala real al 200 %. Registros `spikes/evidence/m7-details-announcements-browser-20261209.json` y `m7-details-announcements-ax-20261209.json`. [Comportamiento de los diálogos modales](https://developer.mozilla.org/en-US/docs/Web/API/HTMLDialogElement/showModal).
