# M4 · Mostrar el archivo en el Explorador

2026-11-19. Desde Detalles, la acción usa el identificador del trabajo para recuperar una salida terminada y registrada como propia. Antes de abrir el Explorador, mantiene abiertos el archivo y su carpeta y comprueba identidad, tamaño y SHA-256. Un archivo ausente, reemplazado o sin identidad fuerte devuelve un aviso. La copia de una ruta conserva su política de solo lectura. La selección usa `SHParseDisplayName` y `SHOpenFolderAndSelectItems` sin pasar la ruta a un intérprete. [Referencia de Microsoft](https://learn.microsoft.com/en-us/windows/win32/api/shlobj_core/nf-shlobj_core-shopenfolderandselectitems).

La prueba de cola rechazó tanto el archivo ausente como su sustituto de bytes idénticos. La prueba de interfaz comprobó que el botón aparece en español e inglés cuando existe una salida propia terminada. `tools/check.ps1 -Shell` pasó con 370 pruebas Rust ordinarias, 38 nativas, 110 de interfaz y 20 de herramientas, formato, Clippy, compilación e inspección PE. Log `spikes/evidence/m4-reveal-output-final.log`.

En Windows, desde el Historial de `test-data/local-consent-gui-20261119`, la acción abrió el Explorador en `outputs` y seleccionó el vídeo sintético `local-consent [local-consent].mp4`. La huella del archivo coincidió con la fuente. Quedan por verificar las rutas largas y de red en el Explorador.

## Abrir un archivo desde el historial

QuietDLP envía a la aplicación asociada en Windows un archivo multimedia local que figura como salida terminada. La operación recibe el ID del trabajo. Reutiliza la comprobación de identidad, SHA-256 y tamaño que usa el Explorador, y mantiene abiertos el archivo y su carpeta durante la llamada. La apertura admite una lista de extensiones de audio, vídeo e imagen, y rechaza el encabezado de un ejecutable. El comando usa el verbo `open` de Windows. [ShellExecuteW](https://learn.microsoft.com/es-es/windows/win32/api/shellapi/nf-shellapi-shellexecutew).

La prueba con un abridor simulado confirmó la ruta del MP4 registrado y el bloqueo contra reemplazo durante la llamada. Las variantes con extensión no admitida, encabezado de ejecutable, ID desconocido y copia con bytes iguales e identidad distinta se rechazaron antes de llamar al abridor. También pasó la regresión del Explorador. Pasaron las 115 pruebas de interfaz, incluidas las de «Abrir archivo» en ambos idiomas. Quedan el recorrido con una aplicación multimedia real y la acción de enviar a la Papelera.

Pasaron 44 pruebas nativas, Clippy y la inspección del ejecutable Windows. La compilación reutilizó `target` y escribió el release de 21.921.792 bytes en la misma carpeta de verificación. SHA-256 `3a767517850c9de1213fdfc1a266b706e7479728b29f7f5ade9084a037779b1b`. Logs `spikes/evidence/m4-history-open-20261119.log`, `spikes/evidence/m4-history-open-ui-20261119.log` y `spikes/evidence/m4-history-open-release-20261119.log`.

En el release `3327c6b0…f9ec086`, pulsé «Abrir archivo» sobre el MP4 sintético de `test-data/local-consent-gui-20261119`. El botón recibió el clic. No apareció una ventana de reproducción durante la observación. La app cerró con código cero y se mantuvieron los hashes del MP4, la cola y los ajustes. La reproducción en Windows sigue sin confirmar.

La primera batería encontró una prueba intermitente del ejecutable sintético. Cerrar su tubería de salida reprodujo un pánico que podía aparecer como un diagnóstico espurio. El arnés ahora trata el cierre esperado de la tubería sin emitir ese diagnóstico. El ensayo directo terminó con código cero y cero diagnósticos. Pasaron las nueve pruebas de proceso y la batería completa. El cambio del arnés está en `1ac9727`.

## Apertura en el reproductor de Windows

20 de noviembre de 2026, 23:02 Bogotá. Abrí el MP4 sintético de 6 s desde Historial → Detalles → Abrir archivo, en la copia aislada de QuietDLP. Windows abrió Reproductor multimedia con el título «red (video)». Vi el cuadro rojo al comienzo y el azul tras mover el control al segundo 4. La prueba confirma la apertura y la decodificación de imágenes en ese reproductor. No medí el audio.

La app cerró con código cero. El vídeo, la cola y los ajustes conservaron sus SHA-256 iniciales. Registro local spikes/evidence/m4-native-player-files-20261120.json. Quedan la Papelera y las rutas largas y de red en el Explorador.

## Ruta local de 318 caracteres

20 de noviembre de 2026, 23:14 Bogotá. Preparé una copia del vídeo sintético en dos carpetas anidadas y verifiqué su identidad NTFS. Desde Historial → Detalles → Mostrar en el Explorador, el entorno restringido devolvió acceso denegado. La ruta larga sí se resolvió en la prueba de análisis del shell.

En la repetición autorizada, el Explorador mostró la carpeta de prueba, el nombre «vídeo sintético.mp4» y «1 item selected». Cerré ambas ventanas y QuietDLP salió con código cero. La cola y el vídeo conservaron su SHA-256. Se verificó esta ruta local. Queda el recorrido con una ruta de red. Registros locales m4-long-explorer-fixture-20261120.json, m4-long-explorer-shell-20261120.json y m4-long-explorer-final-20261120.json.
