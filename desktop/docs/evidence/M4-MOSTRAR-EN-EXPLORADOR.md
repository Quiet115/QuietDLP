# M4 · Mostrar el archivo en el Explorador

27 de noviembre. Pasó `windows_shell_recycles_a_verified_history_file_and_reopens_the_result` con un archivo sintético. El Shell retiró la salida de su ubicación, el original quedó intacto y la cola reabierta conservó la marca de la Papelera. Queda la aceptación desde la ventana. Registro `spikes/evidence/m4-shell-recycle-20261127.log`.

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

## Enviar una salida registrada a la Papelera

El 22 de noviembre conecté la acción de Historial a la Papelera de Windows. El usuario confirma el archivo en Detalles. QuietDLP abre la carpeta de origen y comprueba la identidad y el SHA-256 del archivo mediante un identificador que comparte eliminación. Registra el intento antes de llamar al Shell y coteja la identidad que devuelve. Conserva el historial y deja una revisión manual si la identidad difiere o el intento queda interrumpido. Un archivo que ocupó la misma ruta con los mismos bytes y otra identidad no llega al Shell.

Windows trasladó un archivo sintético registrado y la cola reabrió con la fila marcada como enviada. La prueba de identidad devuelta distinta dejó la fila en revisión y rechazó repetir la operación. Se conservó el archivo original del que se generó la copia de ensayo. El uso de la ruta original permite que Windows conserve su ubicación para Restaurar. Queda ejecutar ese paso y recorrer el diálogo con teclado en la aplicación. [Operación de Windows](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-itransfersource-recycleitem).

El Shell toma una ruta. Un programa con acceso de escritura a la carpeta puede cambiarla durante el traslado. En ese caso la comprobación posterior puede exigir revisión. Registros `spikes/evidence/m4-recycle-review-green-20261122.log`, `spikes/evidence/m4-recycle-windows-shell-20261122.log` y `spikes/evidence/m4-recycle-ui-20261122.log`.

### Cancelación en la ventana

En una copia aislada del ejecutable `973ae0ab…84b35`, Historial mostró una fila sintética. Abrí Detalles y luego «Enviar a la Papelera». La confirmación mostró el nombre del archivo, los botones en español y la explicación sobre Restaurar. Escape cerró la confirmación y dejó abiertos los detalles. El vídeo y la cola conservaron sus SHA-256. El primer proceso alcanzó el tiempo máximo tras pulsar el cierre de la ventana. Al reabrir el mismo perfil, Alt+F4 cerró con código cero. Queda comprobar el botón que recibe el foco, completar la acción desde la ventana y probar Restaurar. Registro `spikes/evidence/m5-recycle-confirmation-escape-20261122.json`.

El 24 de noviembre, con `1dcb0799…24cc5`, el primer Tab desde la confirmación mostró el contorno en «Enviar a la Papelera». Mayús+Tab volvió a «Cancelar». Pulsé Enter con el contorno visible en Cancelar y permaneció abierta la ventana de Detalles. El vídeo sintético, la fila y los ajustes conservaron su contenido. Queda confirmar el traslado desde la ventana. Registro `spikes/evidence/m5-recycle-keyboard-window-20261124.log`.

### Verificar un original restaurado

El 23 de noviembre, el Shell movió un archivo sintético a la Papelera. La prueba encontró el mismo archivo mediante su ruta exacta en el espacio de nombres de la Papelera y cotejó su identidad antes de ejecutar Restaurar. Windows lo devolvió a su carpeta original con la misma identidad y los mismos bytes. Registro `spikes/evidence/m4-restored-shell-namespace-20261123.log`. [Operación de la Papelera](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-itransfersource-recycleitem) · [Comando del Shell](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-icontextmenu-invokecommand).

El historial mantiene el estado «En la Papelera» hasta que el usuario elige «Comprobar restauración» en Detalles. QuietDLP comprueba la identidad y el SHA-256 del original bajo el bloqueo de la carpeta. Cuando coincide, guarda el cambio de estado y devuelve las acciones del archivo. En la regresión, un archivo ausente, una copia con iguales bytes y el original modificado mantuvieron el estado previo. La restauración simulada del original recuperó las acciones al reabrir. Registro `spikes/evidence/m4-restored-history-20261123.log`.

La primera ventana de prueba mostró la explicación pero omitió el botón. La representación que recibe la interfaz oculta el archivo cuando está en la Papelera. El modelo de interfaz usa ahora el estado de la fila para mostrar «Comprobar restauración». En una copia aislada marcada como reciclada y con el original presente, el botón devolvió «Abrir archivo» y las demás acciones, anunció el éxito y guardó el nuevo estado. El archivo conservó su huella. Pasaron 516 comprobaciones de Rust y 174 de JavaScript. Registros `spikes/evidence/m4-restored-history-projected-red-20261123.log` y `spikes/evidence/m4-restore-history-window-20261123.json`.

### Repetición del 26 de noviembre

La prueba explícita con el archivo sintético de Historial devolvió `history_output_recycle_failed` al invocar el Shell. La repetición de la interfaz renderizada tampoco llegó a verificar la confirmación. Edge cerró sin entregar el resultado y Chrome terminó al arrancar su proceso auxiliar. El traslado desde la ventana sigue pendiente. Registros `spikes/evidence/m4-history-recycle-shell-20261126.log`, `spikes/evidence/m4-history-recycle-rendered-retest-20261126.log` y `spikes/evidence/m4-history-recycle-rendered-chrome-20261126.log`.
