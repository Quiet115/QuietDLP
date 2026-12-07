# M7 · Enviar al PC desde un teléfono simulado

El 22 de noviembre comprobé los tres motores fijados frente a un servidor HTTP en bucle invertido. Todos presentaron la credencial para HTTP y CONNECT. Al rechazar CONNECT, gallery-dl terminó con código cero y devolvió cero fotos. La cola necesitará recibir la decisión del proxy sin inferirla del código de salida. Quedan el proxy de producción y la verificación de cada conexión del motor. [Prueba de M8](M8-AVISOS-WINDOWS.md#compatibilidad-de-los-motores-con-el-proxy-local).

El 21 de noviembre de 2026 abrí el ejecutable x64 `44fca1db9d41c7fac5d09d5dd473d3405cb1ec069e314c1f754f3f3ef2ee23f5` con un perfil aislado en Windows. Ajustes mostró el receptor apagado. Lo activé en «Solo este PC (prueba)». Al reabrir el perfil, el puerto y la huella del certificado coincidieron. La ventana mostró el QR y el enlace como texto. jsQR 1.4.0 leyó exactamente el enlace del vector público a partir de la misma matriz de 41 módulos. [Datos del contrato](../../spec/vectors/phone-link/pairing.json).

El cliente simulado verificó la huella TLS y pidió vincularse. Windows mostró el nombre del teléfono y el cliente recibió la clave tras la aprobación. Envié un enlace firmado al clip sintético. El cliente recibió `needs_confirmation` con `private_host`. El servidor del clip registró cero solicitudes antes de que se aprobara la descarga en Windows.

El cliente consultó el envío firmado y recibió `done`, avance 100 y error nulo. El servidor contó dos solicitudes después de la aprobación. QuietDLP guardó 59.730 bytes idénticos al original. FFprobe identificó 3 s de vídeo H.264 y audio AAC. Volví a enviar el mismo contenido con un nonce nuevo. El cliente recibió el recibo original y el almacén de la cola siguió registrando un solo trabajo terminado.

Pasaron 627 comprobaciones ordinarias, formato, Clippy y la inspección del ejecutable de verificación. El enlace viajó por bucle invertido y los datos del teléfono y del vídeo fueron de prueba. Registros `phone-link-verification-release-20261121.log`, `phone-qr-independent-decoder-20261121.json` y `phone-link-app-check-20261121.log`. [Contrato](../PHONE-LINK.md).

## Aviso de revisión en Cola

En una segunda copia aislada (`cd6f36b6…04fe7`) salí de Ajustes con el receptor activo. Cola mostró el aviso cuando el cliente pidió vincularse. Abrí la revisión y acepté el teléfono simulado. Al enviar el vídeo, el cliente recibió `needs_confirmation` y el servidor registró cero solicitudes. El aviso volvió a aparecer en Cola. Tab mostró el borde de foco y Enter llevó a la revisión. Rechacé el enlace de prueba. El aviso desapareció, el recibo guardó `Canceled/private_host` y la carpeta de salidas quedó vacía.

En español, la revisión anterior se copió en un perfil nuevo para comprobar el foco. Con el ejecutable `67f93819…cf307` amplié la vista al 200 %. Tab enfocó «Revisar solicitudes del teléfono». Enter llevó al encabezado «Enlaces pendientes de revisión» y Tab pasó a «Rechazar». Cerré la ventana con el recibo todavía pendiente. La prueba de interfaz también comprobó que la lectura del estado respeta el foco si el usuario ya lo movió.

En `0461cec5…288db` comprobé a ese mismo zoom que el borde de foco queda completo en el botón del aviso y en el encabezado de revisión. La compilación mantiene el texto y el botón en dos líneas cuando falta ancho.

Las 629 pruebas ordinarias pasaron antes del ajuste de foco. También pasó la nueva regresión de foco. El receptor revisa el destino inicial y pide aprobación si hay IP privadas, si falla la resolución o si se configuró un proxy. En modo «Preguntar en el PC» difiere la consulta DNS. Quedan la conexión entre dispositivos y el control de destinos que alcance luego el motor, incluidas redirecciones. Registros `quietdlp-full-after-heartbeat-20261121.log`, `quietdlp-native-after-heartbeat-20261121.log` y `quietdlp-review-focus-pe-20261121.json`.

## Cliente Android en la JVM

El cliente Kotlin de la revisión `7a86245` se conectó al ejecutable Windows `c96b0c36…1fd5b`. La ventana mostró «Live test phone» y el cliente terminó el emparejamiento tras la aprobación. Al reutilizar el código, la prueba esperaba `BadCode` y obtuvo `Failed`. El servidor del vídeo recibió cero solicitudes. El ensayo Rust sobre TLS constató HTTP 401 con `bad_code` al repetir el código después de aprobar. Un ensayo separado con JDK 17 recibió el mismo 401 con dos modos de envío. El modo de longitud fija dejó vacío el cuerpo de error y el modo con búfer entregó los 20 bytes. Registré el resultado para Claude, que mantiene el cliente Android. Registros `phone-jvm-windows-20261121.log`, `phone-used-code-http-20261121.log` y `phone-java-401-20261121.log`.

## Cliente Kotlin contra el receptor de Windows

El 23 de noviembre repetí la prueba con JUnit y las clases ya compiladas de la revisión Android `2c40df9`. La ejecución de Gradle de este turno chocó con un archivo protegido de su caché. JUnit ejecutó la misma clase sin recompilar ni escribir en esa caché. Completó el emparejamiento, el envío y el estado `done`. Windows guardó un vídeo con SHA-256 `73adba2891f885856db29a68355719c72ae7184252a68e8576985fb19ac4810e`, idéntico al de la fuente. Registro `spikes/evidence/m7-phone-kotlin-direct-loopback-20261123.log`.

El 22 de noviembre repetí PhoneLinkLiveTest con la revisión Android que contiene la corrección c9d850d. Gradle trabajó sin conexión. El controlador Windows abrió el receptor en 127.0.0.1, verificó los motores y aceptó únicamente el teléfono y el vídeo sintéticos de la prueba. El cliente rechazó el código ya usado y la huella errónea. Pasaron las comprobaciones de recibos y autenticación. El estado llegó a done y el único vídeo guardado coincidió en SHA-256 con el original. El ensayo usó los servicios nativos de la aplicación, sin una ventana WebView2. Queda el recorrido entre dos dispositivos en una red privada.

Registros `spikes/evidence/m7-phone-kotlin-native-live-20261122.log` y `spikes/evidence/phone-jvm-source-20261122.json`.

## Cliente Kotlin contra el receptor con la compuerta

26 de noviembre (Claude). `PhoneLinkLiveTest` de `claude/phone-link` contra la ventana aislada del ejecutable `36a71893…446431`, con el receptor en bucle invertido: 1 prueba, 0 fallos. Emparejó, comprobó el código de un solo uso, la huella errónea, la repetición, el conflicto de identificador, la firma alterada y el identificador desconocido. La ventana pidió aprobar el enlace local y descargó el vídeo por la compuerta. La salida tiene el mismo SHA-256 que la fuente (`22670cbe…68a`, 12.344 bytes) y el puerto trampa no recibió conexiones. La ventana se manejó por un puerto de depuración de WebView2 en bucle invertido, abierto solo para ese proceso y cerrado al terminar. Queda el recorrido en un teléfono.

## Teléfono físico por la conexión de depuración

26 de noviembre (Claude, autorizado por Sebas). Samsung con una versión de prueba instalada aparte; receptor en bucle invertido de la ventana aislada `36a71893…446431`, alcanzado con `adb reverse`, sin tocar el cortafuegos. El primer emparejamiento cerró la app Android al guardar la clave; quedó corregido en `claude/phone-link`. Windows conservó ese emparejamiento sin dueño y se quitó desde Ajustes. Con la corrección: emparejar y confirmar; un enlace local aprobado se descargó con el SHA-256 de la fuente y sin pisar la copia anterior; otro rechazado no hizo ninguna petición; una redirección aprobada hacia otro puerto local falló con `phone_destination_blocked` y el puerto trampa quedó sin conexiones; con el receptor apagado, dos envíos quedaron en espera, uno se canceló y el otro llegó al reintentar; al quitar el PC desapareció la entrada de Compartir. La app mostró cada estado. Queda la red local: Windows clasifica la Wi-Fi como pública y no se probó el cortafuegos.

## Actividad de los teléfonos vinculados

26 de noviembre. Ajustes distingue registros antiguos cuya actividad se desconoce, teléfonos nuevos sin envíos y teléfonos que ya enviaron enlaces. Muestra la fecha si el registro la incluye. Una prueba del almacén conserva los campos ausentes en un registro antiguo y verifica que marcar un envío conserva los ajustes actuales y jamás recrea un teléfono retirado. Otra prueba aislada en Windows abrió el almacén cifrado y provocó dos fallos de escritura. El fallo del recibo dejó el teléfono sin envíos. El fallo de la marca conservó el recibo y su respuesta. Un envío nuevo reintentó la marca, que sobrevivió a la reapertura. Los siguientes enlaces conservaron el mismo registro cifrado. Los tres estados pasaron en la interfaz simulada en inglés y español.

## Conexión directa por Wi-Fi

4 de diciembre. Con el Samsung autorizado por Sebas, confirmé que la conexión de control era por red. Windows y el teléfono tenían direcciones de la misma subred. Abrí un puerto TCP efímero en la dirección privada de Windows. El puerto recibió el mensaje sintético previsto desde la dirección Wi-Fi del Samsung. Cerré el puerto. No hizo falta tocar el cortafuegos. Esta prueba confirma la ruta de red. Quedan el emparejamiento y el envío desde QuietDLP por esa ruta.

La copia Android de prueba se identificó junto a la app oficial. No se abrió la app oficial ni se accedió a sus descargas. Tras la primera comprobación, la orden de reposo dejó al Samsung en `Dozing`, con la conexión por red activa. La última comprobación de red no volvió a confirmar ese estado de pantalla.

En la comprobación de las 07:59, Android Debug Bridge volvió a iniciar su servicio y no mostró al Samsung. El recorrido completo quedó aplazado con el entorno de Windows ya aislado. No se ejecutó la prueba de emparejamiento contra el teléfono.

Registros `spikes/evidence/m6-phone-pairing-status-unit-20261126.log`, `spikes/evidence/m6-phone-pairing-status-dpapi-20261126.log` y `spikes/evidence/m6-phone-pairing-status-js-20261126.log`. Falta comprobar los textos y su disposición en la ventana instalada. [Contrato del almacén](../PHONE-LINK.md#decisiones-tras-la-revisión-de-seguridad-2026-11-21).
