# M9 · Reconstrucción del instalador de prueba

2026-11-19, Bogotá. `build-windows.ps1` verificó cinco motores y los 274 archivos de dependencias Rust del grafo Windows. Luego pasó `tools/check.ps1 -Shell` con 370 pruebas Rust ordinarias, 38 nativas, 110 de interfaz y 21 de herramientas. Pasaron formato, Clippy, compilación de release e inspección PE. Tauri CLI 2.12.4 y NSIS 3.13 generaron y volvieron a compilar la receta estabilizada mediante su flujo normal. Se reutilizaron herramientas y cachés existentes. El registro marcó `sourceDirty: true` por la edición preexistente de `docs/DESIGN.md` que está fuera de este encargo.

| Dato verificado | Resultado |
| --- | --- |
| Revisión de código | `eb72d378fd6262e49d125f90b8649ca59d8c9e08` |
| Instalador | `QuietDLP_0.1.0_x64-setup.exe` |
| Tamaño | 108956011 bytes, 103,91 MiB |
| SHA-256 | `ede583e5a108b3f9f8387728be8276a7925c0588065a105034eedb0f0b69edc9` |
| SHA-256 de la receta final | `0a7b755e026bd9f3b81dd6beaffb0868eb7b8c6e56482962b54f5ad7abe7284b` |

Se cotejaron tamaño y SHA-256 del instalador con su registro. La receta que se compiló contiene nueve entradas de licencias, incluidos los avisos nuevos de WebView2 y de los motores. Incluye su retirada del directorio de instalación y carece de la opción de borrar datos y de órdenes de borrado en AppData. La retirada conservando datos queda por probar sobre una instalación real. El paquete fijo de M2 conservó su SHA-256 anterior y su copia instalada sigue pendiente del ensayo manual.

El ensayo de publicación verificó los bytes del instalador y mantuvo `published: false`, `readyForPublication: false` y `--latest=false`. El paquete sigue siendo de prueba. Quedan la reproducción desde un entorno limpio, la extracción o instalación para comprobar recursos, la actualización desde una instalación anterior, el ciclo de desinstalación, la revisión de licencias y los demás criterios de M9.

El plugin oficial de actualización 2.14.1 probó este mismo instalador con una clave generada para el ensayo y un servidor de bucle invertido. Una integración explícita pasó en 27,87 segundos. Aceptó el artefacto válido y rechazó firma inválida, bytes alterados, transferencia truncada y versión sustituida. El ensayo mantuvo el instalador sin ejecutar. Logs `spikes/evidence/m9-rebuild-signature-20261119.log` y `spikes/evidence/installer-signature.json`.

Evidencias locales `spikes/evidence/m9-rebuild-20261119-1550.log` y `spikes/evidence/m9-rebuild-20261119-1550-proof.json`.

2026-11-20. Repetí el ensayo sobre el mismo paquete. Coinciden los 108.956.011 bytes y el SHA-256. Pasaron diez pruebas de integridad, etiqueta y conservación de datos en la receta de retirada. El caso de ensayo usa nueve criterios sin marcar para comprobar el bloqueo. El estado del proyecto registra M3 cerrado. El resultado volvió a indicar `published: false`, `readyForPublication: false` y `--latest=false`. Log `spikes/evidence/m9-dry-run-20261120.json`. Quedan el ciclo real y la comprobación desde un entorno limpio.

Repetí la planificación con el estado real de los hitos. Los ocho abiertos siguen bloqueando la publicación y M3 queda fuera de esa lista. El verificador volvió a cotejar el mismo instalador con su registro de la revisión `eb72d37`. El ejecutable de prueba de M5 se compiló por separado. Registro `spikes/evidence/m9-current-milestones-20261120.json`.

## Intento con la revisión `af41ec8` · 2026-11-20

Control posterior del 20 de noviembre. En el intento de compilar M6 volvió el error 32. Abrir para escritura `target/release/WebView2Loader.dll`, sin escribir bytes, devolvió ese mismo error. La copia equivalente en `target/verification-20261119/release` permitió abrir el identificador. En el código fijado de Tauri, esa etapa copia el cargador de WebView2 a la carpeta de salida al terminar los recursos. La prueba identifica el archivo ocupado. El error 623 de NSIS sigue pendiente por separado.

