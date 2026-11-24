# M6 · Editor de paletas

20 de noviembre de 2026, Bogotá. Apariencia permite crear, editar y retirar hasta 12 paletas propias. El editor ofrece Obsidian y Paper como punto de partida, acepta códigos de color y muestra cada color al lado de su campo. El texto necesita un contraste de al menos 7:1 sobre el fondo y la superficie para guardar una paleta. Las paletas importadas que QuietDLP ya admitía conservan el umbral de compatibilidad anterior de 4,5:1. El segundo acento viaja en el perfil portable.

Un guardado cambia la definición y las selecciones de tema en una sola escritura. Si el modo de la paleta cambia, la selección que queda incompatible vuelve a su valor predeterminado. Llegar al límite conserva las 12 paletas existentes. La prueba de fallo de escritura conservó en disco y en memoria los ajustes anteriores. Las pruebas de formatos conservaron una definición Android antigua, una definición incompatible sin selección y un campo desconocido.

En la ventana española del release `00db015b38e9743491e48ed190b8f4b301a00ca0d5492b6fcc5e2cafe95ed859`, escribí «Mar noche». QuietDLP rechazó el fondo blanco con la superficie oscura y mantuvo el borrador y el SHA-256 del archivo de ajustes. Cambié el fondo a `#101820` y guardé con Enter. La app aplicó la paleta y conservó el límite de cinco descargas.

En la copia inglesa del release final `06ed246a0170b85499ac57b30d29ab73211295bb46deb8d5c5ae24157a61fb3b`, el mismo identificador apareció elegido para el modo oscuro. Abrí el editor, probé la disposición al 200 % de zoom y guardé con Enter la edición clara «Day palette». El nombre cambió sin crear una segunda paleta. Los ajustes guardaron Day palette para el modo claro y Obsidian para el oscuro. Abrí la confirmación de retirada y cancelé con Escape. El archivo conservó su SHA-256. La retirada efectiva se comprobó en la prueba automatizada. Ambas ventanas cerraron con código cero.

Pasaron 383 pruebas de núcleo y motor, 48 nativas, 132 de interfaz y 21 de herramientas. También pasaron formato, Clippy, compilación offline en `target/verification-20261119` e inspección PE. Cotejé los 46 comandos de Tauri declarados y registrados. Todos comprueban que la ventana sea la principal y su origen sea empaquetado antes de realizar la acción. Registros `spikes/evidence/m6-palette-editor-full-20261120.log`, `spikes/evidence/m6-palette-editor-ui-final-20261120.log`, `spikes/evidence/m6-palette-editor-window-20261120.json` y `spikes/evidence/m6-palette-editor-ipc-20261120.json`.

Queda probar un cambio del tema de Windows con la app abierta, repetir el recorrido con Narrator y alto contraste, y probar el perfil completo desde una instalación limpia.

## Límite en el nombre

El 24 de noviembre la prueba de interfaz detectó que el cliente enviaba un nombre de 21 caracteres al intentar guardar. El editor ahora comprueba el mismo límite de 20 que el almacén, conserva el borrador y anuncia qué corregir. La prueba aceptó 20 caracteres que ocupan dos unidades UTF-16 cada uno.

En la ventana de Windows `93300bf0…af43ed` pulsé Enter con 21 caracteres. Se mostró el aviso como alerta y el campo conservó los 21 caracteres. Los ajustes seguían sin paleta propia. Corregí el nombre, guardé con Enter y el perfil conservó la nueva paleta al reabrir. Registros `spikes/evidence/m5-palette-name-red-20261124.log`, `spikes/evidence/m5-palette-name-green-20261124.log` y `spikes/evidence/m5-palette-name-window-20261124.log`.
