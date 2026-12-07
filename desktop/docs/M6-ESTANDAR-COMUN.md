# M6 · Requisitos del estándar común

**Cerrado el 7 de diciembre de 2026.** [Comprobación final](#comprobación-final-en-windows).

Revisión actualizada el 28 de noviembre de 2026 tras la revisión de Claude de la Puerta 4. El plan de QuietDLP para Windows adopta las secciones 1, 3, 4, 6, 7, 9, 11, 12 y 13 de `C:\AI\ESTANDAR-COMUN-APPS.md`.

| Sección | Requisito | Estado y evidencia |
| --- | --- | --- |
| 1 | Pestañas con desplazamiento horizontal y contenido individual | Cumplido. La ventana muestra el buscador, la fila de pestañas y el contenido de la pestaña elegida. [Recorrido](evidence/M5-TEXTO-Y-ZOOM.md). |
| 1 | Descargas primero y pestañas comunes al final en el orden acordado | Cumplido. `renderSettings` declara Descargas primero, seguidas de las demás secciones propias. Las pestañas comunes conservan su orden desde Apariencia hasta Acerca de. |
| 1 | Aspecto común y grupos con encabezado | Comprobado en QuietDLP en ambos idiomas y modos. Descargas, Cola y red y Apariencia agrupan sus controles. El cotejo visual junto a las otras apps Quiet queda sin comprobar y Claude confirmó que no condiciona el cierre. |
| 1 | Conservar preferencias existentes | Cumplido para los ajustes Windows ya conectados. Las pruebas de almacenamiento cargan valores guardados, completan los ausentes con sus valores predeterminados y conservan los campos locales al importar. |
| 3 | Preparar y abrir un issue de error o sugerencia para Quiet115/QuietDLP | Cumplido. Windows aceptó abrir el enlace preparado y GitHub mostró el formulario de error con sus campos y la etiqueta `bug` usando un borrador sintético con el mismo destino. Claude aceptó la etiqueta `enhancement` para sugerencias. [Comentarios](evidence/M6-COMENTARIOS.md). |
| 3 | Mostrar los datos de diagnóstico, limitar la URL y ofrecer copia | Comprobado. Pasaron el límite de longitud y la comparación de los cuatro campos con el portapapeles real de Windows. |
| 4 | Lista de funciones con un título y una descripción breve por entrada | Cumplido en los recorridos probados. Las 36 entradas tienen título y descripción breve. La prueba los valida en ambos idiomas. El árbol de accesibilidad mostró los 36 elementos de lista con sus encabezados en las ventanas en inglés y español. |
| 6 | Comprobar al arrancar en frío y mostrar el aviso raíz de una nueva versión de la app | Parcial. La consulta de la app al arrancar busca la versión de Windows y alimenta el aviso al encontrar una candidata. Las pruebas usaron respuestas sintéticas. [Consulta](evidence/M1-M6-CONSULTA-APP.md). |
| 6 | Temporizador de 20 s, anillo, cierre, foco y acción de instalar | Temporizador, anillo, cierre y acción simulada comprobados en ventana. Instalación de distribución incumplida por falta de publicación Windows y clave pública. «Ver actualización» lleva a las notas. Claude trasladó el recorrido real a publicación, con control previo en M9. [Aviso](evidence/M6-AVISO-DE-ACTUALIZACION.md). |
| 6 | Forzar una actualización de prueba en dos idiomas y temas | Cumplido en copias aisladas. El aviso se comprobó en español con Obsidian y en inglés con Paper. La rotación de teléfono no aplica a Windows. [Aviso](evidence/M6-AVISO-DE-ACTUALIZACION.md). |
| 7 | Convertir las notas con un único analizador seguro | Cumplido en el núcleo. Los vectores incluyen títulos, listas, énfasis, enlaces, código y entrada dañada. |
| 7 | Mostrar las notas convertidas en Actualizaciones | Comprobado con una respuesta sintética. La consulta manual presenta las notas procesadas. El recorrido con una publicación Windows válida se verifica en publicación y se prepara en M9. [Consulta de la app](evidence/M1-M6-CONSULTA-APP.md). |
| 9 | Filtrar sobre las pestañas y saltar al ajuste | Cumplido en el recorrido probado. En la ventana, Enter abre el apartado del primer resultado, enfoca el ajuste y lo resalta. [Buscador y foco](evidence/M5-TEXTO-Y-ZOOM.md). |
| 9 | Registro único, búsqueda en inglés y español, acentos y ausencia de resultados | Cumplido para los ajustes conectados. La pantalla y el buscador usan `REGISTRY`. Pasaron los vectores compartidos con Android y las pruebas de resultados en varias pestañas. |
| 11 | Apartado de perfil con exportación e importación | Cumplido para ajustes. El selector Windows guardó un JSON y permitió revisar, cancelar y confirmar su importación. [Perfil](evidence/M6-EXPORTAR-PERFIL.md). |
| 11 | JSON versionado, límite, datos permitidos, campos desconocidos y restauración predeterminada | Cumplido para los ajustes conectados. Las pruebas rechazan archivos dañados, futuros o de más de 8 MB. El perfil deja fuera claves, sesiones y rutas locales. Los valores ausentes vuelven a su valor predeterminado. |
| 11 | Cubrir personalizaciones y copia opcional de historial y seguidos | Cumplido para M6. Cada colección se elige por separado. Pasaron las cuatro combinaciones de exportación, los avisos sobre novedades omitidas y el reintento de restauración tras un fallo de escritura. [Perfil](evidence/M6-EXPORTAR-PERFIL.md#aviso-sobre-novedades-pendientes) · [Editor](evidence/M6-EDITOR-DE-PALETAS.md). |
| 11 | Probar ida y vuelta en una instalación limpia y en ambos idiomas | Verificado para M6 con el ejecutable extraído y un perfil limpio. La ventana revisó el perfil en inglés y restauró el español, el historial y las páginas seguidas. Queda el ciclo tras instalar, asignado a M9. [Perfil y paletas](evidence/M6-EXPORTAR-PERFIL.md). |
| 12 | Interruptor de avisos, activo por defecto, independiente de la comprobación manual | Comprobado con respuestas sintéticas. Apagar el ajuste evita la consulta de arranque y el aviso. La consulta manual sigue disponible. La descripción del interruptor explica su efecto en ambos idiomas. [Consulta de la app](evidence/M1-M6-CONSULTA-APP.md). |
| 13 | Seguir el tema del sistema y elegir una paleta clara y otra oscura | Cumplido. Windows cambió el modo de aplicaciones de oscuro a claro y de vuelta a oscuro. QuietDLP pasó de Obsidian a Paper y volvió a Obsidian en la misma ventana. [Editor](evidence/M6-EDITOR-DE-PALETAS.md). |
| 13 | Wallpaper de Android | No aplica a Windows. Importar un perfil Android con Wallpaper usa una paleta predeterminada e informa en la vista previa. |

## Grupos y desplazamiento de pestañas

El registro asigna un grupo a cada ajuste de Descargas, Cola y red y Apariencia. La pantalla usa ese registro para los encabezados y los controles. El buscador conserva los identificadores de destino. Las 117 pruebas de interfaz comprobaron, entre otros casos, que cada ajuste visible aparece una vez y que SponsorBlock solo se agrupa en Avanzado.

En el release `52e4013d…e7b93ce` vi los grupos en las tres pestañas en inglés y pasé de Simple a Avanzado. Al abrir Features, la fila horizontal volvía al principio y ocultaba la pestaña activa. Repetí el recorrido con el release `de100a6c…4fa2033`. Features quedó visible y seleccionado, y la lista conservó sus 36 elementos. Pasaron la compilación y la inspección PE. Logs `spikes/evidence/m6-settings-groups-20261120.log`, `spikes/evidence/m6-settings-tabs-ui-20261120.log` y `spikes/evidence/m6-settings-tabs-release-20261120.log`.

## Apariencia en la ventana de prueba

2026-11-20. En español y con el tamaño de ventana mínimo, cambié Obsidian por Paper con el teclado. Activar «Seguir el modo del sistema» aplicó Obsidian en la sesión oscura de Windows. Al desactivar el seguimiento volvió Paper de inmediato. El archivo de ajustes aislado conservó `palette=paper`, con Obsidian y Paper como pareja oscura y clara. El SHA-256 de la cola quedó intacto. Release `79e744bf…118326`. El cambio se hizo en los ajustes de la app.

La lista queda abierta hasta completar las funciones y repetir sus recorridos pendientes.

El 22 de noviembre, desde la fila de pestañas en español, Fin activó «Acerca de» e Inicio regresó a «Descargas». El árbol de accesibilidad mostró el panel activo después de cada tecla. La copia cerró con código cero y conservó sus archivos de cola y ajustes. Ejecutable `29d22f84…58433`. [Prueba de ventana](evidence/M7-LECTURA-HISTORIAL-GRANDE.md#comparación-con-y-sin-historial--2026-11-22).

El 23 de noviembre, la interfaz real respondió a una secuencia simulada de cambios de preferencia claro, oscuro y claro con «Seguir el modo del sistema» activado. El fondo y la línea del separador cambiaron y recuperaron sus colores iniciales. El campo de enlace conservó el foco. Queda observar el cambio desde Windows con WebView2 abierto. Registro `spikes/evidence/m6-system-theme-dom-20261123.log`.

## Versión en Acerca de

28 de noviembre. El comando de estado ya entregaba la versión de Cargo. La primera prueba le dio `12.34.56` a la pantalla y esta mostró `0.1.0`. Ahora «Acerca de» usa la versión recibida, igual que el diagnóstico y el actualizador usan la versión compilada. La repetición mostró `QuietDLP 12.34.56` y el caso sin versión mostró `QuietDLP`. Registros `spikes/evidence/m6-about-version-red-20261128.log` y `spikes/evidence/m6-about-version-green-20261128.log`.

En la ventana de Windows de `936111d5…c38943`, Acerca de mostró la versión de Cargo `0.1.0`. Con movimiento reducido simulado en WebView2, el aviso de actualización conservó sus 20 segundos y su etiqueta accesible en español e inglés. El anillo avanzó en 20 pasos. El aviso permaneció al estrechar la ventana. Espacio lo cerró y devolvió el foco al botón de simulación. Las dos copias cerraron con código cero. Registros `spikes/evidence/m6-native-final-about-20261128.log` y `spikes/evidence/m6-native-final-about-paper-20261128.log`.

El portapapeles de Windows estaba ocupado al preparar el ensayo de copia de diagnóstico. La comprobación consultó solo si contenía datos.

## Correcciones de la Puerta 4

Claude confirmó el alcance de M6 y señaló los textos de Comentarios y la descripción del interruptor de avisos. Las pruebas reprodujeron los dos defectos y pasaron tras corregirlos. Pasaron también las 189 pruebas de JavaScript y herramientas. Registros `spikes/evidence/m6-common-copy-red-20261128.log`, `spikes/evidence/m6-common-copy-green-20261128.log` y `spikes/evidence/m6-common-copy-all-js-20261128.log`.

Tras la Puerta 4 quedaban la visualización del borrador en el navegador y el cambio del tema de Windows con la app abierta. El ensayo del perfil tras instalar se hace en M9. Los recorridos con la publicación Windows y la clave de distribución se hacen al publicar, después de M9.

4 de diciembre. Sebas confirmó que la prueba de actualizaciones en GitHub debe conservar el aviso temporal del estándar. La franja se muestra una vez por arranque en frío, dura 20 segundos, tiene un anillo y permite seguir usando la aplicación. Las notas siguen en Actualizaciones. La vista de producción ofrece «Ver actualización» hasta conectar la instalación firmada con el botón definido en el estándar. Pasaron las nueve pruebas del aviso. [Estándar común](../../../ESTANDAR-COMUN-APPS.md#6-aviso-de-actualización-disponible).

La compilación `cf1fa9e5…8850b` repitió la simulación en la ventana de Windows en español con Obsidian y en inglés con Paper. En ambos casos el anillo duró 20 segundos, avanzó en 20 pasos bajo movimiento reducido y el aviso se cerró con el teclado, devolviendo el foco al botón de simulación. Registros `spikes/evidence/m5-m6-final-notice-obsidian-20261204.log` y `spikes/evidence/m5-m6-final-notice-paper-20261204.log`.

## Comprobación final en Windows

7 de diciembre, Bogotá. En una copia aislada con «Seguir el modo del sistema», cambié temporalmente el modo de aplicaciones de Windows a claro y restauré «Oscuro». Observé los tres estados de QuietDLP en la misma ventana y confirmé que el modo de aplicaciones y el del sistema terminaron en oscuro. La copia cerró con código cero.

El formulario de incidencias de GitHub cargó en Brave con el título, el cuerpo y la etiqueta `bug` precargados. Abrí el enlace con datos sintéticos y cerré el borrador sin enviarlo. La prueba del 4 de diciembre había verificado por separado que QuietDLP entrega el enlace revisado a Windows.

La compilación `0ca74dc8…19cb` coincide con la que pasó `tools/check.ps1 -Shell` al cerrar M5 (567 pruebas de Rust y 195 de interfaz y herramientas). Los recorridos finales de M6 se completaron con esa compilación. La actualización desde el canal firmado se prueba al publicar, y la restauración de un perfil en la versión instalada pertenece a M9.
