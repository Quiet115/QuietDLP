# M6 · Requisitos del estándar común

Revisión del 19 de noviembre de 2026. El plan de QuietDLP para Windows adopta las secciones 1, 3, 4, 6, 7, 9, 11, 12 y 13 de `C:\AI\ESTANDAR-COMUN-APPS.md`. Los estados describen la revisión local del código y las pruebas citadas.

| Sección | Requisito | Estado y evidencia |
| --- | --- | --- |
| 1 | Pestañas con desplazamiento horizontal y contenido individual | Cumplido. La ventana muestra el buscador, la fila de pestañas y el contenido de la pestaña elegida. [Recorrido](evidence/M5-TEXTO-Y-ZOOM.md). |
| 1 | Descargas primero y pestañas comunes al final en el orden acordado | Cumplido. `renderSettings` declara Descargas primero, seguidas de las demás secciones propias. Las pestañas comunes conservan su orden desde Apariencia hasta Acerca de. |
| 1 | Aspecto común y grupos con encabezado | Parcial. Descargas, Cola y red y Apariencia agrupan sus controles. Pasaron las pruebas en ambos idiomas y modos. Se vieron los encabezados en la ventana en inglés, incluido SponsorBlock en Avanzado. Queda el cotejo visual con las demás apps Quiet. |
| 1 | Conservar preferencias existentes | Cumplido para los ajustes Windows ya conectados. Las pruebas de almacenamiento cargan valores guardados, completan los ausentes con sus valores predeterminados y conservan los campos locales al importar. |
| 3 | Preparar y abrir un issue de error o sugerencia para Quiet115/QuietDLP | Implementado. Comentarios prepara la URL del repositorio. El usuario puede revisarla, abrir el borrador o copiar el enlace. Las pruebas con un abridor simulado verifican el envío de la URL revisada. Queda el recorrido con el navegador real. [Comentarios](evidence/M6-COMENTARIOS.md). |
| 3 | Mostrar los datos de diagnóstico, limitar la URL y ofrecer copia | Parcial. El diagnóstico usa versión, Windows, arquitectura e idioma. La arquitectura ocupa el lugar del modelo de dispositivo. Pasaron la comprobación de longitud y la prueba con portapapeles simulado. Quedan cotejar esa adaptación y probar el portapapeles real. |
| 4 | Lista de funciones con un título y una descripción breve por entrada | Cumplido en los recorridos probados. Las 36 entradas tienen título y descripción breve. La prueba los valida en ambos idiomas. El árbol de accesibilidad mostró los 36 elementos de lista con sus encabezados en las ventanas en inglés y español. |
| 6 | Comprobar al arrancar en frío y mostrar el aviso raíz de una nueva versión de la app | Parcial. La consulta de la app al arrancar busca la versión de Windows y alimenta el aviso al encontrar una candidata. Las pruebas usaron respuestas sintéticas. [Consulta](evidence/M1-M6-CONSULTA-APP.md). |
| 6 | Temporizador de 20 s, anillo, cierre, foco y acción de instalar | Parcial. Temporizador, anillo, cierre y acción simulada comprobados en ventana. El aviso de una candidata abre sus notas. Falta conectar la descarga e instalación verificadas con el texto de acción acordado. [Aviso](evidence/M6-AVISO-DE-ACTUALIZACION.md). |
| 6 | Forzar una actualización de prueba en dos idiomas y temas | Cumplido en copias aisladas. El aviso se comprobó en español con Obsidian y en inglés con Paper. La rotación de teléfono no aplica a Windows. [Aviso](evidence/M6-AVISO-DE-ACTUALIZACION.md). |
| 7 | Convertir las notas con un único analizador seguro | Cumplido en el núcleo. Los vectores incluyen títulos, listas, énfasis, enlaces, código y entrada dañada. |
| 7 | Mostrar las notas convertidas en Actualizaciones | Implementado con una respuesta sintética. La consulta manual presenta las notas procesadas del canal Windows. Queda probar con una publicación válida en GitHub. [Consulta de la app](evidence/M1-M6-CONSULTA-APP.md). |
| 9 | Filtrar sobre las pestañas y saltar al ajuste | Cumplido en el recorrido probado. En la ventana, Enter abre el apartado del primer resultado, enfoca el ajuste y lo resalta. [Buscador y foco](evidence/M5-TEXTO-Y-ZOOM.md). |
| 9 | Registro único, búsqueda en inglés y español, acentos y ausencia de resultados | Cumplido para los ajustes conectados. La pantalla y el buscador usan `REGISTRY`. Pasaron los vectores compartidos con Android y las pruebas de resultados en varias pestañas. |
| 11 | Apartado de perfil con exportación e importación | Cumplido para ajustes. El selector Windows guardó un JSON y permitió revisar, cancelar y confirmar su importación. [Perfil](evidence/M6-EXPORTAR-PERFIL.md). |
| 11 | JSON versionado, límite, datos permitidos, campos desconocidos y restauración predeterminada | Cumplido para los ajustes conectados. Las pruebas rechazan archivos dañados, futuros o de más de 8 MB. El perfil deja fuera claves, sesiones y rutas locales. Los valores ausentes vuelven a su valor predeterminado. |
| 11 | Cubrir personalizaciones y copia opcional de historial y seguidos | Parcial. El perfil conserva las paletas propias y sus selecciones. El editor pasó las pruebas de creación, edición y contraste en ventana. Queda la restauración conjunta de historial y seguidos. [Editor](evidence/M6-EDITOR-DE-PALETAS.md). |
| 11 | Probar ida y vuelta en una instalación limpia y en ambos idiomas | Parcial. Pasaron importación y exportación en español e importación del resultado en una copia limpia con revisión en inglés. Queda repetir desde un instalador limpio. [Perfil y paletas](evidence/M6-EXPORTAR-PERFIL.md). |
| 12 | Interruptor de avisos, activo por defecto, independiente de la comprobación manual | Comprobado con respuestas sintéticas. Apagar el ajuste evita la consulta de arranque y el aviso. La consulta manual funciona independientemente de ese valor. [Consulta de la app](evidence/M1-M6-CONSULTA-APP.md). |
| 13 | Seguir el tema del sistema y elegir una paleta clara y otra oscura | Parcial. Se comprobaron el contraste, la selección y el paso de una paleta propia de la opción oscura a la clara. Queda probar un cambio de tema de Windows con la app abierta. [Editor](evidence/M6-EDITOR-DE-PALETAS.md). |
| 13 | Wallpaper de Android | No aplica a Windows. Importar un perfil Android con Wallpaper usa una paleta predeterminada e informa en la vista previa. |

