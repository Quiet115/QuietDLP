# M6 · Requisitos del estándar común

Revisión del 19 de noviembre de 2026. El plan de QuietDLP para Windows adopta las secciones 1, 3, 4, 6, 7, 9, 11, 12 y 13 de `C:\AI\ESTANDAR-COMUN-APPS.md`. Los estados describen la revisión local del código y las pruebas citadas.

| Sección | Requisito | Estado y evidencia |
| --- | --- | --- |
| 1 | Pestañas con desplazamiento horizontal y contenido individual | Cumplido. La ventana muestra el buscador, la fila de pestañas y el contenido de la pestaña elegida. [Recorrido](evidence/M5-TEXTO-Y-ZOOM.md). |
| 1 | Descargas primero y pestañas comunes al final en el orden acordado | Cumplido. `renderSettings` declara Descargas primero, seguidas de las demás secciones propias. Las pestañas comunes conservan su orden desde Apariencia hasta Acerca de. |
| 1 | Aspecto común y grupos con encabezado | Parcial. Los controles reutilizan las mismas etiquetas y componentes. Varias pestañas aún presentan los ajustes en una lista plana. |
| 1 | Conservar preferencias existentes | Cumplido para los ajustes Windows ya conectados. Las pruebas de almacenamiento cargan valores guardados, completan los ausentes con sus valores predeterminados y conservan los campos locales al importar. |
| 3 | Preparar un issue de error o sugerencia para Quiet115/QuietDLP | Parcial. Comentarios prepara y revisa la URL del repositorio y permite copiarla. Falta abrir el navegador desde la app bajo una acción expresa. [Comentarios](evidence/M6-COMENTARIOS.md). |
| 3 | Mostrar los datos de diagnóstico, limitar la URL y ofrecer copia | Parcial. El diagnóstico usa versión, Windows, arquitectura e idioma. La arquitectura ocupa el lugar del modelo de dispositivo. Pasaron la comprobación de longitud y la prueba con portapapeles simulado. Quedan cotejar esa adaptación y probar el portapapeles real. |
| 4 | Lista de funciones con un título y una descripción breve por entrada | Cumplido en el recorrido probado. Las 36 entradas tienen título y descripción breve. Pasaron 116 pruebas de interfaz, incluida la validación en ambos idiomas. En la ventana en español, el árbol de accesibilidad mostró los 36 elementos de lista con sus encabezados. |
| 6 | Comprobar al arrancar en frío y mostrar el aviso raíz de una nueva versión de la app | Pendiente. La comprobación conectada se refiere al motor de descargas. El actualizador de la aplicación aún no alimenta el aviso. |
| 6 | Temporizador de 20 s, anillo, cierre, foco y acción de instalar | Parcial. Pasó la función que calcula el tiempo restante. Falta conectar el aviso y comprobar sus controles y accesibilidad en ventana. |
| 6 | Forzar una actualización de prueba en dos idiomas y temas | Pendiente. Falta conectar la opción de prueba al aviso de la app. La rotación de teléfono no aplica a Windows. |
| 7 | Convertir las notas con un único analizador seguro | Cumplido en el núcleo. Los vectores incluyen títulos, listas, énfasis, enlaces, código y entrada dañada. |
| 7 | Mostrar las notas convertidas en Actualizaciones | Pendiente. La pestaña aún no recibe las notas de una versión de la app. |
| 9 | Filtrar sobre las pestañas y saltar al ajuste | Cumplido en el recorrido probado. En la ventana, Enter abre el apartado del primer resultado, enfoca el ajuste y lo resalta. [Buscador y foco](evidence/M5-TEXTO-Y-ZOOM.md). |
| 9 | Registro único, búsqueda en inglés y español, acentos y ausencia de resultados | Cumplido para los ajustes conectados. La pantalla y el buscador usan `REGISTRY`. Pasaron los vectores compartidos con Android y las pruebas de resultados en varias pestañas. |
| 11 | Apartado de perfil con exportación e importación | Cumplido para ajustes. El selector Windows guardó un JSON y permitió revisar, cancelar y confirmar su importación. [Perfil](evidence/M6-EXPORTAR-PERFIL.md). |
| 11 | JSON versionado, límite, datos permitidos, campos desconocidos y restauración predeterminada | Cumplido para los ajustes conectados. Las pruebas rechazan archivos dañados, futuros o de más de 8 MB. El perfil deja fuera claves, sesiones y rutas locales. Los valores ausentes vuelven a su valor predeterminado. |
| 11 | Cubrir personalizaciones y copia opcional de historial y seguidos | Parcial. La app conserva las definiciones de paletas personales y avisa si necesita sustituir una selección. Quedan su editor y aplicación, y la restauración conjunta de historial y seguidos. |
| 11 | Probar ida y vuelta en una instalación limpia y en ambos idiomas | Parcial. El recorrido en español pasó en una ventana aislada. Las pruebas automatizadas cubren ambos idiomas. Queda una instalación limpia y el recorrido en inglés. |
| 12 | Interruptor de avisos, activo por defecto, independiente de la comprobación manual | Parcial. El ajuste se guarda y es independiente del interruptor del motor. Falta aplicarlo al aviso y conectar la comprobación manual de la app. |
| 13 | Seguir el tema del sistema y elegir una paleta clara y otra oscura | Parcial. La interfaz reacciona a cambios de `prefers-color-scheme`. Obsidian y Paper son las predeterminadas y se puede elegir entre las incluidas. Pasaron los contrastes y las pruebas de selección. Quedan las paletas propias y el cambio en ventana. |
| 13 | Wallpaper de Android | No aplica a Windows. Importar un perfil Android con Wallpaper usa una paleta predeterminada e informa en la vista previa. |

La lista queda abierta hasta completar las funciones y repetir sus recorridos pendientes.
