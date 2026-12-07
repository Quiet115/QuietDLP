# M8 · Avisos del grafo Windows

Comprobado el 2026-11-17, 19:09 Bogotá. `tools/windows-notices.mjs` obtiene metadatos y árboles con Cargo offline/locked para `x86_64-pc-windows-gnu`. Resultado: 274 paquetes de registro, 259 en aristas normales y 15 añadidos solo por aristas de compilación. Las aristas normales incluyen macros y dependencias declaradas que podrían no enlazarse; no se afirma que los 274 se distribuyan en el ejecutable.

Los 274 `.crate` locales se compararon independientemente con SHA-256 del lock antes de leer sus archivos. El lector no extrae archivos al disco: toma solo textos de licencia/avisos dentro del paquete, rechaza truncamiento, rutas ajenas, enlaces y checksum incorrecto. Se generaron `AVISOS-RUST-WINDOWS.md` (199 textos distintos, 751577 bytes) y `windows-license-files.json` (procedencia por paquete y archivo, sin rutas personales). Dos generaciones consecutivas produjeron ambos archivos idénticos en bytes.

Seis paquetes no traían texto separado de licencia: alloc-stdlib, selectors, tauri-plugin y los tres paquetes webview2-com. Se añadieron cuatro archivos en `docs/licenses`, con URLs y SHA en `spec/notice-sources.json`. Los commits oficiales se tomaron de `.cargo_vcs_info.json` de los archivos verificados. Las dos revisiones de webview2-rs comparten texto idéntico. Para selectors se usa el texto oficial MPL 2.0 señalado por la cabecera de su código. El generador no descarga nada: comprueba los suplementos locales cada vez y distingue su origen del archivo publicado.

