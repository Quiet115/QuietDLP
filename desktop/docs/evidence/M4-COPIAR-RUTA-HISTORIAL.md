# M4 · Copiar la ruta de un archivo terminado

2026-11-19. La acción aparece en Detalles para una descarga o conversión terminada que tenga una salida registrada como propia y ninguna publicación pendiente. El comando nativo recibe el identificador del trabajo. Recupera la ruta del historial y verifica el tamaño, SHA-256 y la identidad del archivo cuando el volumen la proporciona. En volúmenes de identidad limitada, la coincidencia de contenido sirve para esta operación de lectura. Abrir, seleccionar en el Explorador y enviar a la Papelera requieren sus propias comprobaciones.

El portapapeles recibe texto después de verificar el archivo. La operación se inicia con el clic o la activación por teclado en el botón. Una verificación fallida presenta un aviso y la operación de copia queda sin contenido. El diálogo muestra el resultado en inglés o español. Se usa la representación de texto pendiente prevista por la API de portapapeles asíncrona. [Especificación de W3C](https://www.w3.org/TR/clipboard-apis/).

La regresión de cola comprobó una ruta válida, un trabajo desconocido, un archivo ausente y una sustitución con los mismos bytes e identidad distinta. Los dos últimos casos fueron rechazados. El historial y la secuencia permanecieron iguales. La interfaz probó la disponibilidad de la acción, el aviso de éxito y el rechazo del contenido que habría recibido el portapapeles. Pasaron `tools/check.ps1 -Shell`, 370 pruebas Rust ordinarias, 38 nativas, 110 de interfaz y 19 de herramientas. Formato, Clippy, release e inspección PE correctos. Log `spikes/evidence/m4-copy-output-path-check.log`.

En la ventana de Windows se abrió el Historial aislado en español. La acción «Copiar ruta del archivo» se mostró en Detalles. Se apartó temporalmente el MP4 sintético, se invocó la acción y apareció el aviso de archivo movido o cambiado dentro del diálogo. Se devolvió el vídeo a su ruta y su SHA volvió a coincidir con el original. El caso positivo de escritura quedó comprobado con el adaptador simulado.

## Portapapeles real de Windows

8 de diciembre. Abrí desde Windows la compilación x64 `b15d09f1…3dd6f` con el historial aislado de 5.004 filas. En Detalles de `group-a.mp4`, «Copiar ruta del archivo» mostró «Ruta del archivo copiada». Pegué con Ctrl+V en el buscador del historial y cotejé el valor completo con la ruta esperada. Coincidió, incluido el prefijo de ruta extendida `\\?\`. La huella SHA-256 del vídeo coincidió antes y después. Cerré la ventana de prueba. Queda verificar una ruta remota autorizada.

## Ruta UNC a través de SMB

9 de diciembre. La cola publicó un archivo sintético en la carpeta de ensayo a través del recurso existente de Windows en bucle invertido. La reapertura devolvió la ruta UNC extendida. Al cambiar los bytes, el comando rechazó copiar la ruta. Volvió a verificarla después de restaurar el contenido en el mismo archivo. La prueba de JavaScript confirmó que el adaptador entrega la cadena completa al portapapeles.

En la copia instalada `a2a21300…d01e2`, «Copy file path» mostró «File path copied». Ctrl+V en el buscador devolvió la ruta completa, incluidos `\\?\UNC\`, los espacios y la `í` del directorio. El archivo se pudo leer por ambas rutas y sus huellas coincidieron. Este recorrido usa SMB real en el mismo equipo. A18 queda verificada con el ensayo local previo y el de ruta UNC. Registros `spikes/evidence/m7-unc-queue-20261209.log` y `spikes/evidence/m8-mimalloc-native-and-uninstall-20261209.json`.