`build-windows.ps1` verificó los cinco motores y los archivos de 274 dependencias. Pasaron 574 pruebas. Una recompilación posterior del ejecutable encontró un archivo de salida ocupado y terminó con el error 32 de Windows. Reutilicé el release `91046b3e…c46393e`, que ya había pasado compilación, inspección y el recorrido de paletas. Tauri CLI volvió a generar la receta, pero Windows rechazó la ejecución de `makensis.exe` con el error 623.

Restauré el ejecutable completo desde la salida de Cargo que coincide con el SHA-256 probado. La inspección PE, los cinco motores y la DLL de WebView2 conservaron las huellas registradas. El instalador anterior y su firma de ensayo quedaron en su ruta, con los 108.956.011 bytes y el SHA-256 `ede583e5…69edc9`. La simulación cotejó esa copia y mantuvo los ocho hitos abiertos como bloqueo de publicación.

Un ensayo sin red verificó la firma anterior con la clave pública de prueba y comprobó la versión firmada `0.1.0`. Rechazó una copia truncada en memoria y otra con un byte alterado. Queda empaquetar la revisión actual en un entorno que pueda ejecutar NSIS y completar los ciclos de instalación, actualización y retirada. Registros `spikes/evidence/m9-rebuild-current-20261120.log`, `spikes/evidence/m9-bundle-current-20261120.log`, `spikes/evidence/m9-offline-signature-20261120.log` y `spikes/evidence/m9-after-blocked-rebuild-20261120.json`.

## Paquete actualizado en la carpeta de verificación

20 de noviembre de 2026, 22:12 Bogotá. Compilé la revisión dcccf74 en target/verification-20261119 y pasaron 589 pruebas ordinarias. El compilador de empaquetado viene de la copia verificada del archivo oficial NSIS 3.13. Se verificaron también el complemento fijado, los cinco motores empaquetados y la versión 2.12.4 de Tauri CLI. La compilación reutilizó la caché del proyecto. El árbol de trabajo conserva una edición preexistente de DESIGN.md.

La carpeta separada evitó el cargador de WebView2 que Windows mantenía ocupado. El empaquetador seguía devolviendo el error 623 en el entorno restringido. La ejecución autorizada de Tauri y NSIS generó el paquete preliminar y luego recompiló la receta estabilizada. Tauri aplicó por sí mismo la marca de paquete NSIS al ejecutable. No edité bytes a mano. La receta incluye cinco motores y nueve licencias. La comprobación del preprocesador confirmó que la receta de desinstalación conserva los datos.

| Dato verificado | Resultado |
| --- | --- |
| Instalador de prueba | QuietDLP_0.1.0_x64-setup.exe |
| Tamaño | 109.100.744 bytes |
| SHA-256 del instalador | de235c0e2e603d47d91a1009976e47f44afc785d1a46aee50fb74adf85ceeb9f |
| SHA-256 de la receta estabilizada | ccfdda72715ace67df97d5befebe395bf9c5fc9b2fdabff6c49386c832e874ce |
| SHA-256 de la app marcada por Tauri | 8d3e0c0e015cb25a55b80c0fb115c341f6bba320c7cf0d0a7029128438d11433 |

La verificación sin red aceptó la firma de actualización de prueba y la versión firmada 0.1.0. Rechazó el archivo truncado y el modificado. El paquete anterior conserva su SHA-256. El paquete nuevo sigue en target/verification-20261119/release/bundle/nsis. Quedan la inspección de archivos dentro del paquete, la instalación limpia, la actualización, la retirada y la reproducción en un entorno limpio. El lector de archivos incluido en Windows no reconoció el formato del instalador. La copia de M2 aún está instalada y queda pendiente su retirada manual.

Registros locales en spikes/evidence con prefijos m9-isolated-bundle, m9-isolated-stable y m9-isolated-offline-signature. El registro m9-isolated-build-20261120.json conserva revisión, tamaño, huellas y resultado.

Al retomar, repetí el ensayo sobre el instalador aislado. Volvió a coincidir el SHA-256 de los 109.100.744 bytes. Pasaron 16 pruebas de integridad, etiqueta, avisos y receta de empaquetado. Con el estado de hitos actual, el ensayo marcó los ocho hitos abiertos como bloqueos, conservó latest=false y dejó la publicación desactivada. El archivo corresponde a dcccf74, anterior a la consulta de arranque de M6. Registro local spikes/evidence/m9-isolated-install-dry-run-20261120.json.
