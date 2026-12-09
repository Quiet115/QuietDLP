# M9 · Reconstrucción del instalador de prueba

## Simulación del 8 de diciembre

Verifiqué el tamaño y la huella del instalador archivado de 108.956.011 bytes, `ede583e5…69edc9`. La simulación leyó los nueve estados de `ESTADO.md`, conservó la etiqueta `desktop-v0.1.0` y la opción `--latest=false`, y bloqueó la publicación por M4, M7, M8 y M9. También señaló la firma y la aceptación pendientes del paquete. El ensayo usó el instalador archivado. Quedan la reconstrucción y el ciclo completo con la candidata final en Windows limpio. Registro `spikes/evidence/m9-archive-gate-20261208.json`.

## Reconstrucción del 19 de noviembre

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

## Paquete del 21 de noviembre de 2026

El paquete de prueba `QuietDLP_0.1.0_x64-setup.exe` de la carpeta de verificación mide 109.158.837 bytes y tiene SHA-256 `b0c37ade6a66117f03a98ec80c59345cdfe9cd3147dd498787d679f5e5b1d92e`. Reúne la descarga de fotos y los avisos de WebView2. El paquete anterior y su firma de ensayo se conservaron juntos en la carpeta de firmas del 20 de noviembre. La compilación reutilizó su caché y el árbol tenía cambios locales.

