# M5 · Interfaz principal de Windows

**Cerrado el 7 de diciembre de 2026.** El recorrido de Windows y la batería completa pasaron. [Comprobación final](#comprobación-final-en-windows).

27 de noviembre de 2026. Revisión de cierre abierta. El recorrido de la ventana con datos aislados usó `c90043b3…27f47`. El puente de ensayo leyó el contenido de WebView2 y envió las teclas a esa copia de QuietDLP.

| Recorrido | Resultado | Pendiente |
| --- | --- | --- |
| Teclado y confirmaciones | Tab pasó del selector de modo a Ajustes y luego a Enlace multimedia. Espacio activó Avanzado. La confirmación de acceso local enfocó Cancelar. Escape devolvió el foco al campo y conservó la cola. | Teclado comprobado. Narrator, alto contraste y escalado global de Windows se verifican en M7. |
| Descarga y navegación | Simple, Avanzado y un grupo guardaron cuatro vídeos sintéticos con la huella del original. Sebas comprobó Ctrl+V y el arrastre desde Brave hacia la ventana normal de Windows. Las pruebas de interfaz verificaron que Varios enlaces y Siguiendo reciben el enlace en su propio formulario. | Comprobado. |
| Historial | La ventana filtró 5.000 filas y devolvió solo la coincidencia. La respuesta visible se observó a los 72 ms en el recorrido que completó ambas descargas. La cifra incluye el mecanismo de comprobación de la prueba. | Repetición en la candidata instalada, M9. |
| Diálogos de archivos y descarga | Se comprobaron el selector de conversión, el recorte, SRT en dos idiomas, formatos de audio y fotos. La ventana mostró los fotogramas de una fuente HTTPS. En el diálogo de Papelera, Escape conservó el vídeo y la confirmación posterior movió solo el vídeo de prueba autorizado. [Conversión](evidence/M7-PARIDAD.md) · [Recorte](evidence/M4-M5-RECORTE.md) · [SRT](evidence/M4-M5-SUBTITULOS-CAPITULOS.md). | Comprobado en la ventana de desarrollo. |
| Bandeja, protocolo y cierre | Sebas comprobó «Abrir QuietDLP» y «Salir» desde la bandeja. La captura de la descarga al 11 % muestra el progreso en el icono de la barra de tareas. La ventana recibió una URI `quietdlp://` desde otra instancia. El nuevo ajuste de la X se comprobó en Windows. [Bandeja](evidence/M1-M5-BANDEJA.md). | Invocar el protocolo registrado por el instalador pertenece a M9. |
| Diseño visual | La ventana de Windows mostró las opciones a la derecha de la Cola y el Historial en apaisado y la lista en una columna al estrechar la ventana. Se comprobaron ambos temas, distintos tamaños, el foco y los colores forzados de WebView2. [Recorrido visual](evidence/M5-VISTA-VERTICAL.md#división-lateral-en-apaisado). | Sin pendientes de diseño. Sebas lo aprobó el 28 de noviembre. |

Registros `spikes/evidence/m5-native-window-repeat-20261127.log` y `spikes/evidence/m5-native-two-modes-repeat-20261127.log`. [Estado del proyecto](../ESTADO.md).

La compilación final `d27c0c03…e2ba14` pasó la comprobación visual en ambos temas y colores forzados. Repitió los recorridos de teclado y descarga y volvió a filtrar las 5.000 filas. El ensayo del grupo conservó las 5.004 filas al cerrar. Registros `spikes/evidence/m5-native-protocol-close-20261127.log`, `spikes/evidence/m5-native-group-20261127.log` y `spikes/evidence/m5-windows-paste-20261127.log`. [Formulario, opciones y cola](evidence/M5-ESPACIADO-BARRA.md#formulario-opciones-y-cola).

La suite completa de esta misma compilación pasó con 544 pruebas Rust, 184 de JavaScript y herramientas, formato, Clippy e inspección PE. Registro `spikes/evidence/quietdlp-final-visual-shell-20261127.log`.

En el ensayo posterior de bandeja se comprobó la visibilidad del mismo identificador de ventana de Windows antes de cerrar, después de ocultarse y tras la segunda instancia. El seguimiento sintético permaneció local y la cola mantuvo las 5.000 filas iniciales. Registro `spikes/evidence/m5-native-tray-window-handle-20261127.log`.

En la ventana de Windows, el diálogo de Papelera abrió con foco en Cancelar. Escape conservó el vídeo, su huella y los dos resultados de descarga. El ensayo posterior con `9fa9b2cf…5586d` esperó confirmación antes de mover el archivo sintético. Al vencer la espera cerró con código cero y dejó ambos vídeos en la carpeta de prueba. Registros `spikes/evidence/m5-windows-recycle-cancel-verified-20261127.log` y `spikes/evidence/m5-closing-window-20261126-dICZd3.json`.

28 de noviembre. Abrí la misma carpeta de prueba con `334c94b0…62d42`. El diálogo volvió a enfocar Cancelar y mostró el nombre del archivo sintético autorizado. Confirmé desde la ventana. La Papelera de Windows contiene el archivo de 117.320 bytes y su SHA-256 coincide con el original. Se conservaron las 5.002 entradas de historial y el otro vídeo con la misma huella. La primera aserción comparó estados de antes y después de la limpieza de un temporal al abrir. Comparé después el guardado anterior a la confirmación con el final y las otras 5.001 entradas eran idénticas. Registro `spikes/evidence/m7-authorized-recycle-verified-20261128.json`.

Tras ajustar la vista previa de recorte, `tools/check.ps1 -Shell` volvió a pasar con 544 pruebas de Rust y 184 de JavaScript y herramientas. La compilación `9fa9b2cf…5586d` pasó también la revisión del separador en ambos temas, a tamaño mínimo y con colores forzados. Al desplazar las opciones, la cola mantuvo su posición y el selector quedó legible en los cinco casos. Registros `spikes/evidence/quietdlp-m5-frames-final-shell-20261127.log` y `spikes/evidence/m5-final-layout-{after,paper}-20261127.log`.

## Vista vertical

27 de noviembre. Sebas pidió corregir la ventana en vertical. La disposición en una columna está hecha y comprobada en `8179173e…1090c`. [Detalle y límites](evidence/M5-VISTA-VERTICAL.md). La apaisada no cambió en ese paso salvo el orden del formato de audio.

## Puerta 3

28 de noviembre. Sebas aprobó el diseño sobre la compilación de desarrollo de `535d2b9`, con las secciones de siempre y el formulario de descarga solo en la Cola. M5 sigue abierto por los demás pendientes de la tabla.

4 de diciembre. El interruptor muestra «Simple» y «Avanzado» y permite cambiar de modo con clic, Espacio o Enter. El estado accesible, el foco, la vista y el ajuste persistido se comprobaron en el ejecutable `cf1fa9e5…8850b`. En español y en inglés, a 1.120 y 400 px y con las paletas Obsidian y Paper, el control quedó visible y la cabecera no generó desbordamiento. Registros `spikes/evidence/m5-m6-final-switch-obsidian-20261204.log` y `spikes/evidence/m5-m6-final-switch-paper-20261204.log`. El ensayo de pegado no confirmó el enlace en el campo. Siguen pendientes el arrastre entre aplicaciones y las acciones del icono de bandeja y la barra de tareas.

La hoja de estilos mantiene el texto base de Simple a 16 px y usa un rango de 14 a 16 px para los controles de Avanzado. El interruptor mantiene sus 16 px en ambos modos. Un ensayo local en Edge midió la hoja de estilos a 1.120, 700, 400 y 320 px, incluido el texto de ayuda de audio. La compilación Windows posterior completó la inspección PE x64. Queda repetir el recorrido visual en esa última ventana. Registros `spikes/evidence/m5-responsive-type-local-20261204.log` y `spikes/evidence/m5-responsive-type-final-release-20261204.log`.

Con la hoja final se añadió el caso de 240 px. Los controles de cabecera quedaron dentro de la ventana y sin solapamiento en los cinco anchos. La interfaz también admite pegar un único enlace desde fuera de un campo de texto. Un ensayo con la interfaz cargada en Edge pegó un enlace de ensayo desde Historial, abrió Cola, enfocó Enlace multimedia y dejó la cola vacía. El texto común y el pegado en un campo de edición conservaron su comportamiento. Sigue pendiente el portapapeles de Windows de extremo a extremo con la nueva compilación. Registros `spikes/evidence/m5-paste-browser-20261204.log` y `spikes/evidence/m5-paste-and-ui-tests-20261204.log`.

La compilación que incluye tanto el ajuste de 240 px como el pegado pasó la inspección PE x64. SHA-256 `0f6fadad217d3f8404e41356482f3224392ae52fb0e001ec8c6863f66b89f906`. Registro `spikes/evidence/m4-m5-accepted-and-paste-release-20261204.log`.

En el segundo intento con la aplicación Windows, la herramienta no pudo activar la ventana aislada. Se cerró la copia de prueba y el portapapeles quedó intacto. Sigue pendiente verificar Ctrl+V en la aplicación.

4 de diciembre, prueba de la tarde. Esta vez la ventana aislada sí respondió al teclado y al ratón. Seleccioné y copié un enlace sintético, vacié el campo y pulsé Ctrl+V desde Historial. Historial siguió visible. También probé copiar y pegar en el propio campo de enlace. Ctrl+A y Supr funcionaron y el campo siguió vacío al pegar. La lectura de control del portapapeles tampoco confirmó el texto sintético. La prueba no distingue entre una copia fallida y un fallo de pegado. La segunda copia se cerró normalmente y la carpeta de salidas siguió vacía.

5 de diciembre. La prueba en Edge reprodujo que soltar un enlace sobre una confirmación abierta cambiaba de Historial a Cola. Con la corrección, el diálogo conserva el foco y el enlace soltado queda descartado. Al cerrar el diálogo, el mismo evento lleva a Cola, conserva la dirección completa con parámetros y enfoca Enlace multimedia. La cola queda vacía. Pasaron también las 194 pruebas de interfaz y herramientas. Registros `spikes/evidence/m5-drop-dialog-red-20261205.log` y `m5-drop-dialog-green-20261205.log`.

La capa nativa recuperó y serializó las 5.000 filas sintéticas conservando el almacén. Cargué esa misma respuesta en la interfaz de prueba. Historial mostró las 5.000 tareas y la búsqueda «0427» dejó una sola coincidencia. La interfaz se ejecutó en Edge con tiempo virtual. Registros `spikes/evidence/m5-drop-dialog-5000-20261205.log` y `m5-drop-dialog-history-browser-20261205.log`.

En Windows, abrí un archivo sintético en el Bloc de notas, seleccioné el único enlace, pulsé Ctrl+C y abrí Historial en la copia aislada de QuietDLP. La herramienta detuvo Ctrl+V al detectar actividad de la persona que usaba el equipo. Quedan comprobar el pegado, el arrastre entre aplicaciones, el menú del icono de bandeja y el indicador visible en la barra de tareas.

La compilación x64 de la corrección pasó la inspección PE. SHA-256 `5ad0055c1c012e61082aecc413769947b742d51bfeba5247108dee850bedcbdb`. El primer intento encontró bloqueado el ejecutable que se había abierto para probar el pegado. El segundo pasó al cerrarse la copia aislada, que dejó la carpeta de salida vacía. Registros `spikes/evidence/m5-drop-dialog-release-retry-20261205.log`, `spikes/evidence/m5-drop-dialog-pe-20261205.json` y `spikes/evidence/m5-native-close-integrity-20261205.json`.

5 de diciembre, 22:03 Bogotá. Repetí Ctrl+V desde Historial y dentro de su buscador con un enlace sintético del Bloc de notas. Como control, el propio Bloc de notas mantuvo «Pegar» deshabilitado después de seleccionar el enlace y copiarlo tanto por teclado como desde «Edición». El resultado de QuietDLP sigue sin aislarse del portapapeles de la sesión. Cerré ambas ventanas de prueba y QuietDLP terminó con código cero y sin archivos de salida. Siguen pendientes el pegado desde otra aplicación, el arrastre entre ventanas, las acciones «Abrir» y «Salir» del icono de bandeja y el progreso visible en la barra de tareas.

Tras la corrección de M4, repetí con el código actual la prueba nativa que recupera y serializa 5.000 entradas sintéticas del historial. Pasó con el almacén intacto. Registro `spikes/evidence/m5-history-recheck-20261205.log`.

7 de diciembre. La ventana x64 `09b508e5…9473` repitió el teclado, el retorno del foco al cancelar, las descargas Simple y Avanzado, el grupo, la entrega desde una segunda instancia y el cierre normal. Conservó cuatro salidas sintéticas y 5.000 filas de Historial. El recorrido automatizado observó la coincidencia del filtro a los 34 ms, incluido su mecanismo de comprobación. En Edge, la confirmación abierta volvió a conservar el foco ante pegado y arrastre, y la cola permaneció vacía al aceptar el enlace después de cerrarla. El portapapeles real estaba ocupado y quedó sin cambio. Siguen pendientes los gestos entre aplicaciones y las comprobaciones visuales del menú de bandeja y la barra de tareas. Registros `spikes/evidence/m5-group-window-20261207.log` y `m5-drop-dialog-repeat-20261207.log`.

## Comprobación final en Windows

7 de diciembre, Bogotá. Sebas confirmó Ctrl+V y el arrastre desde Brave al abrir la copia aislada desde Windows. Ctrl+V pasó de Historial a Cola fuera del buscador y conservó el foco y el texto al pegar dentro. La prueba de interfaz posterior comprobó que Varios enlaces añade el enlace al borrador, el campo de lista de reproducción conserva su destino y Siguiendo recibe la dirección en su formulario. La cola permaneció vacía.

Una captura de la descarga de prueba de MDN al 11 % mostró el progreso debajo del icono de QuietDLP. Sebas confirmó que «Salir» cerró la app y retiró el icono. En la compilación `0ca74dc8…19cb`, comprobé que la X ocultó la ventana y conservó su identificador. Sebas confirmó que «Abrir QuietDLP» desde el icono restauró la ventana.

En Ajustes → Apariencia → Integración con Windows, «Al pulsar la X» permite cerrar, minimizar a la barra de tareas o usar el ajuste de bandeja. Las pruebas de Windows comprobaron el cierre con código cero, la minimización y el guardado de la preferencia. «Usar el ajuste de bandeja» conserva el comportamiento anterior para las preferencias existentes. La revisión de la candidata instalada y su protocolo pertenece a M9.

`tools/check.ps1 -Shell` terminó con código cero después de cerrar la copia aislada. Pasaron 567 pruebas de Rust, 195 de interfaz y herramientas, formato, Clippy, compilación e inspección del ejecutable x64. Registro `spikes/evidence/m5-cierre-shell-final-20261207.log`. SHA-256 `0ca74dc866423bbf7c120fc7e4ea0559b45bd9a111c07fd81e398ad5672319cb`, igual al ejecutable usado para reabrir desde la bandeja.