Fuentes suplementarias: [BSD en la revisión fijada](https://github.com/dropbox/rust-alloc-no-stdlib/blob/0a81fd6928ea3b33c8cd484aa4575d50ffb98012/LICENSE), [MIT de Tauri fijado](https://github.com/tauri-apps/tauri/blob/59b63ab500da9859f12d8888c3298bc29bba0b92/LICENSE-MIT), [MIT de WebView2 Rust fijado](https://github.com/wravery/webview2-rs/blob/edc2caf886175ccaebe86078c9cfe1ae2a187328/LICENSE), [MPL oficial](https://www.mozilla.org/MPL/2.0/). La descarga inicial restringida no resolvió el host; descarga posterior aprobada solo de esos textos, sin instalar paquetes. El MIT del wrapper Rust no acredita la licencia del DLL de Microsoft.

Tres pruebas: archivo autenticado/ámbito/regular, truncamiento, suplemento que intenta salir de carpeta o altera el texto. `tools/check.ps1` correcto: 180 Rust núcleo/motor, 35 UI y 12 herramientas, formato/Clippy/sintaxis. No nuevo `-Shell`: el último sigue con 180 Rust, 12 nativas, 35 UI, nueve herramientas y release/PE correctos. No cambió código productivo ni dependencias.

Límites: encontrar texto no es revisar todas las obligaciones. Siguen abiertos fuente/oferta correspondiente, componentes nativos embebidos, motores, DLL WebView2 y entrega efectiva de avisos en el instalador. Cinco paquetes declaran MPL-2.0 (cssparser, cssparser-macros, dtoa-short, option-ext, selectors); se registran para revisión de condiciones y disponibilidad de fuente, no se emite un veredicto legal. El inventario anterior de todo el lock se conserva y sus plataformas no descargadas siguen explícitas. No cierra M8/V6 ni autoriza distribución.

## Comprobación del cargador x64, 2026-11-19

La DLL de la compilación se cotejó por tamaño y SHA-256 con la extraída del archivo Cargo fijado. Los metadatos PE indicaron la versión de archivo y producto `1.0.3800.47`. Windows devolvió `Valid` para su firma Authenticode, con Microsoft Corporation como firmante y sello de tiempo presente. El archivo local tiene 160880 bytes y SHA-256 `86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5`.

La herramienta de preparación publicada por el wrapper en la revisión fijada obtiene `Microsoft.Web.WebView2` `1.0.3800.47` y copia `build/native/x64/WebView2Loader.dll` a su carpeta de bindings. El aviso de la misma versión del SDK exige acompañar la distribución binaria con el copyright, las condiciones y el descargo de responsabilidad. Microsoft documenta incluir el cargador de la arquitectura correspondiente. [Preparación fijada del wrapper](https://raw.githubusercontent.com/wravery/webview2-rs/edc2caf886175ccaebe86078c9cfe1ae2a187328/crates/update-bindings/src/main.rs), [aviso oficial del SDK](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47/License), [documentación de distribución de Microsoft](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution).

La descarga directa del paquete agotó el tiempo de espera tanto en el endpoint de NuGet como en el CDN de su enlace oficial. Quedan el cotejo directo de bytes con el paquete SDK y la incorporación de su aviso completo al instalador. Se conserva el estado parcial de V6 y M8.

## Aviso añadido a la receta de empaquetado · 2026-11-19

Se obtuvo el bloque de licencia completo publicado por NuGet para `Microsoft.Web.WebView2` `1.0.3800.47`. Se decodificó el texto de ese bloque en UTF-8 con finales LF. El archivo `docs/licenses/webview2-sdk-1.0.3800.47.txt` mide 1488 bytes y su SHA-256 es `324083bf015092054be9d5851dafa1b79cbfab3331ff983476d502839515d8bb`. La configuración de Tauri lo destina a `licenses/WebView2-Loader-SDK-1.0.3800.47.txt`. Se conserva también el aviso MIT del wrapper identificado por separado. [Aviso publicado por la ficha del SDK](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47/License).

Una regresión reprodujo el recurso ausente antes de añadir la ruta. La prueba pasó tras agregarlo y coteja el destino y la huella del aviso junto con el resto de pruebas de avisos Windows. `tools/check.ps1 -Shell` correcto con 370 pruebas Rust ordinarias, 38 nativas, 110 de interfaz y 20 de herramientas, formato, Clippy, compilación e inspección PE. Log `spikes/evidence/m1-webview2-notice-check.log`. Quedan cotejar la DLL con el ZIP del SDK y verificar el recurso dentro del instalador final.

## Verificación de la compilación actual · 2026-11-20

Verifiqué el archivo Cargo fijado `webview2-com-sys 0.39.1` contra `Cargo.lock` antes de extraer `x64/WebView2Loader.dll`. La DLL extraída, la de verificación junto al release `79e744bf…118326` y la que figura como entrada de la receta NSIS tienen el mismo SHA-256. La receta incluye también el aviso del SDK. Pasaron las 15 pruebas conjuntas de avisos, integridad del artefacto, publicación y retirada. Queda el cotejo directo con el archivo del SDK de Microsoft y extraer o instalar la candidata final. Registro `spikes/evidence/m8-locked-webview2-20261120.json`.

En la revisión de código, los 45 comandos registrados de Tauri comprueban al entrar que la ventana sea la principal y tenga un origen empaquetado. La capacidad revisada limita los permisos integrados a `core:default` en esa ventana. El recuento incluye la consulta de versiones y las acciones de grupo añadidas. Es un cotejo estático de entradas. Queda la revisión final de alcance y comportamiento. Registro `spikes/evidence/m8-ipc-entry-audit-20261120.json`.

En la revisión posterior de la consulta al arrancar, los 49 comandos declarados coincidieron con los 49 registrados y protegidos. El comando de actualización comprueba la ventana, excluye la copia de prueba y aplica la preferencia y la política de red antes de consultar. La revisión del código conserva el alcance de metadatos. Las 12 pruebas de integridad del artefacto, publicación simulada y avisos pasaron. El instalador de prueba conserva sus 109.100.744 bytes y el SHA-256 de su registro. Queda cotejar el contenido con la candidata instalada. Registro local spikes/evidence/m8-command-guards-20261120-startup.json.

## Cotejo directo con el SDK de Microsoft · 2026-11-21

Comparé `build/native/x64/WebView2Loader.dll` del paquete oficial de NuGet con la DLL x64 de la compilación. Las dos miden 160.880 bytes y tienen SHA-256 `86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5`. Windows confirmó que la firma de la DLL local era válida y el firmante era Microsoft Corporation. El paquete mide 8.973.762 bytes y tiene SHA-256 `56c9f26bdd07916a2d1949fb58a5c7e434dfa1173577dca879206050c4e718db`. [Ficha oficial del SDK](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47).

El texto de la licencia existente coincide con `LICENSE.txt` del paquete salvo el salto de línea final. Añadí también el `NOTICE.txt` íntegro del SDK a la receta de empaquetado. Mide 3.894 bytes y tiene SHA-256 `106423785c5b7eba0a8e61d1837f2132e9c828e20ad530f565d981c1df60dd90`. La regresión comprueba las dos rutas y sus huellas. Ambos archivos y la DLL coincidieron al extraerlos del paquete de prueba del 21 de noviembre. Queda verificar su presencia tras el ciclo de instalación. Evidencia local `m1-webview2-sdk-compare-20261121.json`, `m1-webview2-sdk-notice-red-20261121.log` y `m9-installer-resources-20261121.json`.

Tras incorporar la restauración completa, repetí el cotejo. Los 51 comandos declarados coinciden con los registrados y los 51 comprueban la ventana y el origen al entrar. La revisión del flujo confirmó que la primera consulta de una página importada con destino local pide consentimiento antes de llegar al motor. La prueba del planificador verificó que importar esa página no inicia una consulta. También pasaron 16 pruebas de integridad de artefactos, política de publicación, receta NSIS y avisos. [Perfil](M6-EXPORTAR-PERFIL.md). Registro local `m8-command-guards-20261121-restore.json`.

## Revisión de la candidata con galerías

21 de noviembre. El nuevo recorrido reutiliza el selector de presentaciones. La ventana envía el identificador de una foto de la cola. Rust busca los miembros del grupo, exige que sean fotos terminadas con salida propia y comprueba identidad y huella antes de leer el contenido. El procesador trabaja con copias y la prueba rechaza una foto modificada tras seleccionarla. [Recorrido y pruebas](M4-GALERIA-SINTETICA.md).

| Superficie revisada | Comprobación y límite |
| --- | --- |
| Tauri | Los 51 comandos conservan la comprobación al entrar. La única capacidad se limita a la ventana principal y no declara origen remoto. La prueba nativa rechaza servidores de desarrollo, archivos locales y páginas remotas. |
| Procesos y archivos | La creación suspendida permite unir el proceso al Job Object antes de continuar. Pasaron las pruebas ordinarias de confinamiento, publicación y recuperación. En la candidata extraída se comprobó el arranque del motor de galerías en este equipo. |
| Actualizador | La prueba de firma exigió la versión firmada y rechazó alteración y truncado. HTTPS local rechazó el certificado sin confianza, el salto a HTTP y la sexta redirección. El servidor comprobó que el cliente no reenviaba sus cookies. Queda la actualización instalada. |
| Sesiones | Las pruebas de arranque preservaron almacenes ilegibles o de formato futuro. La revisión de importación no devuelve credenciales a la ventana. Queda verificar la entrega al motor con ámbito estricto usando datos sintéticos. |

Pasaron 608 pruebas ordinarias, formato, Clippy e inspección PE. También se ejecutaron los ensayos explícitos de firma, HTTPS, presentación y conversión con motores reales. Registros `spikes/evidence/quietdlp-gallery-final-check-20261121.log`, `spikes/evidence/m8-command-guards-20261121-gallery.json` y `spikes/evidence/m8-local-tls-final-20261121.log`.

## Dependencias del receptor de enlaces · 21 de noviembre

Activar HTTP/1 en Hyper añadió el transitivo `httpdate 1.0.3`. Los demás paquetes usados por el receptor ya figuraban en el lock. El inventario de Windows verificó 275 archivos Cargo por SHA-256. De ellos, 260 se alcanzan por aristas normales y 15 se añaden por aristas de compilación. Se encontraron 201 textos distintos y ningún paquete quedó sin aviso verificado. El generador describe el grafo declarado de la compilación. Queda comprobar los avisos de la próxima candidata. [Avisos generados](../../AVISOS-RUST-WINDOWS.md).

Pasaron 619 pruebas ordinarias, formato y Clippy. El ensayo HTTP/TLS verificó la firma y la huella del certificado de prueba. El ensayo de apagado cerró una conexión activa y volvió a abrir el mismo puerto en bucle invertido. Quedan la selección de interfaz privada, el certificado persistente y el recorrido de descarga. Registros locales `phone-link-http-check-20261121.log` y `phone-link-lifecycle-20261121.log`.

Claude aprobó `rcgen 0.14.10` sin características por defecto. El lock añadió solo rcgen, yasna y bit-vec junto al httpdate del control anterior. El grafo normal de Windows incluye rcgen y yasna. El generador verificó 277 archivos y encontró 203 textos distintos. El ensayo de Windows generó certificados ECDSA distintos, conservó la huella al reabrir el almacén cifrado y rechazó el archivo dañado. .NET validó la firma y una única dirección IP de prueba en SAN. El cliente TLS comprobó la huella antes de enviar datos. Registros locales `phone-link-certificate-dotnet-20261121.json`, `phone-link-cert-dpapi-20261121.log` y `phone-link-pair-real-https-20261121.log`.

La selección de interfaz usa las direcciones locales que comunica Windows. Admite las direcciones privadas, CGNAT y ULA que pertenecen a un adaptador local. Si Windows clasifica la red como pública o si la categoría se desconoce, Ajustes avisa junto al selector. Los pares pueden usar direcciones de enlace local. Si la dirección elegida deja de pertenecer al PC, la comprobación periódica puede detener el receptor. Las pruebas dirigidas pasaron con direcciones sintéticas y con el selector simulado. Queda probar la enumeración, el aviso y la conexión con una VPN o una interfaz real en esa categoría. [Categoría de la red](https://learn.microsoft.com/en-us/windows/win32/api/netlistmgr/nf-netlistmgr-inetwork-getcategory) · [Identificador del adaptador](https://learn.microsoft.com/en-us/windows/win32/api/netlistmgr/nf-netlistmgr-inetworkconnection-getadapterid).

Añadí el aviso MIT del encabezado de `qrcodegen 1.8.0` después de cotejar el archivo publicado. El inventario declaró 278 archivos verificados y 204 textos, todos con aviso. El decodificador independiente jsQR 1.4.0 leyó exactamente el enlace de prueba del contrato en la matriz de 41 módulos. Pasaron 627 pruebas ordinarias, formato y Clippy. El compilador de recursos encontró un archivo ocupado al generar el ejecutable del directorio habitual. Registros `phone-qr-independent-decoder-20261121.json`, `phone-link-app-check-20261121.log` y `phone-link-app-release-20261121.log`. [Manifiesto fijado de qrcodegen](https://github.com/nayuki/QR-Code-generator/blob/v1.8.0/rust/Cargo.toml).

Al incorporar el receptor cotejé las 52 acciones declaradas y registradas en Tauri. Todas comprueban la ventana y el origen antes de usar el estado del programa. La única capacidad alcanza a la ventana principal y carece de orígenes remotos. Fuera de Ajustes, la consulta del aviso devuelve solo si hay algo pendiente. Las pruebas nativas de origen y las de recepción de enlaces pasaron. Registro `spikes/evidence/m8-command-guards-20261121-phone.json`.

## Correcciones tras la revisión de ENLACE-TEL

El mismo reenvío devuelve una cancelación después del rechazo o el identificador de la única tarea después de aprobar. Las pruebas cubrieron la separación por dispositivo, 200 recibos retenidos y caducidad de terminales a los siete días. Borrar un recibo antiguo conserva la fila del historial. Un nombre heredado se limpia al mostrarlo. Los emparejamientos nuevos rechazan caracteres invisibles de formato y separadores, y el aviso muestra la IP del cliente.

El receptor admite dos conexiones por IP y conserva su bucle ante los errores temporales simulados. La prueba de revocación canceló el envío del teléfono retirado, mantuvo el del segundo teléfono y verificó los recibos persistidos. Otra prueba canceló la transferencia activa y conservó el archivo que ya estaba terminado. Una prueba dirigida verificó que la última conexión queda reservada al emparejamiento con un código vigente. Una prueba HTTPS verificó que el receptor rechaza fechas anteriores al arranque.

La clasificación inicial pide aprobación para rangos privados adicionales. El prefijo de traducción reservado al uso local se trata entero como privado. La cola comprueba de nuevo el destino inicial inmediatamente antes de lanzar el motor. La regresión verificó que un destino reservado quedó bloqueado antes de descargar y que el enlace local aprobado en el PC pudo pasar al motor sintético. La excepción se guarda con la URL aprobada. Los trabajos del teléfono con proxy externo esperan a que la compuerta pueda aplicarlo con seguridad. Quedan el reinicio del enlace y la comprobación de cada conexión del motor, incluidas las redirecciones. Registros locales `phone-prelaunch-destination-green-20261121.log`, `phone-network-policy-green-20261121.log` y `phone-interface-warning-green-20261121.log`. [Prefijo de uso local](https://www.rfc-editor.org/rfc/rfc8215.html).

La descarga de fotos reutiliza el clasificador de IP del receptor. Comprueba direcciones literales y resultados DNS cuando hace una conexión directa desde una galería pública. Las cuatro direcciones de ensayo en rangos privados adicionales quedaron excluidas. Registro `spikes/evidence/m4-photo-addresses-green-20261121.log`.

Otra prueba bloqueó el guardado de la cola durante una revocación. Antes del cambio, la cancelación fallida hacía que se retirase el recibo. Ahora el error conserva el recibo para reintentar. La prueba retiró el bloqueo, repitió la revocación y comprobó que la cola reabrió con el trabajo cancelado. Pasaron las nueve pruebas de entrega. Registros `spikes/evidence/m8-phone-cancel-save-red-20261121.log` y `spikes/evidence/m8-phone-cancel-save-green-20261121.log`.

## Superficie de la biblioteca

El 22 de noviembre de 2026 se cerró L7. El compilador confirmó que la biblioteca normal ya no ofrece un receptor en memoria ni permite registrar una clave sintética. Los dos métodos siguen disponibles dentro de las pruebas del receptor. Pasaron las cinco pruebas ordinarias de autenticación y los cuatro ensayos en bucle invertido. Se comprobaron el emparejamiento aprobado, el certificado fijado, el envío firmado y la liberación del puerto al detenerse.

Registros `spikes/evidence/m8-phone-api-surface-red-20261122.log`, `spikes/evidence/m8-phone-api-surface-green-20261122.log`, `spikes/evidence/m8-phone-auth-moved-20261122.log` y `spikes/evidence/m8-phone-auth-loopback-20261122.log`.

## Datos de Historial en la ventana

22 de noviembre. La prueba de la respuesta inicial y la de cambios por trabajo detectó rutas de publicación, huellas y datos de aprobación en la respuesta de escritorio. La respuesta nueva indica si QuietDLP creó la salida y si su publicación está pendiente. El almacén nativo conserva la identidad del archivo y los comandos de archivo vuelven a verificarla cuando se ejecutan.

En la ventana, Detalles conservó los botones Abrir archivo, Copiar ruta y Mostrar en el Explorador. Ejecuté Ocultar, mostré los registros ocultos y restauré la única fila. Escape cerró los detalles y el aviso de subtítulos siguió visible. Las huellas del vídeo y los ajustes coincidieron. Entre el estado oculto y el restaurado, el único campo que cambió fue la visibilidad. Los comandos se cotejaron con el registro de Tauri. Los 53 comprobaron el origen y la ventana al entrar y la capacidad declara únicamente la ventana local principal.

Pasaron 665 comprobaciones ordinarias, formato, Clippy y la inspección del ejecutable `ba120545…abc053`. Registros `spikes/evidence/m8-renderer-file-metadata-red-20261122.log`, `spikes/evidence/m8-renderer-file-metadata-green-20261122.log`, `spikes/evidence/m8-command-guards-20261122.json`, `spikes/evidence/m7-m8-history-actions-window-20261122.json` y `spikes/evidence/m7-m8-history-actions-record-20261122.json`.

## Compatibilidad de los motores con el proxy local

22 de noviembre. Verifiqué las huellas de yt-dlp 2026.10.26, gallery-dl 1.32.20 y FFmpeg 9.0.2. El servidor de ensayo escuchó en bucle invertido, sirvió contenido sintético por HTTP y rechazó todos los túneles HTTPS. La credencial se generó para cada ejecución y el registro guarda solo si coincidió. Los tres motores hicieron HTTP y CONNECT autenticados. FFmpeg primero recibió 407 y volvió a pedir acceso con la credencial. Hizo falta servir rangos de bytes para completar la lectura del MP4 en el ensayo HTTP.

El rechazo de CONNECT dejó a gallery-dl con código cero y lista vacía. QuietDLP tendrá que conservar el motivo de bloqueo en el propio proxy y consultarlo al terminar el motor. Esta prueba mide la compatibilidad de los clientes. Quedan construir el proxy de producción, garantizar su uso por los subprocesos y comprobar que cada conexión respete la misma decisión. Registros `spikes/evidence/m8-engine-proxy-contract-20261122.json` y `spikes/evidence/m8-engine-proxy-contract-repeat-20261122.json`.

### Respuesta DNS completa

23 de noviembre. El cliente que descarga fotos de galerías públicas y la revisión inicial de ENLACE-TEL comparten la comprobación de todos los resultados DNS. Una lista vacía se rechaza. Una lista mixta se rechaza aunque incluya una dirección pública válida. Si toda la lista es pública, el comprobador devuelve los mismos sockets. La prueba de reqwest confirmó que el motivo de rechazo se conserva como `gallery_photo_destination_rejected` al llegar a la cola. Los proxies configurados por el usuario y la política de galerías locales conservan su alcance anterior. En ENLACE-TEL esto sigue siendo una comprobación previa. El motor separado no usa todavía los sockets comprobados. Registros `spikes/evidence/m8-gallery-dns-complete-red-20261123.log` y `spikes/evidence/m8-gallery-dns-complete-20261123.log`.

Las regresiones también detectaron direcciones de documentación admitidas como públicas. El comprobador incorpora los tres bloques IPv4, los dos IPv6 y el bloque IPv6 de benchmarking de los registros de IANA. Pasaron las pruebas de galerías y de recepción con el motor simulado. Registros `spikes/evidence/m8-iana-reserved-addresses-red-20261123.log` y `spikes/evidence/quietdlp-iana-and-history-20261123.log`. [Registro IPv4](https://www.iana.org/assignments/iana-ipv4-special-registry) · [Registro IPv6](https://www.iana.org/assignments/iana-ipv6-special-registry).

### HLS y HTTPS con motores fijados

23 de noviembre. En el ensayo HLS de bucle invertido, yt-dlp guardó el vídeo con su lector nativo y con FFmpeg como lector externo. FFprobe confirmó H.264 a 320 × 180 en las dos salidas. La lista y los segmentos pasaron por el proxy y el origen recibió diez peticiones válidas sin credenciales del proxy. FFmpeg recibió dos solicitudes de autenticación antes de presentar la credencial. Registro `spikes/evidence/m8-engine-hls-proxy-20261123.json`.

En el ensayo HTTPS, yt-dlp guardó un MP4 idéntico, gallery-dl descubrió la imagen esperada y FFmpeg produjo la misma huella del vídeo decodificado. Los tres entraron por CONNECT autenticado. El origen HTTPS recibió seis peticiones y ninguna incluyó `Proxy-Authorization`. El certificado temporal se confió solo en los procesos de ensayo. El proxy de prueba aceptó un único destino lógico en el puerto 443 y lo encaminó al origen de bucle invertido. Quedan el proxy de producción, el control de conexiones directas de los subprocesos y el recorrido con el teléfono físico. Registro `spikes/evidence/m8-engine-connect-20261123.json`.

## Variables de proxy de descargas solicitadas por teléfono

El 22 de noviembre comprobé que el proceso del motor de una descarga solicitada por teléfono heredaba cuatro variables de proxy introducidas por el ensayo. Hoy ese modo fuerza el valor directo de yt-dlp y elimina `HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`, `NO_PROXY`, `FTP_PROXY` y `SOCKS_PROXY` del proceso de descarga. La regresión verifica que desaparecen las variables y que el motor recibe el argumento directo. La prueba registra los nombres de las variables. La configuración de conexiones de los trabajos iniciados en el PC conserva su ruta habitual. Quedan la compuerta local y la comprobación del aislamiento de conexiones de los subprocesos.

Los resultados dirigidos están en `spikes/evidence/m8-phone-proxy-environment-red-20261122.log` y `spikes/evidence/m8-phone-proxy-environment-green-20261122.log`. La suite general pasó 668 comprobaciones, formato y Clippy en `spikes/evidence/quietdlp-m5-drop-m8-proxy-env-20261122.log`.

## Prefijos reservados en la clasificación de destinos

22 de noviembre. La clasificación inicial de ENLACE-TEL ahora solicita revisión para `0.0.0.0/8`, `100::/64` y `100:0:0:1::/64`. El cliente de fotos también excluye esos destinos de las galerías públicas. Pasaron ambas regresiones con direcciones de prueba y sin abrir conexiones. [Registro IPv4 de IANA](https://www.iana.org/assignments/iana-ipv4-special-registry) · [Registro IPv6 de IANA](https://www.iana.org/assignments/iana-ipv6-special-registry).

Registros `spikes/evidence/m8-special-addresses-red-20261122.log` y `spikes/evidence/m8-special-addresses-green-20261122.log`. Sigue pendiente la compuerta por conexión.

Repetí las diez pruebas de entrega con las seis variables presentes en el proceso padre y valores de ensayo. Las diez pasaron. La descarga solicitada desde el teléfono observó cero variables heredadas. Registro `spikes/evidence/m8-phone-delivery-six-proxy-variables-20261122.log`.

## Decisiones de la versión 0.1

El 22 de noviembre Claude aprobó mantener gallery-dl en la versión incluida. Las futuras versiones de este motor llegarán con el instalador de QuietDLP. La receta de empaquetado comprueba la firma del manifiesto con GnuPG y coteja el binario con la suma firmada. El paso pasó con la versión 1.32.20, rechazó un manifiesto alterado y retiró los llaveros temporales. Registro `spikes/evidence/m4-gallery-signature-packaging-20261122.log`.

También quedó aceptado almacenar las sesiones importadas con DPAPI sin entregarlas al motor. Se conserva la importación que cubre V5. La entrega se aplaza hasta que el motor pueda limitar las credenciales al anfitrión exacto.

El Shell de Windows recibe la ruta original al mover un archivo a la Papelera. Otro proceso que tenga los mismos permisos podría cambiar esa ruta entre la última comprobación y el traslado. QuietDLP revisa la identidad del elemento que devuelve el Shell, conserva la fila para revisión manual ante discrepancias y detiene las acciones de archivo para esa fila. [Prueba](M4-MOSTRAR-EN-EXPLORADOR.md).

Incluida la acción de Papelera, los 54 comandos propios registrados comprueban la ventana principal y el origen empaquetado al entrar. La capacidad de Tauri se limita a `main` y carece de origen remoto. Registro `spikes/evidence/m8-command-guards-with-recycle-20261122.json`.

El 24 de noviembre cotejé los 56 comandos del código vigente. La lista declarada coincide con la registrada, sin duplicados. Cada entrada comprueba la ventana principal y el origen local del paquete antes de acceder al estado. La única capacidad declara `main`, y la política de contenido limita los scripts al paquete y desactiva los marcos. Pasaron las dos pruebas nativas de origen. Registro `spikes/evidence/m8-native-boundary-20261124.json`. Queda la comprobación de la candidata instalada.

Ajustes de ENLACE-TEL indica que QuietDLP revisa el destino al empezar una descarga automática. Queda verificar el control de destinos en cada conexión que abra el motor.

## Apagar, recuperar y reiniciar ENLACE-TEL

El 23 de noviembre una prueba de concurrencia reprodujo que el arranque podía recuperar una preferencia de encendido anterior a un apagado guardado. El arranque y la lectura de estado ahora usan el bloqueo de Ajustes. La prueba dejó el receptor apagado y la carpeta de identidad sin crear. Otras pruebas reprodujeron y corrigieron la pérdida del receptor al elegir un puerto ocupado. Si falla guardar la preferencia nueva, QuietDLP cierra el intento y restaura el puerto anterior cuando sigue disponible.

«Reiniciar enlace con el teléfono» muestra una confirmación que enfoca Cancelar. Después de confirmar, QuietDLP bloquea el arranque del receptor, lo detiene, cancela sus trabajos pendientes y registra las identidades del directorio y de los almacenes antes de enviarlos a la Papelera. Reabrir tras una interrupción conserva el bloqueo y permite reintentar los movimientos que faltan. Si una ruta ya no corresponde al archivo registrado, el enlace queda apagado para revisión. Los archivos ya publicados se conservan.

El Shell de Windows movió un almacén sintético y la carpeta de identidad de ensayo. Conservó el archivo de ajustes ajeno. Otra prueba reanudó un traslado interrumpido y rechazó tanto un archivo de igual contenido con identidad distinta como un directorio sustituido. La identidad nueva vive en otro directorio, con el receptor apagado. Restaurar una configuración anterior de prueba en el directorio viejo dejó el receptor apagado y la lista de teléfonos vacía. Queda comprobar la confirmación en la ventana instalada y controlar cada conexión del motor. Registros `spikes/evidence/m8-phone-reset-shell-20261123.log`, `spikes/evidence/m8-phone-reset-native-20261123.log` y `spikes/evidence/m8-phone-reset-ui-final-20261123.log`.

En la compilación de desarrollo de Windows, Cola y red mostró el aviso en español. Cancelar devolvió el botón de reinicio, dejó el receptor apagado y conservó las huellas de ajustes y cola. El proceso cerró con código cero. La cola de prueba con recibos dañados canceló dos trabajos telefónicos y conservó el trabajo manual pendiente. Pasaron 687 pruebas ordinarias, formato, Clippy e inspección PE. Registros `spikes/evidence/m6-phone-reset-cancel-window-20261123.json`, `spikes/evidence/m8-phone-reset-queue-20261123.log` y `spikes/evidence/quietdlp-phone-reset-shell-20261123.log`.

Una regresión posterior reprodujo la sustitución de un certificado por otro archivo de los mismos bytes dentro del directorio registrado. QuietDLP ahora guarda y coteja también las identidades de las subcarpetas y sus archivos antes de archivarlos. Un reinicio interrumpido de una compilación anterior queda para revisión si el manifiesto carece de las identidades interiores y la carpeta sigue presente. El Shell volvió a reciclar correctamente el almacén y la carpeta de prueba. Registros `spikes/evidence/m8-phone-reset-nested-red-20261123.log`, `spikes/evidence/quietdlp-reset-options-shell-20261123.log` y `spikes/evidence/m8-phone-reset-nested-shell-20261123.log`.

El receptor rechaza los enlaces con puerto cero. La prueba que antes aceptaba esa dirección pasó tras corregir la validación. La cola aplica la misma comprobación al reanudar un recibo antiguo, incluso si el destino figuraba aprobado. La regresión mantuvo el trabajo fuera del motor y sin carpeta de descarga. La compuerta que verifica cada conexión sigue pendiente. Registros `spikes/evidence/m8-phone-invalid-port-red-20261123.log`, `spikes/evidence/m8-phone-invalid-port-20261123.log` y `spikes/evidence/quietdlp-chapters-phone-final-20261123.log`.

## Ajustes que recibe la ventana

24 de noviembre. La respuesta de arranque y la de guardar una paleta o restaurar un perfil enviaban el almacén completo de ajustes a la ventana. Una prueba con un perfil sintético confirmó que incluían un campo antiguo de clave. Las dos respuestas ahora proyectan los campos que consume la interfaz. Las reglas y las paletas se envían en sus colecciones tipadas. La regresión también verificó que el almacén conserva byte por byte el campo antiguo y que las reglas y preferencias visibles siguen presentes.

En Windows guardé y volví a abrir una paleta propia en un perfil aislado. La paleta quedó activa y se podía editar. Sitios mostró una regla sintética de 720p y Cola y red conservó el límite de 64 KiB/s. Ambas aperturas acabaron con código cero y la segunda conservó el archivo intacto. Pasaron 527 pruebas de Rust, las pruebas de JavaScript, formato, Clippy e inspección PE de `d99af9a5…19677f`. Registros `spikes/evidence/m8-preference-projection-red-20261124.log`, `spikes/evidence/m8-preference-projection-green-20261124.log`, `spikes/evidence/m8-preferences-window-20261124.log` y `spikes/evidence/quietdlp-preference-projection-final-20261124.log`.

El arranque y los ajustes aplicados comparten el mismo constructor de respuesta. El arranque toma la proyección bajo el bloqueo de ajustes y lo libera antes de consultar los otros servicios. La prueba nativa de perfil verificó que una exportación conserva las preferencias portables y excluye el campo local de ensayo. [Perfil](M6-EXPORTAR-PERFIL.md#perfil-con-paleta-y-regla-tras-acotar-los-ajustes-de-ventana).

## Compuerta por conexión de ENLACE-TEL

25 de noviembre (Claude, con Codex sin cupo). Cada descarga pedida por un teléfono arranca un proxy propio en bucle invertido (`core/qdlp-engine/src/phone_gate.rs`), con credencial nueva, que se cierra al acabar la descarga. Resuelve cada destino, rechaza la conexión si alguna respuesta no es pública y marca la dirección comprobada. Atiende `CONNECT` y una petición `http://` por conexión. Si el motor pide un destino prohibido, la tarea falla con `phone_destination_blocked` y no publica nada, aunque el motor termine con código cero. La credencial se retira de los mensajes antes de recortarlos.

El motor recibe `--proxy`, las tres variables de proxy, una lista de protocolos para FFmpeg, el filtro `url~=?^(?i:https?)://` y un `PATH` reducido a la carpeta de motores y `System32` con `NoDefaultCurrentDirectoryInExePath`.

Una revisión de seguridad independiente encontró cinco defectos en la primera versión. Quedaron corregidos:

1. yt-dlp podía arrancar reproductores instalados en el equipo, que conectan sin proxy. Ahora el `PATH` es el reducido.
2. Un destino privado aprobado permitía llegar al propio PC por un nombre que resolviera a bucle invertido. Ahora el bucle invertido solo vale si la dirección aprobada lo dice (`localhost`, `127.x`, `::1`).
3. Un filtro DNS que responde `0.0.0.0` hacía fallar la descarga entera. Ahora ese dominio queda inalcanzable y el motor sigue.
4. La credencial se retiraba después de recortar el mensaje.
5. FFmpeg podía abrir una dirección `tcp://` dada como origen. Lo detiene el filtro de direcciones web.

Pruebas ejecutadas: 12 del proxy con direcciones inventadas en bucle invertido, 12 de entrega desde el teléfono (dos nuevas fallaban antes de la corrección) y una expresa con yt-dlp y FFmpeg incluidos: descarga directa, HLS nativo y HLS por FFmpeg a través de la compuerta; petición de túnel autenticada; cinco redirecciones o listas hacia una dirección local rechazadas sin ninguna conexión al puerto trampa; dirección `tcp://` sin restricción, una conexión al puerto trampa; con la restricción, ninguna. Registro `spikes/evidence/m8-phone-gate-engines-20261125.log`.

Después de las correcciones, `tools/check.ps1 -Shell` pasó formato, Clippy, 542 pruebas de Rust ordinarias (37 expresas omitidas), 183 de JavaScript, las nativas, compilación e inspección PE del ejecutable x64 `36a71893…446431`. La misma orden había pasado antes de los cambios con 528 y 183.

La compuerta se aplica a los componentes que usan el proxy. El filtro de direcciones web trabaja con la dirección de la página en formatos que combinan vídeo y audio. En ese ensayo se usó una fuente local. La aprobación de un enlace vale para su anfitrión y puerto.

### Descarga pública HTTPS desde un teléfono simulado

29 de noviembre. La compilación `fc9b3a97…ff340` abrió el receptor en bucle invertido con datos de prueba. Un cliente simulado verificó la huella TLS del receptor, se emparejó con confirmación y envió una petición firmada. El receptor aceptó automáticamente el MP4 público y devolvió el estado `done`. Durante la descarga, el muestreo TCP observó una conexión establecida al origen público por el puerto 443, bajo el proceso de QuietDLP donde corre el proxy. Antes del envío no se observó esa conexión. La descarga y una consulta directa al mismo archivo coincidieron en sus 1.128.375 bytes y su SHA-256 `0cd83d944a6ca7822b4a8306cecc60a36e859b041f6702c6a1ad9ead78924451`. Se cotejó la misma huella en Historial. Desactivé el receptor de prueba, cerré la app y retiré el vídeo descargado.

La comprobación acredita este recorrido con un origen HTTPS público. El envío directo desde un teléfono físico por red local sigue en M7. Registro `spikes/evidence/m8-native-phone-public-https-20261129.log`. [Vídeo de prueba de MDN](https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4).

## Inspector de WebView2 en la compilación Windows

26 de noviembre. El grafo de características de Windows, consultado sin dependencias de pruebas, carece de `devtools`. La ventana principal ahora deshabilita el inspector de forma explícita y su capacidad de Tauri deniega el comando que lo abre. La regresión leyó el contexto generado y comprobó ambos ajustes y la ausencia de argumentos de navegador añadidos por la app. Falló antes de fijar la configuración y pasó después junto con las otras dos pruebas de acceso.

WebView2 conserva las opciones de diagnóstico que el propio entorno de Windows aporta al proceso. Los ajustes de Tauri limitan el inspector de la ventana. La aplicación de distribución carece de un puerto de depuración configurado por el proyecto. Este cotejo abarca el código, la configuración generada y la compilación `6029e494…d0bfc`. Queda la comprobación en la candidata instalada. [Configuración de Tauri](https://v2.tauri.app/reference/config/#devtools) · [Opciones de entorno de WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/webview2-idl).

La primera suite se detuvo en 12 pruebas de la compuerta con Windows 10013 al abrir sockets de bucle invertido. Una prueba de entrega también depende de que arranque ese proxy. En las ejecuciones separadas pasaron 467 pruebas Rust de núcleo y motor, 62 nativas y 183 de JavaScript, más formato, Clippy, compilación e inspección PE. Registros `spikes/evidence/m8-webview-inspector-policy-red-20261126.log`, `spikes/evidence/m8-webview-inspector-green-20261126.log` y `spikes/evidence/quietdlp-webview-inspector-*-20261126.log`.