Cotejé los SHA-256 de 17 archivos extraídos del paquete. Coinciden con la compilación el ejecutable, los cinco motores, diez archivos de licencias y el cargador x64. Entre ellos figuran los dos textos de WebView2, comprobados contra la fuente oficial. Inspeccioné el paquete con 7-Zip 26.06 extraído del MSI oficial y verificado por SHA-256. El ensayo trató NSIS como un archivo y se ejecutó desde el directorio del proyecto. [7-Zip](https://www.7-zip.org/download.html).

El plugin oficial aceptó la firma de ensayo para 0.1.0 y rechazó la firma inválida, el contenido alterado, la descarga truncada y la versión sustituida. La simulación cotejó el SHA-256, mantuvo `--latest=false` y dejó la publicación bloqueada por M1, M2 y M4–M9. Registros locales `m9-current-build-20261121.json`, `m9-installer-resources-20261121.json`, `m9-installer-signature-20261121.json` y `m9-current-dry-run-20261121.json`. Quedan el ciclo instalado de instalación, actualización y retirada, la verificación desde un entorno limpio y la aceptación de M9.

Al cotejar la versión para el ensayo de actualización encontré que Acerca de tenía `0.1.0` escrita en la respuesta nativa. Ahora usa la versión de Cargo, que ya consultan el actualizador y el diagnóstico. La receta de construcción compara esa versión con la configuración del instalador. En la ventana, Acerca de mostró `QuietDLP 0.1.0`, el mismo número de ambos archivos de la versión actual. Queda repetirlo al instalar una versión sucesora de prueba. [Ventana y compilación](M5-TEXTO-Y-ZOOM.md).

Después de incorporar los avisos de MarkupSafe y websockets, consulté la versión del compilador NSIS de la carpeta de verificación. Windows rechazó el arranque con `Illegal System DLL Relocation`. Las pruebas de recursos sí comprobaron las dos rutas y sus huellas. El paquete ya inspeccionado corresponde a una compilación anterior. Queda reconstruir la candidata en un entorno que ejecute NSIS. [Avisos de motores](M8-AVISOS-DE-MOTORES.md).

## Paquete con los doce archivos de licencias

21 de noviembre. NSIS 3.13 y Tauri 2.12.4 recompilaron el paquete en la carpeta de verificación. Se conservó el instalador anterior junto a su firma de ensayo. El primer intento dejó la plantilla dentro de una carpeta que Tauri reemplaza al empezar. El segundo conservó la marca de codificación del texto. La compilación final guardó la receta fuera de esa carpeta y leyó el archivo con el mismo decodificador UTF-8 que usa `tools/stable-nsis.mjs`. La receta mantiene la retirada sin borrar los datos.

El paquete pesa 109.179.266 bytes y su SHA-256 es `2a256cd071cd9a42de3287c3f1a22142db745e00356d28bc79121bceefe98bd6`. Se extrajeron y cotejaron 19 archivos con 7-Zip. Coinciden el ejecutable `f9a32b37…7e9310`, la DLL de WebView2, cinco motores y doce archivos de licencias. Las copias extraídas se eliminaron después de la comprobación. Este instalador incluye la restauración de perfiles, el ajuste de contraste y la oferta automática de fotos, probados antes de añadir la creación de vídeos desde Historial. El ciclo instalado de M9 sigue pendiente.

Registros `spikes/evidence/m9-notices-build-20261121.json`, `spikes/evidence/m9-bundle-notices-final-20261121.log` y `spikes/evidence/m9-notices-resources-20261121.json`.

Se verificó la firma con una clave de ensayo, primero sin red y luego con el plugin oficial 2.14.1 sobre un servidor local. El plugin aceptó el instalador íntegro y rechazó la firma inválida, los bytes alterados, la descarga truncada y la sustitución de la versión. El entorno restringido devolvió el error de conexión 10013. El ensayo autorizado en ese mismo equipo pasó en 26,08 segundos. La simulación mantiene `--latest=false` y siete hitos abiertos. Registros `spikes/evidence/m9-notices-signature-20261121.json` y `spikes/evidence/m9-notices-dry-run-20261121.json`.

## Candidata con la presentación de galerías

Reconstruí y verifiqué una segunda candidata que incluye la creación de vídeos desde Historial. El instalador pesa 109.179.506 bytes y su SHA-256 es `335edcbe3c37fa5099d055aa3128046cde2367463c5f1b62c981ba86845d2304`. Cotejé los 19 archivos extraídos con sus orígenes. La prueba con el actualizador oficial volvió a aceptar la firma de ensayo y a rechazar las cuatro variantes inválidas. La simulación conservó los siete bloqueos.

Ejecuté el binario extraído con un perfil aislado. QuietDLP aceptó un enlace sintético al arrancar, pidió confirmación por ser local y reconoció una foto tras verificar los cinco motores y ejecutar el de galerías. La cola siguió vacía. Acerca de mostró `QuietDLP 0.1.0`. La ventana cerró con código cero. El ensayo abrió el ejecutable extraído sin ejecutar el instalador ni registrar la aplicación en Windows. Tras un segundo arranque aislado para una prueba de conversión aplazada, se cerró esa copia sin trabajos y se retiraron los 282.845.831 bytes de la extracción temporal. Queda probar la instalación, la actualización desde otra versión y la retirada.

Registros `spikes/evidence/m9-slideshow-build-20261121.json`, `spikes/evidence/m9-slideshow-resources-20261121.json`, `spikes/evidence/m9-slideshow-signature-20261121.json` y `spikes/evidence/m9-slideshow-dry-run-20261121.json`.

Repetí el empaquetado oficial de la candidata con la misma receta y el mismo ejecutable. Los 109.179.506 bytes y el SHA-256 completo coincidieron. Se conservó la firma de ensayo y se retiró la copia temporal del instalador tras cotejar ambos archivos. Esta prueba cubre el empaquetado en el equipo actual. Queda reconstruir desde cero y ejecutar el ciclo de instalación, actualización y retirada en un Windows limpio. Registro `spikes/evidence/m9-slideshow-repeat-20261121.json`.

## Ensayo del instalador con el receptor del teléfono

21 de noviembre de 2026. Repetí la receta NSIS fija en `target/m9-phone-package-20261121`. Las dos ejecuciones produjeron 109.426.700 bytes y el mismo SHA-256 `2910a9a4c3776c02d8dee22146f80382a48c4caf56a7a0ae77b98f1b7541d07c`. NSIS avisó de una cadena alternativa vacía, usada como reserva en la página de reinstalación, en inglés y español. Queda revisar esa página durante el ciclo de actualización. La configuración de la receta fija la instalación por usuario.

Extraje y verifiqué los 19 archivos contra sus fuentes, incluidos los cinco motores, el cargador de WebView2 y el aviso de la biblioteca QR. El binario `44fca1db…23f5` es el que completó la descarga desde el teléfono simulado. Los avisos de entrada fuera de Ajustes llegaron después de esa compilación. [Recorrido](M7-ENLACE-TEL-WINDOWS.md).

Conservé el paquete anterior y retiré el duplicado y la extracción provisional. El paquete de este ensayo queda sin firma. Quedan su ejecución desde una instalación limpia y el ciclo de actualización y retirada. Registros `spikes/evidence/m9-phone-nsis-20261121.json` y `spikes/evidence/m9-phone-nsis-resources-20261121.json`.

El segundo paquete incluye los avisos y el foco completo al 200 %. Las dos ejecuciones dieron 109.442.971 bytes y SHA-256 `1b8ac9b3f41ffe631eab0bdc77b7397f83d076ca545a1ceaa773634bae94bd9d`. Verifiqué los 19 archivos extraídos. El actualizador 2.14.1 aceptó la firma con clave temporal de prueba y rechazó firma inválida, alteración, truncado y versión sustituida. La simulación mantuvo `--latest=false` y bloqueó la publicación por M4–M9.

El ejecutable extraído restauró un perfil completo al reabrir. Conservé este paquete y el anterior de 109.179.506 bytes. Retiré el paquete intermedio de 109.426.700 bytes y la segunda extracción provisional. El ciclo instalado sigue pendiente. Registros `spikes/evidence/m9-phone-layout-20261121.json`, `spikes/evidence/m9-phone-layout-signature-20261121.json` y `spikes/evidence/m9-phone-layout-dry-run-20261121.json`. [Perfil](M6-EXPORTAR-PERFIL.md).

La compilación con galerías de hasta 1.000 archivos dio un instalador de 109.421.220 bytes. Las dos ejecuciones coincidieron en el SHA-256 `c79061f55cc93ed31e36aa0f06d681e0aaf358c4a8a59ec00f268598eedc14f8`. Cotejé los 19 recursos y se repitió el ensayo de firma y sus cuatro rechazos. Pasaron 631 pruebas ordinarias, formato, Clippy e inspección PE. La verificación usó el paquete en disco sin ejecutarlo. Registros `spikes/evidence/m9-verified-gallery-20261121.json`, `spikes/evidence/m9-verified-gallery-resources-20261121.json` y `spikes/evidence/m9-verified-gallery-signature-20261121.json`.

La compilación de las 644 comprobaciones ordinarias produjo el instalador de `target/m9-reviewed-gallery-20261121`. Las dos ejecuciones de NSIS dieron 109.464.763 bytes y SHA-256 `c7cb4344d18d31ce9488be621b7b2be9fe6e1ba0a3542a0ffa7b2bc0873351ef`. Se verificaron los 19 archivos y se retiraron la extracción temporal y el instalador duplicado. Las traducciones principales de la página de reinstalación están definidas en inglés y español. El compilador aún avisa de la cadena vacía que la plantilla reserva como alternativa. Queda probar esa página en la actualización real.

El actualizador 2.14.1 aceptó la firma temporal sobre el paquete y rechazó una firma inválida, los bytes alterados, los bytes truncados y la sustitución de la versión. La simulación conserva `--latest=false` y registra M4–M9 como bloqueos. Este paquete queda como ensayo local. Sigue pendiente el ciclo de instalación, actualización y retirada. Registros `spikes/evidence/m9-reviewed-gallery-20261121.json`, `spikes/evidence/m9-reviewed-gallery-resources-20261121.json`, `spikes/evidence/m9-reviewed-gallery-signature-20261121.json` y `spikes/evidence/m9-reviewed-gallery-dry-run-20261121.json`.

El 22 de noviembre corregí una contradicción en la herramienta de simulación. Dos resultados del mismo hito podían dejar vacía la lista de bloqueos aunque la publicación siguiera bloqueada. La herramienta ahora rechaza duplicados, exige resultados booleanos y calcula el estado a partir de los identificadores. Pasaron seis pruebas. Con el paquete de 109.464.763 bytes y su SHA-256 verificado, la simulación mantuvo M4–M9 como bloqueos. Registros `spikes/evidence/m9-milestone-input-green-20261122.log` y `spikes/evidence/m9-current-milestone-dry-run-20261122.json`.

## Firma de ensayo en una copia aislada

El 22 de noviembre modifiqué la herramienta de ensayo para firmar una copia exclusiva del instalador y retirar esa copia, su firma y la clave temporal al terminar. Cotejé el instalador de prueba de 108.956.011 bytes y su firma adyacente antes y después. En el ensayo, el actualizador 2.14.1 aceptó la copia firmada con la clave temporal y rechazó firma inválida, alteración de bytes, truncado y versión sustituida. Al probar también con la CLI ausente, quedaron las mismas carpetas existentes antes del intento. La prueba empleó el paquete anterior y no ejecutó su instalador. Registros `spikes/evidence/m9-signature-fixture-isolation-20261122.log` y `spikes/evidence/m9-signature-fixture-cleanup-on-failure-20261122.log`.

El 24 de noviembre, tras los ensayos de SRT y reglas por sitio, la simulación volvió a verificar los 108.956.011 bytes y el SHA-256 `ede583e5…69edc9`. El instalador sigue registrado como ensayo sin firma de distribución y con la aceptación pendiente. M4–M9 siguen abiertos. Registro `spikes/evidence/m9-after-site-rules-gate-20261124.json`.

La comprobación posterior a los ensayos de audio conservó la misma huella y los bloqueos del instalador archivado. Registro `spikes/evidence/m9-after-quality-gate-20261124.json`.

El 24 de noviembre, después de acotar los ajustes de la ventana, la simulación conservó los seis hitos abiertos y las marcas de prueba sin firma y aceptación pendiente. El instalador conserva su tamaño y su SHA-256 archivados. Registro `spikes/evidence/m9-after-preferences-gate-20261124.json`.

La simulación posterior leyó los nueve estados vigentes y cotejó el instalador archivado de 108.956.011 bytes. M4, M5, M6, M7, M8 y M9 siguen como bloqueos. Registro `spikes/evidence/m9-archived-installer-gate-current-20261122.json`.

El 23 de noviembre repetí la simulación sobre el mismo instalador archivado y con los nueve estados de `ESTADO.md`. Coincidieron los 108.956.011 bytes y el SHA-256 `ede583e5…69edc9`. El resultado conservó M4–M9 como bloqueos. Registro `spikes/evidence/m9-archived-installer-gate-20261123.json`.

Otra prueba marcó los nueve hitos como cerrados para comprobar la simulación. El resultado anterior consideraba listo un instalador marcado como prueba y sin aceptación. La herramienta ya coteja esas dos marcas del propio paquete y muestra sus bloqueos por separado. El instalador archivado volvió a coincidir en tamaño y huella, y siguió bloqueado incluso con los nueve hitos simulados como cerrados. La comprobación de esas marcas usa los metadatos de la compilación. La firma real y la aceptación de la candidata siguen su propio recorrido. Registros `spikes/evidence/m9-artifact-acceptance-red-20261123.log`, `spikes/evidence/m9-artifact-acceptance-green-20261123.log` y `spikes/evidence/m9-archived-package-acceptance-gate-20261123.json`.

Tras integrar los capítulos, volví a comprobar el instalador archivado. Coincidieron los 108.956.011 bytes y la huella `ede583e5…69edc9`. M4–M9 siguen abiertos y la simulación mantiene el paquete de ensayo bloqueado. Registro `spikes/evidence/m9-after-chapters-20261123.json`.

26 de noviembre. Cotejé los dos instaladores retenidos. El archivado conserva 108.956.011 bytes y la huella `ede583e5…69edc9`. La candidata de presentación conserva 109.179.506 bytes y `335edcbe…8d2304`. Los dos coinciden con los registros originales y corresponden a código anterior a los cambios de este turno. El ensayo de publicación del archivado sigue bloqueado por M4–M9 y por las marcas del propio paquete. Registros `spikes/evidence/m9-two-retained-installers-20261126.json` y `spikes/evidence/m9-after-webview-gate-20261126.json`.