## Grupos y desplazamiento de pestañas

El registro asigna un grupo a cada ajuste de Descargas, Cola y red y Apariencia. La pantalla usa ese registro para los encabezados y los controles. El buscador conserva los identificadores de destino. Las 117 pruebas de interfaz comprobaron, entre otros casos, que cada ajuste visible aparece una vez y que SponsorBlock solo se agrupa en Avanzado.

En el release `52e4013d…e7b93ce` vi los grupos en las tres pestañas en inglés y pasé de Simple a Avanzado. Al abrir Features, la fila horizontal volvía al principio y ocultaba la pestaña activa. Repetí el recorrido con el release `de100a6c…4fa2033`. Features quedó visible y seleccionado, y la lista conservó sus 36 elementos. Pasaron la compilación y la inspección PE. Logs `spikes/evidence/m6-settings-groups-20261120.log`, `spikes/evidence/m6-settings-tabs-ui-20261120.log` y `spikes/evidence/m6-settings-tabs-release-20261120.log`.

## Apariencia en la ventana de prueba

2026-11-20. En español y con el tamaño de ventana mínimo, cambié Obsidian por Paper con el teclado. Activar «Seguir el modo del sistema» aplicó Obsidian en la sesión oscura de Windows. Al desactivar el seguimiento volvió Paper de inmediato. El archivo de ajustes aislado conservó `palette=paper`, con Obsidian y Paper como pareja oscura y clara. El SHA-256 de la cola quedó intacto. Release `79e744bf…118326`. El cambio se hizo en los ajustes de la app.

La lista queda abierta hasta completar las funciones y repetir sus recorridos pendientes.
