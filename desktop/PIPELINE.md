# PIPELINE · QuietDLP para Windows

Creado: 2026-11-16 · Última actualización: 2026-12-10 (Codex)

Plantilla de `app-pipeline`. Codex mantiene este archivo (casillas, fechas, decisiones, huecos, pendientes). Detalle de hitos: `docs/PLAN-HITOS.md`. Instrucciones de trabajo: `docs/ENCARGO-CODEX.md`.

**Estado del 10 de diciembre.** M1 a M6 están cerrados, 6 de 9. Claude registró el cierre de M4. [M1](docs/M1-CIERRE.md) · [M2](docs/M2-CIERRE-PENDIENTES.md) · [M4](docs/M4-CIERRE-PENDIENTES.md#cierre-de-m4) · [M5](docs/M5-CIERRE.md#comprobación-final-en-windows) · [M6](docs/M6-ESTANDAR-COMUN.md#comprobación-final-en-windows).

## Estrategia de cierre

24 de noviembre de 2026. El 21 de noviembre, Sebas pidió seguir esta estrategia. Desde entonces pasaron la galería pública, los SRT separados, la división por capítulos y el envío desde el cliente Kotlin a Windows en bucle invertido. Los criterios vigentes y sus dependencias se recogen a continuación. [Estado comprobado](ESTADO.md) · [Galería](docs/evidence/M4-GALERIA-SINTETICA.md).

26 de noviembre. Se corrigió el límite de la vista previa de galería. Claude confirmó que el perfil sigue omitiendo las novedades pendientes, con los avisos añadidos en Windows. Quedan la identidad estable de las fotos, el recibo por suscripción e identidad y la descarga tras volver a resolver la galería. Ya se comprobó el guardado de actividad de los teléfonos vinculados. [Galería](docs/evidence/M4-GALERIA-SINTETICA.md#entrada-de-señalización-del-límite) · [Perfil](docs/evidence/M6-EXPORTAR-PERFIL.md#aviso-sobre-novedades-pendientes) · [Enlace con el teléfono](docs/evidence/M7-ENLACE-TEL-WINDOWS.md#actividad-de-los-teléfonos-vinculados).

27 de noviembre. Pasaron la suite completa y la Papelera de Windows con datos aislados. M5 verificó descargas en ambos modos, la confirmación por teclado y el filtro de 5.000 filas. M8 cotejó los comandos y los recursos de la compilación. Las fichas de revisión indican qué falta comprobar. [M5](docs/M5-CIERRE.md) · [M8](docs/M8-CIERRE.md).

### Inventario de cierre

10 de diciembre. Pasaron 584 pruebas de Rust y 202 de interfaz y herramientas, formato, Clippy y compilación PE x64 `52d98397…0a707`. Siete ensayos dirigidos cubrieron la entrega de credenciales ficticias. Narrator emitió voz al enfocar seis controles de una copia aislada. Quedan el texto de los avisos de progreso por voz y la escala real de Windows al 200 %. M8 verificó e incorporó tres avisos de FFmpeg. [Paridad de M7](docs/evidence/M7-PARIDAD.md) · [Avisos](docs/evidence/M8-AVISOS-DE-MOTORES.md#versiones-declaradas-por-el-paquete-de-ffmpeg).

9 de diciembre. M8 atendió las observaciones de caché, permisos de tubería, reaperturas, caducidad y alcance de las cookies de WebView2 de la ficha de cierre de M4. Pasaron 32 pruebas de Seguimiento, 12 del almacén y cinco de tuberías. WebView2 confirmó los avisos al 25 % y al terminar con Detalles abierto y el foco dentro del diálogo. Esa compilación comprobó también la galería con caché en memoria y precede los dos últimos cambios de sesiones. [M8](docs/M8-CIERRE.md#sesiones-y-tuberías-privadas) · [Avisos de progreso](docs/evidence/M5-TEXTO-Y-ZOOM.md#avisos-de-progreso-en-detalles).

9 de diciembre. M7 corrigió el destino del aviso accesible de progreso con Detalles abierto. Pasaron 202 pruebas de interfaz y herramientas y el recorrido en Chromium con dos tareas en ambos idiomas. Sigue pendiente la comprobación sonora de Narrator. M8 cotejó los cinco ejecutables ya empaquetados y verificó los textos de licencia de QuickJS-NG y mimalloc dentro de los archivos fuente de sus revisiones. [Avisos de progreso](docs/evidence/M5-TEXTO-Y-ZOOM.md#avisos-de-progreso-en-detalles) · [Fuentes de los motores](docs/evidence/M8-AVISOS-DE-MOTORES.md#archivos-de-fuentes-de-los-motores).

9 de diciembre. M8 verificó 278 archivos de dependencias Rust y confirmó que los avisos ya empaquetados coinciden con los regenerados. Dos compilaciones con la receta de NSIS que conserva los datos dieron el mismo paquete de ensayo. Coincidieron sus 35 archivos extraídos e instalados. Pasaron la retirada con datos sintéticos y la comprobación de firma sobre una copia del mismo paquete. [Revisión de M8](docs/M8-CIERRE.md).

9 de diciembre. M7 suma 19 de 21 funciones verificadas. El script de rendimiento pasó con historial vacío y de 5.000 entradas en la copia instalada y está listo para Windows limpio. M8 añadió los avisos de cuatro bibliotecas de FFmpeg y cotejó 32 archivos extraídos e instalados. La retirada conservó ambas colas de ensayo. Siguen pendientes la auditoría y los requisitos de redistribución. [Paridad](docs/evidence/M7-PARIDAD.md) · [M8](docs/M8-CIERRE.md).

9 de diciembre. Ajustes se recupera al cerrar con la X la ventana privada de sesión. Pasaron dos regresiones de interfaz y el cierre y reapertura en WebView2. La batería pasó con 780 pruebas. El instalador de ensayo actualizado pasó el cotejo por extracción de 32 archivos. Siguen abiertos los criterios de cierre de M7 y M8. [Estado](ESTADO.md) · [M8](docs/M8-CIERRE.md).

9 de diciembre. La herramienta portátil mide la primera interacción hasta que aparece el buscador de Ajustes. Pasó en la compilación y en la instalación actual, con menos de 1,5 s y 200 MB en cada escenario. La instalación de ensayo cotejó 32 archivos y conservó ambos historiales al retirar la copia. Quedan Windows limpio, el audio de Narrator y los demás criterios de la tabla. [Medición](docs/evidence/M7-LECTURA-HISTORIAL-GRANDE.md#medición-reproducible-en-otro-equipo) · [Revisión de M8](docs/M8-CIERRE.md).

9 de diciembre. M8 reunió los textos de licencia de x264 y x265 y los comprobó en el instalador actualizado. Pasaron 780 pruebas y el cotejo de 34 archivos extraídos e instalados. Se retiró la instalación de ensayo y se conservó el marcador de datos. El ejecutable es el mismo que se midió en M7. [Revisión](docs/M8-CIERRE.md).

9 de diciembre. M8 cotejó las bibliotecas de yt-dlp y añadió el aviso del cargador de su receta. Pasaron cinco pruebas de avisos y el cotejo de 35 archivos extraídos e instalados. La cola de la prueba de M7 usó los motores instalados para convertir AIFF a FLAC y conservó las 96.000 muestras. Tras retirar la copia, quedaron ambos archivos y el historial. La paridad permanece en 19 de 21. [M8](docs/M8-CIERRE.md) · [Conversión](docs/evidence/M7-SECUENCIAS-DE-COLA.md#conversión-de-aiff-a-flac).

9 de diciembre. El ensayo de firma verificó una copia del paquete `06727999…1a860` mediante el plugin de Tauri. Rechazó cinco casos, incluida una firma válida hecha con otra clave de prueba. El paquete original y el registro de publicación conservaron sus huellas. Quedan la clave pública de distribución y la instalación mediante el actualizador. [Actualizador](docs/evidence/M1-M6-CONSULTA-APP.md#transporte-del-instalador).

| Hito | Evidencia que se conserva | Criterios que faltan |
| --- | --- | --- |
| M1–M3 | Riesgos y pila aceptados por Claude. Instalación de prueba, descarga real, recuperación tras cierre forzado y retirada conservando los datos. Núcleo y vectores de Android cotejados. | Abrir una regresión concreta si un cambio rompe un criterio ya comprobado. |
| M4 · Cerrado | Claude cerró M4 el 9 de diciembre tras la batería de cola, almacenes, archivos y sesiones. Sebas eligió incluir claves de sitios y ventana de acceso en 0.1. | La paridad pendiente de sesiones se sigue en M7 y las correcciones de seguridad pendientes en M8. [Lista de M4](docs/M4-CIERRE-PENDIENTES.md#cierre-de-m4). |
| M5 · Cerrado | Descargas con teclado en ambos modos, historial de 5.000 filas, Papelera, Ctrl+V y arrastre entre aplicaciones, abrir y salir desde la bandeja, progreso en la barra de tareas y ajuste de la X. Pasó la batería completa el 7 de diciembre. | El protocolo registrado y el ensayo con la candidata instalada corresponden a M9. [Ficha del hito](docs/M5-CIERRE.md). |
| M6 · Cerrado | Buscador, paletas, aviso de 20 segundos, notas y perfil desde el ejecutable extraído. Se comprobó el portapapeles real de Comentarios, el formulario de GitHub con datos sintéticos y el cambio de tema real con la misma ventana abierta. | Perfil tras instalar en M9. Aviso, notas e instalación desde el canal firmado al publicar. [Estándar común](docs/M6-ESTANDAR-COMUN.md). |
| M7 | Historial de 5.000 filas, estabilidad automatizada con cinco descargas, recuperación de red, motor alterado, descarga de 256 MiB, falta de espacio en disco real, listas en ambos modos y envío desde el Samsung mediante túnel. | Completar paridad y accesibilidad, repetir el consumo en Windows limpio y comprobar el envío directo por una red autorizada. [Paridad](docs/evidence/M7-PARIDAD.md) · [Estabilidad](docs/evidence/M7-SECUENCIAS-DE-COLA.md#secuencia-automatizada-en-la-ventana-de-windows) · [Teléfono](docs/evidence/M7-ENLACE-TEL-WINDOWS.md#teléfono-físico-por-la-conexión-de-depuración). |
| M8 | Pasó la descarga pública por HTTPS desde un teléfono simulado. Se cotejaron 62 comandos Tauri y 34 archivos de la copia instalada de ensayo. F12 y Ctrl+Mayús+I pasaron en un paquete anterior. Las fuentes oficiales firmadas de FFmpeg 9.0.2 coinciden con la revisión que cita Gyan. | Quedan la auditoría final de Claude, la receta y los parches de Gyan, las fuentes de sus bibliotecas estáticas y las condiciones de redistribución pendientes. El cotejo se repetirá en la candidata final. [Revisión](docs/M8-CIERRE.md). |
| M9 | Hubo reconstrucciones idénticas en el mismo equipo, cotejo de 19 recursos y firma temporal con cuatro rechazos. El instalador archivado de 108.956.011 bytes conserva su huella y sigue bloqueado para publicación. | Reconstrucción desde cero y un ciclo de instalación, actualización y retirada conservando los datos en un entorno limpio. [Candidata de ensayo](docs/evidence/M9-RECONSTRUCCION-20261119.md). |

4 de diciembre. M4 sigue como primer hito abierto. Una foto retirada conserva su recibo y queda fuera de las novedades. En la ventana Windows, Seguimiento mostró el aviso de más de 500 y las seis páginas de 501 fotos de prueba. Se conservaron todas al cerrar. Quedan los recorridos con fuentes públicas y el alcance de las claves de sitios y la ventana de sesión. En M5 pasó el interruptor de modo. La hoja de estilos medía 16 px en Simple y 14–16 px en Avanzado. En M6 se cotejó el diagnóstico en el portapapeles y Windows aceptó abrir el borrador. Quedan su comprobación en el navegador y el cambio real de tema. [Seguimiento](docs/evidence/M4-SEGUIDOS-FOTOS.md) · [M5](docs/M5-CIERRE.md) · [M6](docs/M6-ESTANDAR-COMUN.md).

El alcance de M7 incluye 21 funciones obligatorias de Android. Hay 19 verificadas y dos parciales. A15 pasó con una galería HTTPS que exige clave. A18 pasó al copiar y pegar una ruta UNC por SMB en bucle invertido. A17 y A23 conservan pendientes el acceso con una cuenta autorizada y la comprobación de audio y escala de accesibilidad. La parte de A20 que cuenta en M7 ya pasó. La actualización instalada de la app y la huella de la firma (A24) se verifican al publicar. [Matriz](replica/features.csv) · [Paridad](docs/evidence/M7-PARIDAD.md) · [Redmi](docs/ANDROID-INSTALACION-REDMI.md).

La revisión del 4 de diciembre comprobó que Seguimiento identifica las fotos con huellas y evita guardar una copia de la dirección antigua en la cola. Un reintento después de reabrir reconoció recibos anteriores y nuevos. La entrega automática de una fuente sintética mixta admitió un vídeo y dos fotos y no repitió las admisiones en la revisión siguiente. Una foto completada conserva su marca de novedad al retirar su dirección temporal, incluso después de reabrir. La prueba de publicación respetó el archivo del mismo nombre. [Seguimiento](docs/evidence/M4-SEGUIDOS-FOTOS.md#marca-de-novedad-después-de-publicar-una-foto).

### Orden de ejecución

7 de diciembre. Pasó `tools/check.ps1 -Shell` con red local habilitada para las pruebas. En M4 se completó la transferencia de la foto renovada con colisión y reapertura, y la galería sintética con audio original. Windows guardó dos fotos de dominio público y verificó los avisos de registro parcial de Seguimiento. La Puerta 2 queda lista para Claude, con el alcance de sesiones y los dos recorridos públicos pendientes. [M4](docs/M4-CIERRE-PENDIENTES.md).

5 de diciembre por la noche. M4 rechaza una galería truncada y espera los dos motores en la primera revisión de una página mixta importada. Pasaron las regresiones con reapertura, las pruebas de publicación y conversión y la compilación x64. Siguen pendientes la transferencia local, los recorridos con fuentes públicas y la decisión sobre claves de sitios y ventana de sesión. [Seguimiento](docs/evidence/M4-SEGUIDOS-FOTOS.md#límite-de-la-fuente-y-primera-revisión-de-un-perfil).

5 de diciembre. Seguimiento distingue dos fotos con la misma dirección, conserva un recibo por identidad y rechaza una selección desactualizada. La prueba de transferencia sigue pendiente por la restricción de conexiones locales. [Seguimiento](docs/evidence/M4-SEGUIDOS-FOTOS.md#fotos-distintas-que-comparten-una-dirección).

1. **Mantener el cierre de M4.** Claude registró el cierre el 9 de diciembre con las regresiones de la Puerta 2 aprobadas. La presentación con audio original y la fuente mixta de Seguimiento pasaron en ventana como parte de M7. [Cierre de M4](docs/M4-CIERRE-PENDIENTES.md#cierre-de-m4).
2. **Cotejar el acceso guardado.** La clave de sitio pasó con la galería de ensayo. WebView2 capturó una cookie ficticia y la recuperó cifrada al reabrir. Un ensayo separado pasó la descarga directa HTTPS protegida. Queda el recorrido con una cuenta autorizada. La importación `cookies.txt` conserva su alcance de almacenamiento en 0.1. [Sesiones](docs/evidence/M4-IMPORTACION-SESIONES.md).
3. **Completar ENLACE-TEL por red local.** Pasó la descarga pública por HTTPS con la compuerta. El cliente Kotlin y el Samsung completaron el recorrido mediante el túnel de depuración. Quedan el envío directo por red autorizada y el cotejo del texto sobre la compuerta en la candidata. [Enlace con el teléfono](docs/evidence/M7-ENLACE-TEL-WINDOWS.md).
4. **Reunir las pruebas de Windows pendientes.** Comprobar el audio de Narrator, la escala real al 200 % y el consumo con historial de 5.000 filas en Windows limpio. Para la candidata, reservar el perfil tras instalar, el actualizador y el protocolo registrado. La clave pública y una publicación válida son dependencias de la actualización de producción. [Paridad](docs/evidence/M7-PARIDAD.md).
5. **Auditar el conjunto estable para M8.** Claude revisa el código. Quedan las condiciones de Visual C++, las fuentes correspondientes a los binarios de FFmpeg y la comprobación de la candidata final. [Revisión](docs/M8-CIERRE.md) · [Fuentes y avisos](docs/evidence/M8-AVISOS-DE-MOTORES.md).
6. **Generar la candidata de M9 cuando el código esté estable.** Reutilizar el procedimiento de empaquetado ya comprobado. Reservar una reconstrucción intermedia para cambios en la receta, recursos o pruebas que exijan instalación. En la misma candidata, reconstruir desde cero y hacer el ciclo de instalación, actualización y retirada con datos sintéticos. Aprovechar esa instalación para completar los ensayos pendientes de M6–M8, verificar los avisos, la firma de prueba y la simulación de publicación. Si una corrección cambia el paquete, repetir la prueba afectada y el cotejo de la nueva huella.

Mantener una ficha principal abierta. Cuando una dependencia real la detenga, registrar el motivo, quién puede resolverlo y qué prueba permitirá retomarla. Continuar con una ficha independiente. Ejecutar la prueba dirigida al terminar cada cambio y la batería completa al cerrar una tanda. Reutilizar la carpeta de compilación verificada y retirar los duplicados regenerables después del cotejo. Mantener `ESTADO.md`, la matriz y la coordinación con Claude al día con la evidencia de cada cierre. Las instalaciones de ensayo, los dispositivos y la firma de distribución conservan sus permisos respectivos.

Control del 21 de noviembre. La primera prueba JVM vinculó el cliente Android a Windows y se detuvo al leer la respuesta de un código ya usado. La corrección del cliente queda con Claude. Las pruebas de Windows verificaron la segunda comprobación antes de lanzar el motor, la ranura reservada para emparejar y el aviso de red pública o desconocida. Quedan la compuerta por conexión, el reinicio del enlace y la prueba en una red aparte. La instalación desde el actualizador sigue pendiente de la clave pública de distribución. [Receptor](docs/evidence/M7-ENLACE-TEL-WINDOWS.md) · [Actualizador](docs/evidence/M1-M6-CONSULTA-APP.md).

Control del 21 de noviembre. M4 guardó y recuperó 1.000 fotos pendientes de una galería sintética. La vista previa avisa si hay más archivos. Queda el ensayo remoto. [Galería](docs/evidence/M4-GALERIA-SINTETICA.md).

Control del 21 de noviembre. M6 restauró el perfil completo desde el ejecutable extraído del último paquete. M9 comprobó 19 recursos, firma de ensayo y seis bloqueos de publicación. Quedan la instalación limpia, la actualización y la retirada. [Perfil](docs/evidence/M6-EXPORTAR-PERFIL.md) · [Paquete](docs/evidence/M9-RECONSTRUCCION-20261119.md).

Control del 21 de noviembre. M5 y M7 pasaron el recorrido de teclado del aviso del teléfono al 200 %. M8 comprobó la clasificación inicial de destinos y dejó abierta la revisión de DNS posterior y redirecciones del motor. [Ensayo](docs/evidence/M7-ENLACE-TEL-WINDOWS.md).

Control del 21 de noviembre. El receptor de enlaces desde Android entra en M7 y su revisión de seguridad en M8. La bandeja de Windows valida los enlaces y conserva los anteriores cuando falla un lote. Quedan las fases WA–WD del [contrato](docs/PHONE-LINK.md).

Control del 21 de noviembre. WA comprobó HTTP, TLS, firma, límites y liberación del puerto en ensayos aislados. M8 cotejó 275 archivos Cargo. Quedan activar el receptor desde Ajustes, guardar su certificado y completar el envío a la cola. [Contrato](docs/PHONE-LINK.md) · [Avisos](docs/evidence/M8-AVISOS-WINDOWS.md).

Control del 21 de noviembre. En la ventana de Windows se comprobó el QR, la confirmación de emparejamiento y la descarga de un enlace privado tras aprobarlo. Los 59.730 bytes coinciden con la fuente sintética y el reenvío conservó un solo trabajo. Queda la prueba entre dispositivos. [Ensayo](docs/evidence/M7-ENLACE-TEL-WINDOWS.md).

Control del 21 de noviembre. M9 obtuvo el mismo SHA-256 en dos empaquetados de la versión que probó el receptor del teléfono. Cotejó 19 recursos, incluidos los cinco motores y el aviso de la biblioteca QR. Quedan la reconstrucción desde cero y el ciclo instalado. [Candidata](docs/evidence/M9-RECONSTRUCCION-20261119.md).

Control del 21 de noviembre. M4 comprobó en Windows el vídeo creado desde una galería guardada en Historial. El audio se eligió en el selector y la tarea terminó con teclado. El MP4 se cotejó con FFprobe y con la huella de la cola. Queda integrar el audio del enlace original. [Recorrido](docs/evidence/M4-GALERIA-SINTETICA.md).

Control del 21 de noviembre. M8 y M9 cotejaron 19 archivos de la candidata de prueba, incluidos los dos avisos nuevos del motor de galerías. El paquete guarda los datos al desinstalar según la receta. Queda repetir instalación, actualización y retirada en Windows. [Paquete de prueba](docs/evidence/M9-RECONSTRUCCION-20261119.md).

Control del 21 de noviembre. M7 añadió una secuencia reproducible de pausas, cancelaciones y reanudaciones. En ventana, cinco vídeos empezaron, uno se canceló y cuatro se reanudaron desde sus parciales. Las cuatro salidas coinciden con la fuente y los 19 procesos capturados terminaron. Queda automatizar las acciones al azar en la ventana. [Pruebas](docs/evidence/M7-SECUENCIAS-DE-COLA.md).

Control del 21 de noviembre. M9 cotejó 17 archivos del nuevo instalador aislado, verificó su firma de ensayo y confirmó los ocho bloqueos de publicación. Queda ejecutar el ciclo de instalación, actualización y retirada. [Paquete de prueba](docs/evidence/M9-RECONSTRUCCION-20261119.md).

Control del 21 de noviembre. M4 conectó la descarga de fotos de la selección con la cola. El ensayo local comprobó el rango, la publicación con colisión y el fallo aislado. La ventana mostró la foto terminada y la fila se conservó al reabrir. Pasaron 596 pruebas ordinarias. M8 cotejó 51 comandos protegidos. [Galería](docs/evidence/M4-GALERIA-SINTETICA.md).

Control del 21 de noviembre. M1/M8 cotejaron la DLL de WebView2 contra el SDK oficial y añadieron su aviso de terceros al paquete. Pasaron cinco pruebas de avisos. Queda comprobar los archivos en el instalador final. [WebView2](docs/evidence/M8-AVISOS-WINDOWS.md).

Control 23:57 Bogotá. M4 conectó la vista previa de fotos en Avanzado. En Windows se verificaron el aviso de dirección local, la cancelación y la retirada del resultado al cambiar el enlace. Pasaron 594 pruebas. Quedan la descarga y la publicación desde la cola. [Galería](docs/evidence/M4-GALERIA-SINTETICA.md).

Control 23:20 Bogotá. M4 ejercitó el motor de galerías fijado con una página sintética. La consulta enumeró tres fotos y el rango elegido guardó dos, con sus huellas intactas. Queda conectar la prueba a la cola y a la ventana. [Galería de prueba](docs/evidence/M4-GALERIA-SINTETICA.md).

Control 23:14 Bogotá. M4/M7 verificaron que el Explorador selecciona un vídeo sintético con ruta local de 318 caracteres. La cola y el archivo conservaron sus huellas. [Prueba de ruta larga](docs/evidence/M4-MOSTRAR-EN-EXPLORADOR.md).

Control 23:12 Bogotá. M1/M6 conectaron la búsqueda de versiones de Windows al arranque con la preferencia de avisos. La búsqueda manual sigue disponible. Pasaron 592 pruebas y la inspección del ejecutable. Quedan la prueba con una publicación válida y la instalación verificada. [Consulta](docs/evidence/M1-M6-CONSULTA-APP.md).

Control 23:02 Bogotá. M4 abrió un vídeo sintético desde Historial en el reproductor de Windows. Se vieron dos tramos y coincidieron las huellas del vídeo, la cola y los ajustes. [Apertura de archivos](docs/evidence/M4-MOSTRAR-EN-EXPLORADOR.md).

Control 22:50 Bogotá. M2 superó la retirada de la copia de prueba conservando datos. Coinciden las huellas de 12 archivos, incluidos los ocho vídeos y la cola con sus diez trabajos. Se retiraron el acceso de Inicio, el protocolo y la entrada instalada. Queda la revisión de Claude. [Evidencia](docs/evidence/M2-INSTALACION-REAL.md).

Control 22:21 Bogotá. M7 observó que Ajustes ya respondía a los 1.344 ms tras reabrir una copia aislada. La cifra incluye la latencia de observación. Queda repetir con perfiles nuevos. [Tiempo de arranque](docs/evidence/M7-LECTURA-HISTORIAL-GRANDE.md).

Control 22:15 Bogotá. M4/M7 verificaron cinco transferencias simultáneas con la ventana abierta. El grupo pausó cinco parciales y retomó desde el byte guardado de cada uno. Los cinco vídeos terminaron con la huella de la fuente. La tarea de control quedó igual. [Grupos](docs/evidence/M4-ACCIONES-DE-GRUPO.md). [Consumo](docs/evidence/M7-LECTURA-HISTORIAL-GRANDE.md).

Control 22:12 Bogotá. M9 generó un instalador NSIS de prueba de 104,05 MiB en la carpeta de verificación. Pasaron la firma de actualización de prueba, la versión y el rechazo del archivo manipulado o truncado. Queda probar instalación, actualización y retirada. [Paquete](docs/evidence/M9-RECONSTRUCCION-20261119.md).

Control 22:00 Bogotá. M4 verificó en Windows la selección, el orden y la creación de un vídeo local de dos fotos. La cola y el historial mostraron el 100 % y se conservaron las tres entradas. Pasaron 589 pruebas ordinarias. Queda el flujo desde una galería. [Presentación](docs/evidence/M4-PRESENTACION-SINTETICA.md).

Control 21:38 Bogotá. M4 conectó el generador de presentaciones al procesamiento local. Pasaron la verificación de cuatro formatos de foto, los casos de registro fallido y colisión, 585 pruebas y el ejecutable de verificación. Quedan cola y selectores. [Presentación](docs/evidence/M4-PRESENTACION-SINTETICA.md).

Control 19:50 Bogotá. M6 comprobó el editor en español e inglés, con rechazo por contraste, guardado con Enter al 200 % y cancelación de retirada. El límite conserva las 12 paletas existentes. Pasaron 584 pruebas y la inspección del ejecutable de verificación. [Editor](docs/evidence/M6-EDITOR-DE-PALETAS.md).

Control 14:57 Bogotá. M6 comprobó en Windows el aviso simulado de 20 s, los dos idiomas y temas, la caducidad, el cierre y la acción con Enter al 200 %. Pasaron 578 pruebas y la inspección del ejecutable alternativo. Quedan el aviso de una versión real al arrancar y la instalación verificada. [Aviso](docs/evidence/M6-AVISO-DE-ACTUALIZACION.md).

Control 14:36 Bogotá. M4/M7 verificaron reanudar y pausar cinco trabajos desde Detalles. La tarea separada quedó intacta. El entorno bloqueó la conexión local y quedan las transferencias efectivas con la ventana abierta. [Grupos](docs/evidence/M4-ACCIONES-DE-GRUPO.md).

Control 11:59 Bogotá. M7 midió dos períodos de CPU y memoria del ejecutable y sus seis descendientes WebView2 con un historial sintético de 5.000 entradas. La muestra tras 24 s de espera dio 1,35 % de un núcleo lógico y 214,10 MiB de memoria privada. [Rendimiento](docs/evidence/M7-LECTURA-HISTORIAL-GRANDE.md).

Control 11:56 Bogotá. M8 actualizó la documentación de producto y el borrador bilingüe con evidencia del ejecutable de desarrollo. El cotejo estático confirmó la comprobación de entrada de los 45 comandos nativos registrados. Falta el cotejo con la candidata instalada. [Requisitos base](docs/REQUISITOS-BASE.md).

Control 11:50 Bogotá. M9 verificó dependencias, compilación previa y 574 pruebas. Windows bloqueó la recompilación de recursos y la nueva ejecución de NSIS. Restauré por SHA-256 el release verificado y el paquete previo. La prueba de firma del paquete anterior pasó sin red. [Reconstrucción](docs/evidence/M9-RECONSTRUCCION-20261119.md).

Control 11:42 Bogotá. M6 verificó las paletas personales importadas, su selección para claro y oscuro, la reapertura y el recorrido de perfil en español e inglés. Pasaron 574 pruebas. [Perfil y paletas](docs/evidence/M6-EXPORTAR-PERFIL.md).

Control 11:28 Bogotá. M7 actualizó la paridad de Android. El buscador de Ajustes queda verificado. Se registran 16 funciones parciales y cinco pendientes de incorporar. [Paridad](docs/evidence/M7-PARIDAD.md).

Control 11:20 Bogotá. V5 completó el ensayo de lectura de cookies de una ventana WebView2 con datos sintéticos. Encontró la cookie de la URL prevista y la excluyó de otra ruta y otro origen. [Sesiones de prueba](docs/evidence/V5-COOKIES-LOCALES.md).

Control 11:16 Bogotá. M1/M5 añadieron la bandeja opcional y comprobaron el cierre seguro cuando Explorer no acepta el icono. La instancia abierta recibió una URI con Unicode. El foco de Ajustes se mantuvo visible tras guardar. [Bandeja y reapertura](docs/evidence/M1-M5-BANDEJA.md).

Control 11:11 Bogotá. M4 verificó el render de una presentación de una y dos fotos con audio sintético. La ficha sigue abierta por la integración con la cola. [Presentación](docs/evidence/M4-PRESENTACION-SINTETICA.md).

Control 09:21 Bogotá. M7 repitió el recorrido de 5.000 entradas con el release actual. M8 verificó la DLL fijada y el control de entrada en las 45 acciones Tauri. M9 cotejó el instalador previo y la simulación de publicación con el estado real. [Historial](docs/evidence/M7-LECTURA-HISTORIAL-GRANDE.md). [Revisión](docs/evidence/M8-AVISOS-WINDOWS.md). [Instalador](docs/evidence/M9-RECONSTRUCCION-20261119.md).

Control 09:17 Bogotá. M5 conserva una fila de cola visible en modo Avanzado al 200 % y al tamaño mínimo. Probados teclado, Detalles y búsqueda de historial. M6 probó en la misma copia los cambios entre Obsidian y Paper y el seguimiento del tema oscuro. [Tamaño y zoom](docs/evidence/M5-TEXTO-Y-ZOOM.md). [Apariencia](docs/M6-ESTANDAR-COMUN.md).

Control 07:45 Bogotá. M4 muestra el resumen de grupo en la cola. En ventana pasaron zoom del 100 % al 200 % y el recorrido de Tab y Enter a Detalles. Pasaron 125 pruebas de interfaz. [Grupos](docs/evidence/M4-ACCIONES-DE-GRUPO.md).

Control 07:35 Bogotá. M4 conectó las acciones de grupo en Detalles y verificó la cancelación aislada en ventana. Pasaron las pruebas de persistencia, fallo de escritura, interfaz y compilación. [Acciones de grupo](docs/evidence/M4-ACCIONES-DE-GRUPO.md).

Control 07:24 Bogotá. V4 de M1 conectó la consulta manual del canal Windows y M6 muestra sus notas formateadas. Pasaron el ensayo con respuestas sintéticas, el recorrido del botón en la ventana aislada, 122 pruebas de interfaz y 45 de la aplicación. [Consulta de la app](docs/evidence/M1-M6-CONSULTA-APP.md).

Control 04:28 Bogotá. M5 pasó el recorrido por teclado de las pestañas de Ajustes, el paso al panel y la vuelta al buscador. Pasaron 120 pruebas de interfaz y la inspección del ejecutable. Queda Narrator. [Recorrido de Ajustes](docs/evidence/M5-TEXTO-Y-ZOOM.md).

Control 00:50 Bogotá. Batería general en verde con 374 pruebas Rust ordinarias, 119 de interfaz y 21 de herramientas. Pasaron además 45 pruebas nativas de la app y la inspección de su ejecutable. M3 es el único hito cerrado.

Control 00:45 Bogotá. El ensayo M9 volvió a verificar el instalador anterior y las diez pruebas de herramientas. Cotejé la presencia de la copia fija M2, los diez trabajos y los ocho MP4 de prueba. M8 tiene un borrador bilingüe de notas para cotejar con la candidata. M3 sigue siendo el único hito cerrado.

Control 00:43 Bogotá. Comentarios muestra los cuatro datos del borrador antes de ofrecer Abrir en el navegador. La nueva compilación pasó pruebas de interfaz y nativas, Clippy e inspección PE. Confirmé en ventana la vista previa y dejé pendientes el navegador y el portapapeles reales. [Comentarios](docs/evidence/M6-COMENTARIOS.md).

Control 00:35 Bogotá. M8 tiene el cotejo de requisitos base y la revisión inicial de los 42 comandos Tauri. La lista enlaza las evidencias y los pendientes para la candidata. [Requisitos base](docs/REQUISITOS-BASE.md).

Control 00:34 Bogotá. M6 agrupa los controles de Descargas, Cola y red y Apariencia. En Windows comprobé los grupos en inglés y que la pestaña activa conserva su visibilidad. Pasaron 117 pruebas de interfaz y la inspección del release. [Estándar de Ajustes](docs/M6-ESTANDAR-COMUN.md).

Control 00:25 Bogotá. La prueba nativa comprobó que Windows acepta y libera la petición temporal de mantener el equipo activo. Pasaron 41 pruebas del motor. Queda el ensayo durante la descarga en ventana. [M1 · Verificaciones pendientes](docs/M1-CIERRE-PENDIENTES.md).

Control 23:25 Bogotá. En Windows comprobé Enter en el buscador de Ajustes, el catálogo de 36 funciones y el historial de 5.000 tareas. Pasaron 116 pruebas de interfaz y la inspección del release. Los resultados y los criterios pendientes de M6 están en [Estándar común de Ajustes](docs/M6-ESTANDAR-COMUN.md). M3 sigue siendo el único hito cerrado.

Control 23:15 Bogotá. Enter en el buscador de Ajustes abre el primer resultado. Pasaron 115 pruebas de interfaz. Queda el recorrido en ventana y con Narrator.

Control 23:13 Bogotá. M4 incorporó «Abrir archivo» en el historial. Pasaron la prueba con abridor simulado, 44 pruebas nativas, 115 de interfaz y la inspección del release Windows. Quedan el recorrido con un reproductor y la Papelera.

Control 23:08 Bogotá. La compilación release de M1 pasó la inspección PE con el progreso y la prevención de suspensión. Reutilicé la carpeta de compilación y guardé el ejecutable en `target/verification-20261119/release`. Queda comprobar ambos avisos en el escritorio.

Control de espacio 19:20 Bogotá. Limpié 866 carpetas regenerables de `target/debug` y recuperé 30,20 GiB medidos en Windows. Verifiqué los dos instaladores de ensayo, el ejecutable release y la cola de 5.000 entradas. La compilación adicional queda pendiente. Evidencia `spikes/evidence/cleanup-debug-build-20261119.json`.

Control 19:18 Bogotá. M1 solicita mantener el equipo activo durante una descarga y retira la petición cuando termina la actividad. Pasaron 553 pruebas. El ensayo simula la petición. Quedan la compilación release y las comprobaciones en el escritorio.

Control 19:06 Bogotá. M1 calcula y envía el avance de trabajos activos a la barra de tareas cuando el usuario activa el ajuste. Pasaron 551 pruebas y Clippy. Quedan la compilación release, el recorrido visual en Windows y la prevención de suspensión.

Control 18:59 Bogotá. M7 cargó 5.000 entradas sintéticas en los servicios de QuietDLP y preparó el JSON de inicio en 499 ms. La búsqueda encontró la última fila en una mediana de 6,18 ms. Prueba en segundo plano. Queda observar la ventana y medir el arranque con WebView2.

Control 18:52 Bogotá. M6 acepta perfiles de Android con paletas que Windows aún no puede mostrar. La vista previa avisa de la sustitución y la app conserva las definiciones de paleta personal. Pasaron 548 pruebas y la compilación. Queda la prueba en ventana de este caso y la restauración conjunta.

Control 18:44 Bogotá. Las 547 pruebas y la compilación Windows pasaron. El buscador enfocó «Importar ajustes» y Espacio abrió el selector. En el diálogo real, cancelar conservó los ajustes y confirmar guardó el límite de cinco descargas simultáneas. El selector de exportación canceló sin crear un archivo. Quedan la restauración conjunta y Narrator.

Control 18:37 Bogotá. M5 mueve el foco al elegir un resultado de Ajustes. Pasaron 113 pruebas de interfaz. Faltan la prueba en ventana y Narrator.

Control 18:31 Bogotá. M7 comprobó cinco descargas concurrentes con un servidor local y el motor real. Terminaron con los SHA esperados y reaparecieron al abrir el historial. La ejecución duró 12,31 s. Queda el ensayo de rendimiento con la ventana activa. Evidencia `docs/evidence/M7-LECTURA-HISTORIAL-GRANDE.md`.

Control 18:26 Bogotá. Puse al día el README y siete filas de la matriz M7 con las pruebas registradas de seguidos, sesiones, historial, perfiles, actualizaciones, protocolo e instalador. Verifiqué 31 identificadores distintos y los enlaces locales del README. Quedan seis funciones por implementar y 23 parciales.

Control 18:23 Bogotá. M1/V1 probó seis nombres reservados con el publicador de Windows, incluidas la conservación del destino en una colisión y la verificación de identidad. Pasaron 10 pruebas de almacenamiento. Queda observar si aparece una consola durante el recorrido instalado.

Control 18:22 Bogotá. Pasaron 546 pruebas de la versión que añade vista previa y confirmación al importar ajustes. El ejecutable compilado pasó la inspección PE. La copia anterior sigue en la ruta habitual. Quedan el recorrido de importación en Windows y la restauración conjunta de ajustes, historial y páginas seguidas. Evidencia `docs/evidence/M6-EXPORTAR-PERFIL.md`. M3 sigue cerrado.

Control 16:58 Bogotá. Guardé un perfil portable desde la ventana Windows aislada y comprobé sus 25 campos. Pasaron 541 pruebas. Verifiqué en M7 las referencias de 320 casos Android.

Control 16:00 Bogotá. M9 reconstruido mediante el CLI fijado, 539 pruebas y nueve avisos en la receta final. Tamaño 108956011 bytes, SHA `ede583e5…69edc9`. Firma de prueba y cuatro rechazos comprobados. Ensayo de publicación bloqueado y paquete sin ejecutar. Quedan verificación en un entorno limpio y ciclos reales de instalación, actualización y retirada. Evidencia `docs/evidence/M9-RECONSTRUCCION-20261119.md`. M3 único cerrado.

Control 15:46 Bogotá. El Explorador abrió la carpeta aislada con el vídeo sintético seleccionado. La verificación de identidad rechaza archivos ausentes o sustituidos. 538 pruebas y release/PE correctos tras corregir el arnés de tuberías. Quedan apertura, Papelera y pruebas de rutas largas y de red. M4 abierto.

Control 12:56 Bogotá. Aviso oficial WebView2 1.0.3800.47 guardado y añadido a la receta del instalador. Regresión de destino y SHA correcta. Batería completa de 538 pruebas y release/PE correctos. Quedan el cotejo directo con el SDK y la comprobación del instalador final. M1 y M8 abiertos.

Control 12:49 Bogotá. Copiar la ruta desde Detalles verifica el archivo asociado al trabajo. Batería completa de 537 pruebas y release/PE correctos. Aviso ante archivo ausente comprobado en Windows en español y vídeo sintético restaurado. Copia positiva comprobada con adaptador simulado, pegado real pendiente. M1/V2 tiene muestra de reposo de la copia instalada y sus seis procesos WebView2. M2 manual pendiente. M3 único cerrado.

Control 12:32 Bogotá. B5 implementa confirmación de direcciones locales antes del motor y conserva enlaces locales de seguidos pendientes de selección. Batería completa de 534 pruebas y release/PE correctos. Diálogo, teclado, cancelación y descarga autorizada con SHA idéntico comprobados en ventana aislada EN/ES. M1 reúne V1–V6 y registra la firma válida de la DLL WebView2 y el aviso del SDK. Quedan cotejo de bytes con NuGet e inclusión del aviso. M2 manual pendiente. M3 único cerrado.

Control 10:55 Bogotá. Comprobación automática del motor conectada al arranque, a la política de red y al ajuste de Actualizaciones. Verificación completa con 529 pruebas y compilación Windows correcta. En ventana aislada el valor se conservó al reabrir y el aviso de la app siguió activo. Pendientes el recorrido por teclado, una release remota y el motor de galerías. M2 espera la prueba manual. M3 único cerrado.

Control 10:08 Bogotá. Selección de motor integrada en cola, inspección y sondeo. Prueba positiva y 15 regresiones de cola correctas. Verificación completa en `spikes/evidence/m4-engine-jobs-check.log`. Siguiente pendiente: planificador y avisos de actualización, sin contacto remoto hasta conectar la política de red. M2 espera la desinstalación manual de su copia autorizada. M3 único cerrado.

Control 10:03 Bogotá. Selección y SHA guardados juntos, reapertura verifica y mantiene abierta la copia con control de uso activo. Estado anterior sin huella permanece legible, pero no se ejecuta. 42 pruebas dirigidas y Clippy del motor correctos. Siguiente: usar esa selección en cola e inspección, con FFmpeg y QuickJS del paquete.

Control 10:01 Bogotá. Activación tras `--version` administrado y comprobación frente a una selección más nueva. Suite completa 359 Rust ordinarias, 36 nativas, 105 UI, 19 herramientas, formato, Clippy, release e inspección PE correctos. Pendiente selección verificada al reabrir y uso desde la cola.

Control 09:50 Bogotá. Preparación de una actualización del motor de descargas a partir de metadatos y SHA publicados, con hosts HTTPS limitados. 160 pruebas del núcleo, 35 del motor/transporte y Clippy correctos con respuestas sintéticas. Falta activar tras `--version`, enlazar con la cola y agendar comprobación.

Control 09:40 Bogotá. Gestor local de motores corregido para versiones con puntos, archivos parciales y reintento sin sobrescritura tras fallo de guardado. 52 pruebas dirigidas y Clippy correctos. Falta conectar origen oficial, transporte, comprobación real y cola. Limpieza del proyecto a las 09:33: 3,13 GiB regenerables retirados, paquete M2 y evidencias conservados.

Control 09:32 Bogotá. A1 completado, 346 Rust ordinarias, 36 nativas, 105 UI y 19 herramientas con release e inspección PE correctos. Se conserva la copia cuando el historial no se guarda, el contenido cambia, la identidad difiere o Windows la bloquea. M2 reinstalado con paquete fijo en su carpeta de pruebas. Sebas recibió instrucciones para retirarlo con «borrar datos» desmarcado. M3 único cerrado, M4 abierto.

Control posterior. Cuota semanal mostrada 0 % restante con uso ordinario todavía permitido. Acción de reinicio no disponible en las herramientas, crédito intacto. A1 ya puede conservar abierto y verificado el archivo publicado para impedir cambios o sustituciones durante la limpieza. 18 pruebas dirigidas correctas. Sigue pendiente registrar propiedad de la copia y ejecutar la limpieza tras guardar el historial. Retomar desde la prueba explícita roja en `queue_test.rs`.

Control 05:41 Bogotá. Validación completa de B1–B4 correcta, 339 Rust ordinarias, 36 nativas, 105 UI y 19 herramientas. Formato, Clippy y release/PE correctos. A1 continúa desde la prueba explícita roja de la copia privada retenida en `queue_test.rs`. Retirar ignored al corregir y cubrir también fallo de historial, SHA distinto y sustitución de archivo.

Control 05:40 Bogotá. Reanudación única de 05:30 ejecutada y retirada. Última consulta de cuota semanal: 1 % restante, reinicio intacto. Correcciones B1 a B4 guardadas por separado. A1 es la ficha activa. Línea base sintética y orden de persistencia comprobados en docs/M4-CIERRE-PENDIENTES.md. A2 ya cuenta con la medición local anterior.

Control M4 2026-11-19: rechazo de dominios de una etiqueta y cuatro sufijos públicos conocidos en la importación. Sesiones antiguas siguen abriendo y los ámbitos rechazados no se seleccionan. Dos regresiones rojas, 30 pruebas dirigidas correctas. La lista es parcial. Sigue limpieza de copias privadas con identidad, SHA y confirmación de historial.

Control M4 2026-11-19: fallo de la consulta de identidad Win32 devuelve identidad ausente. Regresión con NUL reproducida y corregida. 34 pruebas dirigidas correctas. Sigue alcance de cookies importadas.

Control M4 2026-11-19: colisión Win32 reconocida y comprobación del nombre sin seguir enlaces. Regresión roja confirmada y 36 pruebas dirigidas correctas. Variante de enlace colgante aplazada por privilegio Windows 1314 al crear el fixture (`m4-b2-*`). Sigue identidad de archivo.

Control M4 2026-11-19: resultado de conversión e inspección independiente de la limpieza privada. Publicación verificada permanece completada aunque se bloquee el temporal. Aviso y reintento al abrir verificados. Dos regresiones rojas, 20 pruebas dirigidas y Clippy del motor correctos (`m4-b1-*`). Sigue la corrección de colisiones de nombres.

Control M4 2026-11-19 00:51: transporte HTTPS acotado verificado con ring por cliente/confianza Windows, sin cookies ni proveedor global; lock 516→516 sin paquetes nuevos y avisos regenerados. -Shell completo 334 Rust/36 nativas/105 UI/19 herramientas/release/PE correcto, dos pruebas TLS explícitas y unión NTFS real correctas. docs/evidence/M4-HTTPS-TRANSPORTE.md. Aún sin gestor de versiones/IPC/UI ni cierre M1/M4. Siguiente: B1-B4 de Claude, regresión roja y commit separado. M2 manual aplazado hasta disponibilidad de Sebas; M3 único cerrado (1 de 9).

Control M9 2026-11-19 00:23: desinstalación final conserva datos: se retiran casilla y bloque genérico APPDATA por secciones NSIS fijadas/verificadas; hook adicional desactiva flag en paquete preliminar. Tres regresiones nuevas y 19 pruebas de herramientas correctas; transformación de script real y compilación NSIS correctas, artefacto solo de compilación sin metadato Tauri/ensayo de instalación, dos avisos de idioma conservados. Error al lanzar menú NSIS corregido y proceso propio cerrado. docs/evidence/M9-DESINSTALAR-CONSERVA-DATOS.md. Paquete fijo M2 anterior intacto; no instalar el artefacto directo. Sigue pendiente ensayo manual M2; M3 único cerrado (1 de 9). Continuidad única 00:30 y 05:30 creadas en este chat, sin duplicar. Sebas pide priorizar trabajo sin preguntas hasta aproximadamente 08:00, aplazando pasos con intervención.

Control M4 2026-11-19 00:03: raíces explícitas state_root/work_root conectadas a arranque, WebView, almacenes, cola, inspección/conversión. Carpetas conocidas inyectadas, parciales, limpieza registrada/vecino ajeno y diario de publicación tras reinicio comprobados. Fixture formato 2; antiguos rechazados sin migrar. -Shell pasó 330 Rust/36 nativas/105 UI/16 herramientas y falló en redundancia de fixture de Clippy; corregida, prueba afectada/Clippy nativo/release/PE restantes correctos, una prueba real de unión aplazada por acceso denegado. docs/evidence/M4-RAICES-ESTADO-TRABAJO.md. Release 405ee6d8...49bbf2; no GUI nueva ni rutas reales de usuario abiertas. Antes de otro paquete, resolver borrado genérico NSIS de ubicación antigua: nuevo instalador bloqueado, paquete fijo M2 intacto. Sebas anuló PARAR; trabajo activo. Nueva reanudación única continuar-quietdlp-a-las-00-30 sigue ACTIVE para hoy 00:30 Bogotá; no duplicar. M3 único cerrado (1 de 9).

Control activo 23:50: Sebas anuló expresamente el PARAR de Claude por error de comunicación y ordenó continuar; no hay pausa vigente. Respuesta Claude 23:40 leída: rustls directo aprobado con condiciones, raíces state/work decididas y C1-C4 aceptados. Ficha actual M4 de raíces en curso: DataRoots y Queue::open_at; cuatro pruebas de raíces/cola verdes, unión NTFS real aplazada (acceso denegado, una prueba ignorada explícita); conexión nativa/marker de fixture formato 2 en comprobación. No abrir fixtures antiguos con el release nuevo ni migrar/borrar datos. Último producto confirmado f7ef8cd: diagnósticos privados corregidos, -Shell 326 Rust/33 nativas/105 UI/16 herramientas/release/PE correctos. V5 Firefox solo sirve sobre snapshot SQLite coherente, lectura directa en caliente devolvió cero; docs/evidence/V5-FIREFOX-PERFIL-AISLADO.md. M2 retirada manual verificada pero Sebas marcó borrar datos: diez trabajos/ocho vídeos y tres almacenes intactos; repetir instalación para que él desinstale con borrar datos desmarcado sigue pendiente de acceso. Revisión automática anterior falló por límite de uso, no por inseguridad. Nueva reanudación única ACTIVE continuar-quietdlp-a-las-00-30 para 2026-11-19 00:30 Bogotá en este chat; no duplicarla. M3 único cerrado (1 de 9).

Control M1/V5 22:28: cookies.txt sintético hacia yt-dlp fijado, mediante ManagedProcess/Job Object y dos servidores loopback. Cuatro casos correctos: sin cookie rechaza/ninguna salida; importada permite; ruta distinta sin cookies; redirección a otro anfitrión sin fuga. Tres vídeos/SHA idénticos; sin perfiles/cookies reales, cero procesos propios. Intentos restringidos fallaron con socket 10013 y se conservaron; ejecución PC correcta. docs/evidence/V5-COOKIES-LOCALES.md. Solo camino 1 de V5, no integración M4 ni cierre de M1; ventana/perfiles de prueba y entrega desde DPAPI pendientes. Producto intacto, sin suite completa repetida. Desinstalación M2 autorizada bloqueada por herramienta, retirada manual pendiente; M3 único cerrado (1 de 9).

Control M2 22:25: Sebas confirmó desinstalar conservando datos. Preflight repetido correcto (archivos/destino/protocolo/cola intactos, cero procesos/autoinicio), pero Computer Use bloqueó abrir uninstall.exe con «product policy blocks this app». No es rechazo de aprobación automática ni falta de autorización; no se borró nada ni se intentó otra vía. Retirada manual solicitada a Sebas; verificación posterior pendiente. M2 abierto por este ensayo, M3 único cerrado (1 de 9).

Control M2 22:21: Sebas confirmó instalación; paquete fijo c3d6a98 instalado correctamente en test-data/installed-m2-20261118, sin autoabrir ni acceso de escritorio. Ejecutable/motores/cargador/licencias/SHA y registro propio verificados. Copia instalada con perfil sintético descarga un vídeo local al mismo ID tras corregir contexto del servidor; Done/100 %, fuente idéntica, diez trabajos/ocho vídeos y tres almacenes intactos. App/servidor cerrados. docs/evidence/M2-INSTALACION-REAL.md. Falta solo desinstalación con datos conservados: confirmación concreta ya pedida según política Windows; M2 abierto, M3 único cerrado (1 de 9).

Control M5 22:09: corregido recorte vertical de estados, habilitado zoom de teclado y acotadas barras/navegación en poca altura; botones laterales conservan altura. 105 UI/33 nativas/sintaxis correctas; CSS final recompilado/PE/lint sin hallazgos y GUI ES 100→200→100 comprobados. Tab desplaza navegación y búsqueda, Detalles legible, filtro 1/7 y limpieza 7/7; nueve trabajos/siete vídeos/SHA y tres almacenes intactos, app cerrada. docs/evidence/M5-TEXTO-Y-ZOOM.md. No acredita escala Windows, ancho mínimo, Narrator, 5.000 filas ni M5 completo. Instalador fijo M2 c3d6a98 anterior a esta ficha intacto, pendiente de confirmación concreta de instalar. M3 único cerrado (1 de 9).

Control M2/M9 21:49: instalador actual c3d6a98 limpio, 107.884.138 bytes/SHA 4bcce51d...25261ba, repetición estable idéntica y copia fija para ensayo. -Shell 324 Rust/33 nativas/105 UI/16 herramientas correcto; empaquetado inicial falló con Windows 623. Retomado en PC con herramienta oficial verificada; restauración desde compilador corrigió tres bytes de metadato tras fallo, repetición sin aviso ni diferencias. Preflight sin instalación/protocolo/accesos/autoinicio propios existentes, WebView2 disponible. docs/evidence/M2-INSTALADOR-PREPARADO.md. Confirmación concreta de instalar pedida a Sebas por política de acción Windows; uso general del PC autorizado. M2 abierto solo por instalación/desinstalación, E1 ya comprobado; M3 único cerrado (1 de 9).

Control M2 21:39: E1 real completado en release e9c49cf/9bda608a: cierre forzado del padre aislado durante descarga, cero de diez procesos capturados supervivientes, parcial 1.766.644 bytes, reapertura del mismo ID en pausa y aviso visible, reanudación HTTP 206 desde ese byte, Done/SHA idéntico. Nueve trabajos/siete salidas; seis vídeos previos y bytes de ajustes/seguimiento/sesiones intactos; app/servidor detenidos. Sin cambio de producto; -Shell anterior del mismo release 324 Rust/33 nativas/105 UI/16 herramientas correcto. docs/evidence/M2-E1-CIERRE-FORZADO.md y docs/M2-CIERRE-PENDIENTES.md. M2 abierto: resta instalar/desinstalar paquete de prueba actual. Prioridad M2; evidencia también cubre criterios concretos M1/V1/M4/M7. M3 único cerrado (1 de 9).

Control M4 21:35: Nuevo en fila/Detalles, navegación por páginas con novedades y marcado global de aceptadas, incluidas páginas retiradas; guardado atómico, fallo/no-op y consultas agrupadas por eventos. -Shell 324 Rust/33 nativas/105 UI/16 herramientas/release/PE correctos. Corregido arnés Tokio de carrera de retirada: una admisión ganadora forzada y 23 carreras; se conserva primer fallo. GUI ES: una entrada Done con Nuevo, marcado global lo retira sin cambiar 498 pendientes/contador cinco; ocho trabajos, seis vídeos/SHA y sesiones intactos. docs/evidence/M4-NUEVO-HISTORIAL.md. M3 único cerrado (1 de 9), M4 abierto. Orden acordado: siguiente M2 E1 forzado real, luego instalación/desinstalación; agrupar evidencia por criterio de M1/M2/M4/M7, sin declarar hitos completos.

Control M4 21:16: retirada confirmada guarda un ID reservado, impide reutilizar recibos antiguos y se excluye con entregas; revisión activa cancelada sin detener otras páginas. -Shell 323 Rust/33 nativas/101 UI/16 herramientas/release/PE correctos. GUI ES: aviso íntegro de 499 pendientes, Cancelar enfocado/Enter devuelve foco y conserva tres almacenes; retirada efectiva solo en pruebas de motor/controlador. docs/evidence/M4-RETIRADA-SEGUIDOS.md. Inferencia: conservar marcas de trabajos aceptados hasta acción explícita, evitando escritura parcial entre dos almacenes (diferencia documentada frente a Android). Siguiente: Nuevo en historial/acción global. M3 único cerrado, M4 principal; sin dependencias nuevas.

Control M4 21:05: Nuevo persistido para admisiones seguidas, unión de URLs sin duplicar confirmaciones pendientes y marcado explícito por página en un guardado. -Shell 318 Rust/33 nativas/100 UI/16 herramientas; tras anuncio visible, 100 UI/sintaxis/release/PE repetidos. GUI ES con fallo de backup conserva bytes/marca y muestra error visible; restauración/reintento/reapertura mantienen 499 pendientes, cero sin marcar, contador cuatro, siete filas y cinco vídeos/SHA. docs/evidence/M4-NUEVO-SEGUIDOS.md. M3 único cerrado, M4 principal. Faltan marca por fila/navegación, retirada segura y resto del motor. Reanudación única de 20:31:58 consumida, no se duplica.

Control M4 16:20: automático/intervalo se modifican por campo y notifican solo tras commit; no-op, fallo de disco y concurrencia conservan datos. Planificador despierta por cambios, sin reinicio; cierre interrumpido reintenta pausas no confirmadas. -Shell 303 Rust/25 nativas/78 UI/16 herramientas/release/PE correcto. docs/evidence/M4-OPCIONES-SEGUIDOS.md. Motor sin IPC/UI de seguimiento todavía; M3 único cerrado (1 de 9), M4 principal. Siguiente ficha: impedir salida silenciosa si falla el guardado y ofrecer reintento. Permiso de PC vigente; aviso de continuación ya programado para 20:31:58 Bogotá en este chat.

Control M4 16:36: cierre nativo conserva ventana hasta guardar; fallo expuesto con reintento EN/ES, sin duplicar solicitudes. Prueba primero roja de closed tras error y recuperación/reapertura; -Shell 303 Rust/25 nativas/81 UI/16 herramientas/release/PE correcto, repetido por ajuste de foco. GUI real en ES con clic y EN con Enter, vídeo generado en loopback, backup temporal bloqueado/restaurado: principal intacto durante fallos, mismo ID pausado al salir/reabrir, vídeo Done/SHA conservado, cero procesos y servidor detenido. docs/evidence/M4-SALIDA-CON-REINTENTO.md. M3 único cerrado, M4 principal; siguiente: almacén DPAPI con datos sintéticos, sin acceder a sesiones reales. Instalador anterior sin reconstruir.

Control M4 16:50: almacén de cookies importadas con DPAPI/AtomicStore, validación estricta, límites sin recorte, recuperación y formato futuro preservado; parser no interpreta booleanos inválidos como false. Inicio nativo bloquea datos ilegibles/futuros y snapshot solo contiene metadata. Seis pruebas del almacén y una nativa, primero rojas las API/validación/conexión ausentes; -Shell 309 Rust/26 nativas/81 UI/16 herramientas/release/PE correcto. docs/evidence/M4-ALMACEN-SESIONES.md. Sin importación UI ni uso por motores; siguiente ficha: selector, vista previa y confirmación, solo datos sintéticos en QA. M3 único cerrado, M4 principal; TLS/layout/limpieza siguen aplazados.

Preferencia vigente de Sebas sobre reinicios de cuota (2026-11-19, última aclaración): se autoriza usar un reinicio disponible exclusivamente cuando la cuota SEMANAL restante sea exactamente 0 % confirmado, aunque el trabajo siga activo; ya no exige detención previa. Nunca con 1 % ni cualquier resto semanal; agotamiento solo de cinco horas no basta. Valores ausentes/redondeados no acreditan 0 %. La herramienta disponible hoy solo consulta uso; no se ha consumido ningún reinicio. Última consulta: 18 % semanal restante, uso ordinario permitido. Priorizar trabajo sin preguntas hasta aproximadamente 08:00.

## Brief (Fase 1)
- Idea / referencias: versión de escritorio de QuietDLP. La app Android (`C:\AI\QuietDLP`, 0.5.2) es la especificación funcional y la «app de referencia»; no hay otra. Competidores ya analizados en `C:\AI\QuietDLP\replica\downloaders\fixes.md` (no hace falta repetir la fase 3).
- Plataforma: Windows 10 21H2 o posterior y Windows 11, solo x64. Mismo repositorio que Android (`desktop/`).
- Mejoras buscadas: (1) sin anuncios, sin cuentas ni telemetría; (2) cola y grupos fiables con reanudación; (3) «seguir una página» que funciona en segundo plano de verdad; (4) interfaz accesible y rápida; (5) perfil de ajustes compartible con Android.
- Modos: Simple (pegar, calidad, descargar) / Avanzado (subtítulos, recorte, plantillas de nombre, SponsorBlock, capítulos, reglas por sitio).
- Idiomas: inglés por defecto y español opcional, igual que Android.
- Distribución: gratis y código abierto, GPL-3.0, GitHub Releases (etiqueta `desktop-vX.Y.Z`, siempre `--latest=false`).
- Recursos de marca existentes: la marca QuietDLP y su icono (Android). Se conservan.
- Ruta del sistema de diseño: `C:\AI\QuietDLP\docs\design-system.md` y paletas de `ui/Palettes.kt`.
- Requisitos base: `C:\AI\REQUISITOS-BASE-APPS.md` y `C:\AI\ESTANDAR-COMUN-APPS.md`. No aplican: pestaña Permisos y primer arranque de permisos (Windows no los tiene), paleta «Wallpaper», orientación de pantalla, «Enviar a QuietRingtones», exclusión de batería, `allowBackup`.
- Objetivo de paridad de funciones obligatorias: 100 % del alcance (lo parcial, con nota).
- Pila (D1–D7 de `docs/DESIGN.md`): Tauri 2 + Rust, interfaz HTML sin framework, motores como programas aparte.

## Progreso

Control M4 20:10: pendientes paginados (100) y selección explícita (hasta 1.000), validada contra el almacén, en orden de fuente; resto intacto, reintento idempotente. -Shell 316 Rust/33 nativas/98 UI/16 herramientas correcto; ajustes finales de foco/aviso pasaron 99 UI/sintaxis/release/PE. GUI ES: seleccionar una de 501, paginar y volver por teclado sin guardar; confirmar crea solo un Done a 1080p/SHA idéntico, deja 500 pendientes, contador tres y resto de archivos intactos. Cierre sin reescribir almacenes; servidor/instancia cerrados. docs/evidence/M4-SELECCION-PENDIENTES.md. M3 único cerrado (1 de 9), M4 principal; siguiente Nuevo de descargas seguidas, retirada segura y resto del motor.

Control M4 19:52: calidad de página seguida editable por preset y confirmación, conserva resto de estado y trabajos ya admitidos; fallo/no-op/reapertura/entrega y foco probados. -Shell 314 Rust/33 nativas/93 UI/16 herramientas/release/PE correctos. GUI ES: 1080p no se guarda al elegir, Tab+Enter confirma y foco vuelve al selector; 501 pendientes/contador/intervalo conservados, cola y sesiones sin cambios. docs/evidence/M4-CALIDAD-SEGUIDOS.md. M3 único cerrado (1 de 9), M4 principal. Siguiente: revisión paginada y selección de pendientes; siguen retirada/Nuevo/Gallery y resto de M4.

Control M4 19:42: seguimiento conectado a alta con referencia inicial, listado resumido, revisión, automático/intervalo y entrega a cola. -Shell 312 Rust/33 nativas/92 UI/16 herramientas/release/PE correctos. GUI real ES: dos entradas iniciales no descargadas, tercera manual y cuarta automática terminan Done/SHA, revisión repetida sin duplicados e intervalo 0,5 persistido. Caso 505 entradas deja 501 pendientes con aviso visible; cierre/reapertura conserva 501, contador, bytes de almacenes y archivos. Ajuste de posición de lectura repetido en release a87ca429...f95fbe; app/servidor cerrados. docs/evidence/M4-CONTROLES-SEGUIMIENTO.md. M3 único cerrado (1 de 9), M4 principal; faltan calidad editable/retirada/selección/Nuevo, Gallery y otras fichas.

Control M4 19:15: importación de cookies.txt desde selector nativo, vista previa de recuento/dominios y confirmación de reemplazo; token de un uso, cancelar/reemplazar/abandonar revocan, fallo conserva revisión para reintentar. -Shell 310 Rust/30 nativas/87 UI/16 herramientas/release/PE correcto, repetido tras foco visible. GUI real EN por teclado: preview sin escritura, Enter cancela, Tab+Enter confirma; ES y reapertura recuperan colección sintética, fuente/historial/vídeo intactos y principal cifrado sin valores en claro. docs/evidence/M4-IMPORTACION-SESIONES.md. M3 único cerrado (1 de 9), M4 principal; motor aún no consume sesiones. Siguiente ficha: operaciones y controles de seguimiento. Permiso de PC vigente y reanudación única de 20:31:58 conservada.

Control M4 16:09: cierre consolida solo Pause al detener todos los trabajadores; conserva guardados inmediatos de diarios/cancelaciones/admisiones y expone fallo/reintento. -Shell 296 Rust/25 nativas/78 UI/16 herramientas/release/PE correctos. Prueba de 1.001 con reapertura duradera, 1,21 s observado en suite (antes 106–165 s), sin promesa de tiempo de GUI. docs/evidence/M4-CIERRE-COLA-EN-TANDA.md. Sigue pendiente aviso/reintento al salir en pantalla y el resto de M4; siguiente operaciones de seguimiento/carreras. M3 único cerrado; permiso y reanudación de 20:31:58 vigentes.

Control M4 15:58: regresión de disco al cambiar solo el aviso de red reproducida/corregida; tarea ya admitida conserva Queued y bytes, después descarga/reabre correctamente. Seis pruebas de red y -Shell 291 Rust/24 nativas/78 UI/16 herramientas/release/PE correctos. docs/evidence/M4-ESPERA-RED-SIN-ESCRITURAS.md. Cierre grande aún costoso, 164,94 s observado; siguiente ficha de M4: consolidar escrituras de pausa/cierre y probar fallo/reinicio. M3 cerrado (1 de 9), M4 abierto; sin nueva GUI ni instalador. Reanudación única de hoy 20:31:58 y permiso de PC vigentes.

Control M4 15:49: almacén/controlador conectados al arranque/cierre nativos, red/ajustes y snapshot. Integridad obligatoria antes de ejecutar y recuperación/rechazo de datos probados. -Shell 290 Rust/24 nativas/78 UI/16 herramientas/release/PE correcto; apertura/cierre de ventana real aislada conserva ES/historial/pausa/SHA, sin procesos restantes ni almacén vacío persistido. docs/evidence/M4-SEGUIDOS-CICLO-NATIVO.md. No acredita seguimiento remoto, E1 ni instalación. Foco M4; próximo reducir escrituras de estados de espera. M3 cerrado (1 de 9). Reanudación única de 20:31:58 Bogotá sigue vigente.

Control M4 15:33: planificador del motor por vencimientos/red/cambios/parada e informes, nueve integraciones y 1.001 pendientes entregados en dos tandas sin pérdida/duplicado. Lectura con búfer reduce reapertura local de 5.000 registros de 1,859 s a 88,783 ms; no acredita GUI. -Shell 290 Rust/20 nativas/78 UI/16 herramientas/release/PE correcto, más presupuesto temporal explícito. docs/evidence/M4-PLANIFICADOR-SEGUIDOS.md. Caso grande/parada 106,77 s en debug: escrituras por fila pendientes de optimizar. Siguiente: integrar almacén y controlador con arranque/cierre nativos; aún sin controles/avisos. M3 cerrado (1 de 9), M4 abierto. Permiso de PC vigente confirmado; reanudación única creada en este chat para hoy 20:31:58 Bogotá.

Control M4 15:03: revisión de páginas por metadatos conectada al almacén, sin marcar visto/descargar; entrada única admitida solo para seguimiento, fallos registran fecha/clave sin perder pendientes y novedades preceden a antiguos. Contención/cancelación no avanzan fecha; límite de fuente 1001 explícito y fallo de guardado conservan datos. Ocho pruebas nuevas, -Shell 281 Rust/20 nativas/78 UI/16 herramientas/release/PE correcto. docs/evidence/M4-REVISION-SEGUIDOS.md. Próxima ficha: planificador único por vencimientos/red/cambios/parada; aún sin Services/IPC/UI. M3 cerrado (1 de 9), M1/M2 y M4 siguen abiertos.

Control GUI 14:45: Sebas autorizó la apertura y la ventana real ya se abrió con datos aislados. Descarga local por teclado/progreso/historial, SHA idéntico al vídeo generado, pausa, idioma ES, cierre y reapertura con datos/archivo intactos comprobados. M1-M2-VENTANA-REAL.md. Espaciado señalado por Sebas corregido: etiquetas sobre campos, separación 6 px y botones alineados; revisado en la app real, 78 UI/lint/release/PE correctos (M5-ESPACIADO-BARRA.md). No hay permiso de apertura pendiente; M1/M2 siguen abiertos por verificaciones restantes, instalador y E1 forzado, no por la antigua caducidad. Tamaño mínimo/Narrator/200 % y memoria total pendientes; posible recorte de estado en filas por revisar. M3 cerrado (1 de 9); retomar foco M4 después de este bloque GUI solicitado.

Control M4 12:46: entrega de pendientes a cola con recibos durables por página/enlace, sin adoptar trabajos manuales ni duplicar/reiniciar recibos al reconciliar un guardado fallido. Counter avanza con la confirmación; siete integraciones nuevas, fallo de disco/reinicio/concurrencia/opciones/ocultación/corrupción comprobados. -Shell 273 Rust/20 nativas/78 UI/16 herramientas/release/PE correcto. docs/evidence/M4-ENTREGA-SEGUIDOS.md. Todavía sin Services/IPC/UI/sondeo/scheduler; Gallery aplazado antes de marcar visto. Foco M4, M3 cerrado (1 de 9); instalador anterior.

Control M4 12:34: FollowStore persiste configuración/vistos/pendientes conjuntamente; 501 y 560 novedades concurrentes sobreviven reapertura, fallo de escritura no avanza memoria, corrupción/futura/no-op/repetición de confirmación cubiertos. Nueve pruebas dirigidas y -Shell 266 Rust/20 nativas/78 UI/16 herramientas/release/PE correctos. docs/evidence/M4-ALMACEN-SEGUIDOS.md. Adaptador aún sin IPC/UI/sondeo/cola; siguiente ficha: entrega idempotente a cola y reconciliación. M3 cerrado (1 de 9), M4 sigue como foco único.

Control M4 12:25: pérdida de backup válido tras recuperación de estructura dañada reproducida en dos pruebas y corregida. Guardado valida principal con el tipo del registro antes de promoverlo. -Shell 257 Rust/20 nativas/78 UI/16 herramientas/release/PE correcto. docs/evidence/M4-BACKUP-TIPADO.md; lista de cierre docs/M4-CIERRE-PENDIENTES.md. M3 cerrado (1 de 9); siguiente ficha M4: persistencia de páginas seguidas, sin UI/scheduler todavía.

Control 12:18: M3 cerrado; docs/M3-CIERRE.md contiene correspondencia completa por módulo, vectores y adaptaciones. Subconjunto puro 290 casos (92 portados, 197 adaptados, uno no aplicable); el global conserva dos huecos de UI de perfil/M6. Check -Shell 255 Rust/20 nativas/78 UI/16 herramientas/release/PE correcto. 1 de 9 hitos cerrado. Siguiente foco único M4 con lista de cierre y fichas secuenciales; GUI/TLS/limpieza siguen aplazados.

Control 11:59: ficha de visibilidad de historial terminada con ocultación/restauración persistente, propiedad/archivos/duplicados conservados y protección de trabajos/diarios pendientes. -Shell 252 Rust/20 nativas/78 UI/16 herramientas/release/PE correcto, más verificaciones dirigidas tras textos/aserciones. docs/evidence/M4-M5-VISIBILIDAD-HISTORIAL.md. Por indicación de Sebas se pasa a un hito principal con lista de cierre: siguiente bloque M3, contraste por módulo/método y resolución de lo pendiente. No se abren nuevas fichas M4–M9 mientras M3 avance sin bloqueo real. Cierres formales: 0 de 9. El instalador 07:03 sigue como snapshot anterior al historial.

Control 07:03: fallo real de reproducibilidad del paquete por orden de carpetas de Tauri reproducido/corregido; guion temporal estabilizado y empaquetador oficial conservados. Paquete ccf0332, SHA 46627f…d3e, 107648099 bytes; repetición idéntica, firma de prueba y cuatro rechazos correctos, ensayo conserva bloqueo de M1–M9. Suite 247 Rust/20 nativas/76 UI/16 herramientas/release/PE correcta. docs/evidence/M9-ORDEN-DETERMINISTA.md. Se vuelve a M4; GUI/TLS/contrato de limpieza siguen aplazados. Android 0.5.2 sin cambio; guía de pruebas del Redmi en docs/ANDROID-INSTALACION-REDMI.md.

Control 06:22: SponsorBlock opcional y apagado por defecto conectado en Avanzado; categorías acotadas, captura por enlace de grupo/tarea, reanudación y detalle traducido. Cuatro casos con motor real/API local comprueban quitar vídeo/audio, marcar y no modificar vídeo sin segmentos. -Shell 247 Rust ordinarias/20 nativas/76 UI/12 herramientas/release/PE correcto; lint cero fallos/avisos. docs/evidence/M4-M6-SPONSORBLOCK.md. Sin servicio externo ni QA de ventana; nueve hitos abiertos. Se continúa lo independiente y se conservan bloqueos de GUI, TLS y propiedad de temporales.

Control 06:11: nombre global avanzado conectado a Descargas/registro/búsqueda contextual EN/ES con guardado/vista previa/plantillas y captura por trabajo. Tres trabajos reales (dos globales, uno explícito) con recortes, colisión segura e historial correctos. -Shell 242 Rust ordinarias/19 nativas/74 UI/12 herramientas/release/PE correcto; lint cero fallos/avisos. Matriz 94 portados/216 adaptados/8 no aplicables/2 huecos de perfil. docs/evidence/M5-M6-NOMBRE-PREDETERMINADO.md. Instalador anterior, nueve hitos abiertos; se continúa con opciones independientes de procesamiento.

Control 06:02: helpers restantes de enlaces/presentación preparados y probados; extracción léxica no autoriza red y heurística de dominio no autoriza sesiones. -Shell 240 Rust ordinarias/19 nativas/72 UI/12 herramientas/release/PE correctos. docs/evidence/M3-URLS-Y-PRESENTACION.md. Candidatas de actualización sin transporte, cuatro huecos de SettingsIndex en inventario y demás M4–M9 abiertos; se continúa nombre global avanzado/descubrimiento. Sin nueva automatización ni cambios Android.

Control actual 05:23: auditoría de los 320 casos clasificada (94 portados/210 adaptados/8 no aplicables/8 huecos), docs/M3-COBERTURA.md; -Shell 225 Rust ordinarias/19 nativas/71 UI/12 herramientas/release/PE correctos. Velocidad/proxy/catálogo de idiomas conectados. Nueve hitos abiertos; instalador anterior y QA nativa bloqueada. Reanudación de 05:05 consumida/eliminada, sin otra programación. Próximo: regresión de orden de publicación de grupos y pendientes independientes de M6.

Control 02:56: protocolo canónico add corregido tras prueba roja y alias download mantenido. Ambos validados, IPC Windows sin WebViews repetido 02:50 con los tres envíos y aislamiento correctos. `tools/check.ps1 -Shell`: 165 Rust, 8 nativas, 25 UI y 7 herramientas, release/PE timestamp cero correctos. Registro OS/ventana sin comprobar. Instalador de 02:43 es snapshot anterior; regenerar al preparar candidata completa. Retomo módulos M3, después sus conexiones.

Control 02:47: dos reconstrucciones con enlace release forzado, fuentes idénticas y mismas herramientas/caché dieron los mismos bytes de app e instalador. Timestamp del PE a cero y NSIS omite fechas de entradas. Instalador 102,39 MiB, SHA 94ea41bf99ac993004fb3e5fd5029b57fe16fdb1ead4de15fcf992d2f9bfac10; firma de prueba/ensayo repetidos correctos. Ambos scripts completos con 164 Rust, 8 nativas, 25 UI, 7 herramientas. No entorno limpio ni instalación; M9 sigue abierto. Vuelvo a protocolo/ports y demás funciones independientes.

Control 02:31: instalador de cinco motores generado (102,40 MiB), sin ejecutar. Integridad real del artefacto y ensayo sin publicar comprobados; firma del archivo 0.1.0 con clave de prueba aceptada por actualizador oficial y alteraciones rechazadas. `tools/check.ps1 -Shell`: 164 Rust, 8 nativas, 25 UI, 7 herramientas, release/manifiesto. Falta reproducibilidad tras reenlazar e instalación/actualización/desinstalación, además de M1–M8. Siguiente ficha: marca temporal determinista y comprobación de reconstrucción, sin tocar reloj ni herramientas globales.

Control 02:06: originales sin identidad estable admitidos con handle retenido de lectura y aviso explícito, sin reabrir rutas ni permisos destructivos. Cancelación y fallo retiran el permiso; copia privada rebobina y conserva origen/vecino. Tres pruebas simuladas y regresión roja/verde del permiso retenido tras fallo. `tools/check.ps1 -Shell`: 164 Rust, 8 nativas, 25 UI, 4 política, release/manifiesto; tres conversiones reales repetidas 02:05. No unidades externas/red ni ventana. Se continúa preparación de instalador/candidata mientras se aplazan esas comprobaciones.

Control 01:52: corregida cancelación de pausados y carrera Pausar→Cancelar que perdía la petición y conservaba el permiso. Dos pruebas primero rojas; 32 iteraciones/cuatro hilos, liberación de permiso y protección del diario correctas. `tools/check.ps1 -Shell`: 161 Rust, 8 nativas, 25 UI, 4 política, release/manifiesto correctos. Se continúa soporte de originales sin identidad estable; sin cierre de hitos.

Control 00:07: sustituida espera de 50 ms por trabajo por notificaciones al liberar turno/cambiar límite. Cuatro pruebas incluyen 1000 trabajadores, cancelación del avisado y límites dinámicos; `tools/check.ps1 -Shell`: 158 Rust, 8 nativas, 25 UI y 4 política, release/manifiesto correctos. Matriz generada ya versionada (solo CSV; sin modificar ignore raíz). Continúan todos los hitos abiertos y los recorridos nativos aplazados.

Control 23:58: conversión conectada a comandos/controles y recursos EN/ES. Tokens nativos sin rutas; avances/reanudación y recuperación del diario modelados. Integridad de los cinco motores verificada antes de uso, fuera del hilo UI, con bloqueo retenido. `tools/check.ps1 -Shell`: 154 Rust + 8 nativas + 25 UI + 4 política, release/manifiesto correctos. Tres trabajos con motores reales, hash original intacto y reapertura correctos (`spikes/evidence/conversion-queue.json`, 23:54). Sin selector/ventana reales; no se cierra M4/M5. Se continúa reducción del sondeo periódico en espera y permisos de origen en unidades sin identidad estable.

Control 23:39: conversión en cola Rust con permisos volátiles, turnos compartidos, pausa/cancelación y nueva selección obligatoria tras reinicio. Tres pruebas de integración sintéticas; `tools/check.ps1`: 152 Rust, 22 UI, 4 política correctos. Comandos/UI y recorrido real de esta conexión pendientes; se continúa sin cerrar M4.

Control 23:34: restauración y vista previa puras de perfiles portadas, 31 casos Android agrupados en 16 pruebas de perfiles con adaptaciones explícitas (`docs/M3-PERFILES.md`). `tools/check.ps1`: 149 Rust, 22 UI y 4 política correctos. No conexión a UI ni transacción entre almacenes todavía. Se continúa conversión/cola; todos los hitos siguen abiertos.
Marca con [x] y la fecha al terminar. «A revisar» si una decisión posterior la afecta. Fases del pipeline y su hito:

### Hito M1 · Fundamentos
- [x] 1 Brief confirmado contra el encargo y Android 0.5.2 (2026-11-16)
- [x] 1b Licencias de fundamentos verificadas. Queda la revisión de redistribución en M8.
- [x] 2 Matriz inicial actualizada desde Features: 30 filas, 28 aplicables (2026-11-16); paridad de implementación aún pendiente
- [x] 3 Mejoras (ya hecho: `C:\AI\QuietDLP\replica\downloaders\fixes.md`)
- [x] 4 SPEC de alcance completo, glosario y tres ADR añadidos (2026-11-16); validación ligada a hitos aún abierta
- [x] 5 Arquitectura y decisiones D1–D7 revisadas por Claude el 21 de noviembre.
- [x] 6 Marca y logo: no aplica, se conserva QuietDLP
- [x] 7 Diseño: se usa el sistema de diseño de Android; ver Brief
- [x] V1 a V6 Verificaciones de riesgo. M1 cerrado por Claude el 21 de noviembre. [Ficha de cierre](docs/M1-CIERRE.md).

### Hitos M2 a M6 · Construcción (fase 8)
- [x] M2 Rebanada vertical (2026-11-21, 01:45 Bogotá; aprobado por Claude. [Evidencia](docs/M2-CIERRE-PENDIENTES.md))
- [x] M3 Núcleo puro completo (2026-11-18; docs/M3-CIERRE.md)
- [x] M4 Motor y cola completos (2026-12-09; aprobado por Claude. [Evidencia](docs/M4-CIERRE-PENDIENTES.md))
- [ ] M5 Interfaz principal completa
- [ ] M6 Ajustes y piezas comunes

### Hito M7 · Calidad (fases 9 y 10)
- [ ] 9 Pruebas
- [ ] 10 Paridad (bucle a M4–M6 hasta el objetivo)

### Hitos M8 y M9 · Publicación (fases 11 a 14)
- [ ] 11 Revisión final y seguridad
- [ ] 12 Barrido de licencias y avisos
- [ ] 13 Lanzamiento (solo README y notas de versión)
- [ ] 14 Despliegue: **solo Sebas y Claude**. Codex llega hasta la lista previa (M9)

## Decisiones

- 2026-11-20: el editor exige contraste de texto de 7:1 en ambos fondos al guardar. Conserva la compatibilidad de paletas ya importadas desde 4,5:1. Para crear por encima del límite, el usuario primero elige cuál retirar.
| Fecha | Decisión | Por qué |
| --- | --- | --- |
| 2026-11-16 | Tauri 2 + Rust, interfaz HTML, motores como programas aparte | `AGENTS.md`; accesibilidad de WebView2; misma pila que QuietCloud |
| 2026-11-16 | Mismo repositorio que Android, carpeta `desktop/`, etiquetas `desktop-v*` y `--latest=false` | Decisión de Sebas; la app Android lee `releases/latest` |
| 2026-11-16 | Inglés por defecto + español opcional | Decisión de Sebas, igual que Android |
| 2026-11-16 | Alcance: producto completo, por hitos y sin horas; trabajo continuo hasta completarlos si Sebas lo ordena | Decisión de Sebas |
| 2026-12-04 | A20 (actualización instalada de la app) y A24 (huella de la firma) salen del cierre de M7 y se comprueban al publicar | Decisión de Sebas; necesitan la clave pública y una publicación, posteriores a M9 |

## Huecos (de la Revisión de huecos de cada fase)
| Fase | Hueco | Estado (abierto/cerrado) | Qué se hizo o decidió |
| --- | --- | --- | --- |

## Pendientes (se rellenan al pausar)
- Dudas abiertas:
  - Falta acreditar el ámbito de entrega de sesiones al motor con datos sintéticos. El transporte TLS de versiones ya se aprobó y se probó por separado. [Prueba](docs/evidence/M4-HTTPS-TRANSPORTE.md).
- A medias:
  - M4: convertir sus criterios de cierre en una lista comprobable y terminar motor/cola/almacenes, una ficha por vez. M3 cerrado; conexiones de perfiles/ajustes corresponden a M4/M6.
  - M5: el recorrido de escala y texto largo ya tiene evidencia. Quedan Narrator, alto contraste y repetir el recorrido sobre la candidata. [Texto y zoom](docs/evidence/M5-TEXTO-Y-ZOOM.md).
  - M8: las pruebas de interfaz se trasladaron fuera de la carpeta empaquetada. Una regresión verifica los 19 recursos del contexto de Tauri. Queda cotejar la candidata instalada. [Recursos](docs/evidence/M9-ASSETS.md).
  - M7: la prueba de inventario comprueba que una segunda ejecución no reemplaza la matriz revisada. Queda cerrar la paridad de funciones. [Inventario](tools/tests/inventory.test.mjs) · [Paridad](docs/evidence/M7-PARIDAD.md).
- Por probar o revisar:
  - Entornos limpios para reproducibilidad e instalación/upgrade/uninstall pendientes. La ventana ya está autorizada y el recorrido inicial pasó; faltan demás pruebas GUI, sin reutilizar el bloqueo antiguo.

## Registro de controles
Tipo: A = Aclaración, P = Pausa. En el modo continuo (ver `docs/ENCARGO-CODEX.md`) no hay pausas: cada hito deja un informe y se sigue, salvo parada dura.
| Fecha | Fase | Tipo | Motivo | Respuesta |
| --- | --- | --- | --- | --- |

## Siguiente paso

Windows recuperó MKV y español al reabrir el selector. Tras retirar una pista, descargó el vídeo y conservó el aviso en Historial. La descarga conjunta conservó las fotos con y sin canción en un ensayo local. El recorte pasó el ensayo de fotogramas generados y la inspección volvió a funcionar con los ajustes por defecto. Quedan las fuentes remotas y el control de descarga conjunta en ventana. La Papelera espera resolver la ruta de restauración y la publicación de vídeo y SRT espera acordar la carpeta por trabajo. La prueba de historial grande y la verificación de los comandos de archivos acompañan la reducción de datos enviados a WebView2. Consultar la [estrategia de cierre](#estrategia-de-cierre).

## Inferencias y cobertura actual (2026-11-16)

- Control 23:20 Bogotá: instancia única aprobada integrada, `--data-dir` cambia identidad/configuración antes del plugin; WebView/datos aislados y rechazo de carpetas ajenas/no reconocidas probado rojo/verde. Parser web/protocolo y entrada con secuencia/acuse conectados; pendientes solo en memoria durante la sesión, no archivados al cerrar. `check.ps1 -Shell`: 139 núcleo/motor + 5 nativas + 22 UI + 4 publicación correctos; release/manifiesto. IPC Windows real con MockRuntime sin WebViews: referencia sintética separada, Unicode/emoji/pipe y protocolo codificado, secundaria reenvía y bloqueo liberado/reabierto. No se contactó identidad real ni se registró protocolo de Windows. V2 y M1 siguen abiertos. Inferencia alta: un override de pruebas usa marcador propio y solo adopta una carpeta vacía o reconocida, para no convertir archivos ajenos en datos de app; mantener compatibilidad de futuras versiones exige migración explícita. No cambió ninguna versión existente del lock: plugin añade 33 entradas, solo plugin y tracing-attributes son nuevas seleccionadas por Windows; evidencia en docs/evidence/single-instance-dependencies.json. Avisos regenerados, 513 paquetes/165 manifiestos sin verificar de otros destinos.

- Preparación de sesiones: todos los comandos propios comprueban main + origen local empaquetado. Dos pruebas nativas de política sin ventanas correctas, añadidas a `-Shell`; comprobación completa/release/manifiesto correctos con 133 Rust del núcleo/motor + 20 UI + 4 política. Perfil sin conectar retirado de las afirmaciones en Funciones. Dependencia de instancia única aprobada, archivo verificado y listo para integrar; continuar ficha V2 con identidad separada de pruebas y sin iniciar la ventana real por otra vía.

- ErrorLogText y SiteRules: cabecera/fallback y remove portados; metadatos privados/separadores saneados. Límite del log corregido tras prueba roja UTF-16 con emoji. `tools/check.ps1`: 133 Rust + 20 UI + 4 política. Se continúa auditando casos y conectando las funciones; M3 no se cierra todavía.

- Control 20:40 Bogotá: búsqueda NFD Rust aprobada y fijada tras checksum publicado/local coincidente; solo unicode-normalization 0.1.26 añadido al lock, sin otros cambios de paquetes. Licencia/aviso Unicode-3.0 y generador reproducible incorporados. Siete casos Kotlin y regresión de categoría de marcas compartidos con UI; `tools/check.ps1` correcto, 130 Rust + 20 UI + 4 política. M3 sigue abierto por auditado completo de casos y resto de piezas.

- C4: fixture release de 1 GiB, tres muestras antes y después; mediana 9,250 → 4,865 s con SHA durante la copia, sin segunda lectura del temporal. `tools/check.ps1`: 127 Rust + 19 UI + 4 política correctos. Se conserva el contrato de origen intacto para reintentar tras fallo del diario; no se sustituye por renombrado sin un permiso específico de artefacto consumible y recuperación correspondiente. Datos/evidencia en `spikes/publication-benchmark`; informe a Claude. Se retoma M3 con Unicode aprobado y verificado contra checksum publicado.

- Control 20:22 Bogotá: C1–C3 de Claude corregidos, commits separados; `tools/check.ps1 -Shell` correcto con 126 Rust + 19 UI + 4 política. Identidades completas/volumen y compatibilidad antigua NTFS comprobadas; degradación de reconocimiento de contenido con aviso, sin permiso destructivo. C4 se mide antes de modificar. Dependencias aprobadas aún sin incorporar; continúan conexiones de conversión y M3.

- Control posterior a revisión de Claude 17:40: aprobadas las cuatro dependencias propuestas con condiciones. C1 y C3 reproducidos y corregidos en commits separados; `tools/check.ps1 -Shell` correcto con 123 Rust + 19 UI + 4 política. C2 (identidad por volumen) y C4 (medición antes de optimizar publicación) siguen abiertos. La segunda reanudación solicitada ya se ejecutó; se eliminó su programación de un solo uso para evitar repeticiones. Se continúa trabajo M1–M9.

- Control 17:34 Bogotá: `tools/check.ps1 -Shell`, 121 Rust + 19 UI + 4 política correctos, release/manifiesto. Adaptador local de conversión probado con motores reales y clip AV generado: códecs/duración/hash, colisiones, limpieza y rechazo sin red de una lista disfrazada. Aún sin conexión a cola/UI. Inferencia de confianza alta: procesar copia privada desde un handle de lectura validado para no reabrir rutas mutables del usuario; cuesta una copia adicional y espacio temporal, avisar/medir al conectar UI. Cambiarlo requiere otra vía que mantenga la identidad del origen. Hitos abiertos.

- Control 17:03 Bogotá: `tools/check.ps1 -Shell`, 114 Rust + 19 UI + 4 política correctos, release/manifiesto. Plantillas/previews y etiquetas compatibles portadas. Corregidas extensión perdida con título largo, alias Windows Unicode y límites UTF-16. Se continúa ejecución local de conversiones; dependencias propuestas pendientes y todos los hitos abiertos.

- Control 16:53 Bogotá: `tools/check.ps1 -Shell`, 110 Rust + 19 UI + 4 política correctos, release/manifiesto. Ajustes con validación al cargar y guardar; backup tipado recuperado ante JSON de estructura incorrecta. Propuestas de dependencias adicionales en intercambio 16:50, sin incorporar hasta aprobación. Se continúa núcleo y funciones locales, hitos abiertos.

- Control 16:38 Bogotá: `tools/check.ps1 -Shell`, 106 Rust + 18 UI + 4 política correctos, release/manifiesto. Eventos individuales ordenados y snapshots coherentes; lista conserva nodos y gestiona foco/anuncios. Teclado/Narrator reales y rendimiento nativo siguen pendientes, sin cierre M5/M7. Continúo ajustes/modelos y resto de funciones.

- Control 16:20 Bogotá: `tools/check.ps1 -Shell`, 105 Rust + 12 UI + 4 política correctos. Registro/limpieza del TEMP de los ejecutores; avisos de backup y limpieza conectados. Flujo real sin UI repetido 16:16 correcto. Siguiente bloque: eventos de cola por elemento, foco y anuncios. Hitos abiertos.

- Control 16:05 Bogotá: `tools/check.ps1 -Shell`, 102 Rust + 12 UI + 4 política, release/manifiesto correctos. Sondeo conectado a la app; temporales registrados por identidad con recuperación. Prueba real sin UI volvió a confirmar limpieza, descarga y huella. Siguen pendientes recorrido nativo, resto de funciones M4–M6 y aprobaciones indicadas. No se cierra ningún hito.

- Control 15:45 Bogotá: `tools/check.ps1`, 97 Rust + 10 UI + 4 política correctos. Sondeo real del clip sintético y cola con huella/reapertura comprobados sin UI. Espacio de destino/temporales comprobado antes de encolar y tras esperar, desconocido distinto de suficiente. Próximo bloque: conectar sondeo y completar interfaz/almacenes. Hitos abiertos.

- Control 15:32 Bogotá: `tools/check.ps1 -Shell` correcto, 91 Rust + 10 UI + 4 política, release e inspección PE. Paletas/menús de conversión portados; ejecutor con metadatos grandes acotados y errores explícitos; cola recupera publicación también al reintentar y muestra fallo de escritura. Búsqueda Unicode Rust aplazada por aprobación de dependencia; se continúa trabajo independiente.

- Control 15:12 Bogotá: `tools/check.ps1` correcto, 80 Rust + 10 UI + 4 política. Historial, grupos, filtros, seguimiento JSON y tiempo, sitios y preparación de comentarios portados con vectores; conexión al producto pendiente. El último `-Shell` también pasó. Se continúa M3 sin declarar el hito completo.

- La orden directa de Sebas autoriza continuidad M1–M9 y sustituye pausas rutinarias. No autoriza publicar ni usar datos reales.
- Cwd corto y destinos largos con rutas extendidas: comprobado con el motor real, sin cambio de D1–D7.
- V1: muerte forzada del propietario y descendientes comprobada; falta observación visual de ausencia de consola. V2: instalación y recorrido visual/rendimiento abiertos.
- V3 recomienda QuickJS con evidencia y límites; firma V4 comprobada con clave de prueba. V5 y la conexión al producto de V4 siguen abiertas. V6 tiene los cinco binarios con hash y versión comprobados; galería se publica en Codeberg. Los avisos de terceros siguen incompletos.
- LICENCIAS/avisos son inventario inicial, no revisión final de distribución. No se ha completado ningún hito M1–M9.
- Informes intermedios en la carpeta de intercambio. Siguiente paso ejecutable: datos/procesos/ports y pruebas aisladas, mientras se aplazan las verificaciones que necesitan control de aplicaciones.
- Control ejecutado a las 10:07 Bogotá: `tools/check.ps1 -Shell`, 28 pruebas Rust y 9 Node correctas, compilación release correcta. Cola real con clip original, publicación y reapertura del historial comprobadas sin UI. Versionado de motores y DPAPI sintético probados; conexión al producto pendiente.
- Control hasta las 11:00 Bogotá: 52 pruebas Rust, 9 del modelo UI y 3 de política de publicación correctas; ensayo del actualizador oficial con firma de prueba correcto por separado. Manifiesto único comprobado. Instalador de cuatro motores de 101,50 MiB generado, sin instalar; aún no incluye el último diario de publicación. Galería localizada en su nueva sede oficial, hash y versión comprobados. Todos los hitos siguen abiertos.
- Control 14:43 Bogotá: `tools/check.ps1 -Shell` correcto: 62 Rust, 10 UI y 4 política de publicación, Clippy también sobre todos los targets de la aplicación, release/manifiesto correctos. Resuelta colisión de carpetas de fixtures. V3 recomienda QuickJS-NG 0.18.0 (MIT, 1,87 MB) tras comprobar desafío real y documentar límites; notas de versión y errores portados. Instalador con cinco motores pendiente de regenerar. Continúan todos los hitos abiertos; no hay publicación.

- Control 03:32 Bogotá: casos puros de subtítulos/capítulos y copia tipada de 46 preferencias portables. tools/check.ps1 correcto: 171 Rust, 25 UI, 7 herramientas. Sin -Shell nuevo, dependencias nuevas ni cierre de hitos. Ver docs/M3-CASOS.md; continuar matriz global y pendientes independientes.

- Control 03:37 Bogotá: inclusión de módulos de pruebas en recursos Tauri reproducida y corregida moviendo pruebas fuera de app/ui. Contexto generado exige siete recursos de producto. tools/check.ps1 -Shell: 171 Rust, 9 nativas, 25 UI, 7 herramientas; release/PE correctos. Ver docs/evidence/M9-ASSETS.md. Instalador previo, GUI pendiente, hitos abiertos.

- Control 03:41 Bogotá: avisos de conversión decididos por códec sondeado; dos regresiones UI corregidas, once vectores compartidos. tools/check.ps1 -Shell: 172 Rust, 9 nativas, 26 UI, 7 herramientas; release/PE correctos. Sin ventana ni cierre de hitos.

- Control 03:54 Bogotá: inicialización bloqueada con error localizado ante datos ilegibles/futuros; sin servicios por defecto ni reemplazo de archivos. Tres pruebas nativas agrupadas y prueba de claves UI. tools/check.ps1 -Shell: 172 Rust, 12 nativas, 27 UI, 7 herramientas; release/PE correctos. Ver docs/evidence/M4-ARRANQUE-DATOS.md. Sin ventana ni cierre de hitos.

- Control 03:57 Bogotá: generador de inventario protegido con creación exclusiva; prueba real rechaza reemplazo y conserva SHA del CSV revisado. Dos pruebas de herramientas nuevas. tools/check.ps1: 172 Rust, 27 UI, 9 herramientas correctas. Sin cambio de producto ni nuevo -Shell; hitos abiertos.

- Control 04:03 Bogotá: detalles completos de trabajos y acciones vigentes fuera de filas virtuales fijas. Cuatro pruebas de controlador sobre nodos simulados, sin DOM/layout/teclado real. tools/check.ps1 -Shell: 172 Rust, 12 nativas, 31 UI, 9 herramientas; release/PE correctos. Ocho recursos empaquetados, pruebas excluidas. Ver docs/evidence/M5-DETALLE-TRABAJO.md; revisión visual de filas aún pendiente y hitos abiertos.

- Control 04:12 Bogotá: once opciones de audio agrupadas y con hints EN/ES conectadas al formulario; tasas explícitas conservadas. Dos pruebas Rust y una UI; tools/check.ps1 -Shell: 174 Rust, 12 nativas, 32 UI, 9 herramientas; release/PE correctos. Ver docs/evidence/M3-M5-AUDIO.md. Continuar fixture de audio real y distinción Simple/Avanzado; hitos abiertos.

- Control 04:23 Bogotá: once descargas de audio reales completadas tras reproducir/corregir ALAC→AAC; códecs, tasas MP3, hashes/identidades/historial y paquetes AAC comprobados. tools/check.ps1 -Shell: 175 Rust, 12 nativas, 32 UI, 9 herramientas; release/PE correctos. M4 pendiente de propiedad y limpieza de copias duraderas state/work; no borradas, propuesta a Claude. Continuar controles Simple/Avanzado y matriz M3. Ver docs/evidence/M4-AUDIO-REAL.md.

- Control 04:29 Bogotá: calidad Simple en tres niveles y Avanzado detallado; adaptación de selecciones al cambiar modo y validación del sondeo sin cambiar Media a Alta ni conservar alturas ocultas. Dos pruebas UI nuevas; tools/check.ps1 -Shell: 175 Rust, 12 nativas, 34 UI, 9 herramientas; release/PE correctos. Ver docs/evidence/M5-MODOS-CALIDAD.md. Sin ventana ni cierre de hitos.

- Control 04:36 Bogotá: hipótesis de sustitución de ruta de motor por renombrar padres no reproducida; nueva regresión Windows sobre fixture, sin cambio productivo. tools/check.ps1: 176 Rust, 34 UI, 9 herramientas; último -Shell previo con 175 Rust/12 nativas y release correcto. Ver docs/evidence/M8-INTEGRIDAD-CARPETAS.md. M8 completo pendiente.

- Control 19:01 Bogotá tras interrupción: recorte conectado a núcleo/cola/IPC/UI Avanzado con EN/ES. Vectores de siete casos Kotlin, validación, argumentos y persistencia probados. Dos recortes reales de 3 s correctos tras arreglar soporte HTTP de rangos del fixture; original intacto. tools/check.ps1 -Shell: 180 Rust, 12 nativas, 35 UI, 9 herramientas, release/PE correctos. Ver docs/evidence/M4-M5-RECORTE.md. Preview de fotogramas, ventana, copias duraderas, TLS y demás pendientes siguen abiertos; ningún hito cerrado.

- Control 19:09 Bogotá: grafo declarado Windows normal/build y avisos reunidos, 274 archivos con SHA contra lock, 199 textos distintos; suplementos oficiales fijados para seis paquetes sin texto. Generación idéntica y tres pruebas propias. tools/check.ps1: 180 Rust, 35 UI, 12 herramientas. Sin -Shell nuevo ni cierre legal/V6/M8. Ver docs/evidence/M8-AVISOS-WINDOWS.md; continuar integración pendiente y entrega de avisos.

- Control 19:24 Bogotá: protocolo HKCU preparado y entrada --protocol de un URI con dos regresiones nativas; avisos/GPL empaquetados. Instalador nuevo 107467423 bytes, SHA e7dcb78c017c999a5684ce67ddcdcbf360f8681affbbdd7fb15b1a5a23b69510. Build completo: 180 Rust, 14 nativas, 35 UI, 12 herramientas; firma de prueba y ensayo correctos, sin instalar ni tocar registro. Ver docs/evidence/M1-PROTOCOLO-INSTALADOR.md. Matriz conserva parciales. Reproducibilidad anterior corresponde solo al snapshot anterior; todos los hitos abiertos.

- Control 19:40 Bogotá: música y portada conectadas con opciones tipadas/persistidas y controles Avanzado. Regresión JPEG rectangular corregida; ocho trabajos reales con tres imágenes/sin imagen correctos, plugins externos deshabilitados. tools/check.ps1 -Shell: 184 Rust, 14 nativas, 36 UI, 12 herramientas; release/PE correctos. docs/evidence/M4-M5-MUSICA-PORTADA.md. Instalador 19:24 previo, QA visual/matriz de formatos pendientes, hitos abiertos.

- Control 19:56 Bogotá: plantillas seguras conectadas a cola/IPC/Avanzado/detalle, cuatro presets y ejemplo EN/ES. 186 Rust, 14 nativas, 38 UI, 12 herramientas con -Shell y release/PE; tres trabajos reales con nombres repetidos y recorte sin sobrescritura. Ver docs/evidence/M4-M5-NOMBRES.md. Decisión: plantilla personalizada prevalece sobre nombre musical y conserva etiquetas/recorte; ejemplo con metadatos ficticios, no promesa de nombre final. Hitos abiertos.

- Control 20:07 Bogotá: recordar última calidad manual, desactivado por defecto, con ajuste/buscador/ayuda/Funciones ENES y restauración. Guardado solo tras aceptar en cola; fallo de ajustes avisa sin convertir el trabajo en fallo. Servicios comprobados con fallo de backup. 187 Rust, 15 nativas, 39 UI, 12 herramientas con -Shell/release/PE. Sin nuevas dependencias ni ventana; M6 sigue parcial. Ver docs/evidence/M6-RECORDAR-CALIDAD.md.

- Control 20:11 Bogotá: opciones/duración de presentaciones y diez casos puros del aviso/estado de actualización completados; red→verde en APIs ausentes. check.ps1: 190 Rust, 39 UI, 12 herramientas; última pasada -Shell anterior 187 Rust y 15 nativas. Sin UI/actualizador/presentación integrados ni cierre de hitos. docs/evidence/M3-PRESENTACION-Y-AVISOS.md.

- Control 20:20 Bogotá: duplicados informativos por enlace/tipo/archivo presente conectados a confirmación sin iniciar trabajo previo, con solicitud capturada y cancelación segura. No prueba propiedad ni contenido del archivo anterior. check.ps1 -Shell: 191 Rust, 15 nativas, 42 UI, 12 herramientas; release/PE y nueve assets de producto. Sin ventana ni cierre de hitos. docs/evidence/M4-M5-DUPLICADOS.md.

- Control 20:26 Bogotá: error final perdido reproducido y corregido drenando el canal terminado. Regresión de 32 procesos roja→verde y check.ps1: 192 Rust, 42 UI, 12 herramientas; sin -Shell nuevo. docs/evidence/M4-DIAGNOSTICO-FINAL.md. Próximo: adaptar conectividad/reintentos sin modificar Windows ni añadir paquetes no aprobados.

- Control 20:48 Bogotá: lectura WinRT de conexión/coste ejecutada sin datos identificables ni cambios de Windows; features del binding existente, cero paquetes/lock nuevo y mismos avisos completos. 194 Rust, 15 nativas, 42 UI, 12 herramientas con -Shell/release/PE. Falta integración en cola, en curso. docs/evidence/M4-LECTURA-RED-WINDOWS.md.

- Control 20:54 Bogotá: política de conexión en servicio/cola y ajuste guardado; espera antes del hueco, corte/reanudación con parcial al restringirse la red, conversión independiente. -Shell: 197 Rust, 15 nativas, 44 UI, 12 herramientas; release/PE. Red simulada en pruebas, sin alterar Windows. Cuatro guías visuales aplicadas; sin QA nativa. docs/evidence/M4-M5-POLITICA-RED.md. Reintento por error del motor en siguiente ficha.

- Control 21:09 Bogotá: seis reintentos de conexión con demora creciente, misma fila/parcial, presupuesto de espera y controles priorizados. Recuperación y parada verificadas; límite completo explícito en 105.97 s, siete intentos y una fila fallida. -Shell 200 Rust, 15 nativas, 44 UI, 12 herramientas/release/PE; más un caso Rust explícito. Excluye login/429, sin cambios de red/reloj. docs/evidence/M4-REINTENTO-RED.md. Sigue búsqueda de historial; hitos abiertos.

- Control 21:17 Bogotá: buscador del historial conectado con ENES, contador/limpiar, sin coincidencias y virtualización; progreso activo no recalcula el filtro. Opciones de descarga en disclosure nativo por pantalla, valores conservados. -Shell: 200 Rust ordinarias, 15 nativas, 47 UI, 12 herramientas; release/PE. Filtro Node 5000 filas mediana 6.485 ms, no medición de ventana. docs/evidence/M5-BUSQUEDA-HISTORIAL.md. Pendientes QA y acciones de archivo, hitos abiertos.

- Control 21:29 Bogotá: calidad predeterminada de quince modos, prioridad de última calidad y aplicación en enlaces nuevos conectadas. Respuesta nativa confirma el guardado antes de actualizar memoria local. Ask revisa en formulario, no activa descargas directas. -Shell: 201 Rust ordinarias, 16 nativas, 49 UI, 12 herramientas/release/PE; ensayo largo previo. docs/evidence/M6-CALIDAD-PREDETERMINADA.md. Reglas por sitio a continuación, hitos abiertos.

- Control 21:41 Bogotá: reglas por sitio de hasta 50 conectadas, canónicas/IDNA y con prioridad del dominio más específico. Editor conserva borrador y ajustes si falla; datos inválidos no desaparecen silenciosamente. -Shell: 204 Rust ordinarias, 17 nativas, 53 UI, 12 herramientas, release/PE y diez assets. docs/evidence/M6-REGLAS-SITIO.md. Adaptador Windows rechaza reglas de fotos hasta conectar ese motor; decodificador Kotlin de compatibilidad intacto. M6 sigue parcial.

- Control 21:56 Bogotá: preferencias de música/portada persistidas y aplicadas en ambos modos según Android; corrige restricción anterior de Simple. -Shell: 205 Rust ordinarias, 17 nativas, 54 UI, 12 herramientas/release/PE. M4A real con nombre, etiquetas y portada; verificación independiente de 174 paquetes AAC idénticos. docs/evidence/M6-PREFERENCIAS-MUSICA.md. Sin ventana ni cierre; continuar integración multimedia de M4.

- Control 22:12 Bogotá: subtítulos dentro de MP4/MKV y capítulos incrustados conectados; recorte incompatible bloqueado como en Android. -Shell: 208 Rust ordinarias, 17 nativas, 56 UI, 12 herramientas/release/PE; tres trabajos reales, idiomas y textos cotejados, dos capítulos, cero sidecars. docs/evidence/M4-M5-SUBTITULOS-CAPITULOS.md. Decisión: publicación de un archivo sigue vigente; subtítulos separados/división esperan transacción de múltiples salidas. Hitos abiertos.

- Control 23:56 Bogotá: grupos de enlaces con aceptación atómica, sin descargas parciales por entrada inválida o fallo de guardado. Formulario, defaults por sitio, duplicados y detalle ENES; tres salidas reales sin sobrescritura, hashes e historial correctos. -Shell 210 Rust ordinarias, 18 nativas, 60 UI, 12 herramientas/release/PE. Medición separada de consulta conjunta: 1000 enlaces/5000 filas, 25,5 ms mediana frente a 12,2 s repetida; no ventana. docs/evidence/M4-M5-GRUPOS-ENLACES.md. Seguir selección de listas; todos los hitos abiertos. Reanudación única en este chat creada para 18 noviembre 05:05 Bogotá a petición de Sebas.

- Control 2026-11-18 00:04 Bogotá: inspección/selección de listas conectada a grupos, límite explícito de 1000 y exclusión de carruseles/entrada única corregida con regresión. -Shell 211 Rust ordinarias, 18 nativas, 65 UI, 12 herramientas/release/PE. Lista local real de tres medios correcta; selección parcial solo modelo/controlador. docs/evidence/M4-M5-LISTAS.md. Sin ventana/instalador/publicación, todos los hitos abiertos.

- Control 2026-11-18 00:19 Bogotá: Comentarios con revisión de cuatro datos/URL oficial y copia explícita; lectura Windows real, sin nuevos paquetes/lock/avisos. -Shell 212 Rust ordinarias, 19 nativas, 68 UI, 12 herramientas y release/PE; UI y release repetidos tras aviso final. docs/evidence/M6-COMENTARIOS.md. C31 añadido y W28 corregido a parcial según evidencia existente. Android Redmi aplazado con guía de recogida, sin tocar teléfono ni código Android. Próximo: actualizar el instalador de ensayo; todos los hitos abiertos.

- Control 2026-11-18 00:30 Bogotá: instalador actualizado a04b1bd/sourceDirty=false, 107603442 bytes, SHA 7c95f708b178a8653c14f6e9208ae26241402debec4111da0c9b4e0115e31164. Dos paquetes idénticos en caché; fallo de carga NSIS normal y marcador NSS remanente explicados con comparación en memoria, sin modificar Windows/binario. Suite completa 212 Rust ordinarias/19 nativas/68 UI/12 herramientas; firma test y ensayo con nueve hitos bloqueados correctos. docs/evidence/M9-INSTALADOR-ACTUALIZADO.md. No instalación/entorno limpio/ventana/publicación; continuar funciones/documentación independientes.

- Control 2026-11-18 00:35 Bogotá: README Windows con uso/compilación y evidencia frente a pendientes, 13 enlaces locales correctos. Gap de rutas detectado por lectura: estado y trabajo derivan de app_data_dir; DESIGN separa temporales locales. docs/evidence/M4-RUTAS-PENDIENTES.md propone migración para Claude, sin datos reales leídos/movidos ni código cambiado. Continuar pendientes independientes; no cierra M4/M8.

- Control 2026-11-18 00:42 Bogotá: auditoría de casos Android localizó aviso de duplicados activos ausente en Queue, aunque el núcleo lo portaba. Regresión roja→verde con cola sin salida, parada/reapertura/reanudación/cancelación y DTO/texto ENES; grupos comparten consulta. -Shell 213 Rust ordinarias/19 nativas/69 UI/12 herramientas/release/PE. docs/evidence/M4-DUPLICADOS-ACTIVOS.md. Instalador previo, sin cierre.

- Control 2026-11-18 00:48 Bogotá: contraste de botones Paper/Sky corregido numéricamente y regla estrecha que ocultaba detalles retirada; filas mantienen 88 px. Cuatro guías visuales, lint correcto y -Shell 213 Rust ordinarias/19 nativas/69 UI/12 herramientas/release/PE. docs/evidence/M5-CONTRASTE-Y-FILAS.md. Revisión estática, sin certificación de ventana/200 %; instalador anterior.

- Control 2026-11-18 01:07 Bogotá: catálogo local Windows conectado a nombres ingleses de subtítulos, con respaldo puro y códigos originales intactos. Ejemplo OS y regresiones correctos; sin paquetes/lock/avisos nuevos. -Shell 216 Rust ordinarias/19 nativas/69 UI/12 herramientas/release/PE. docs/evidence/M3-M4-IDIOMAS-SUBTITULOS.md. Sin ventana, instalador previo y nueve hitos abiertos.

- Control 2026-11-18 01:14 Bogotá: límite por descarga nueva guardado/IPC/grupos/detalle ENES, 0 sin límite. Un fragmento cuando hay límite; trabajos existentes conservan valor. -Shell 217 Rust ordinarias/19 nativas/70 UI/12 herramientas/release/PE; lint correcto. Ensayos HTTP locales mismo MP4: 64 KiB/s 15.3535 s frente a ilimitado 7.2185 s, bytes/identidad/historial correctos. docs/evidence/M4-M6-LIMITE-TRANSFERENCIA.md. Proxy/transportes restantes/ventana pendientes; W29 parcial, instalador previo.

- Control 2026-11-18 01:24 Bogotá: proxy HTTP/HTTPS opcional y sin credenciales conectado a inspecciones y nuevos trabajos/grupos, valor conservado al reanudar; defaults vacíos del motor y sin ajustes Windows. Regresiones y -Shell 219 Rust ordinarias/19 nativas/71 UI/12 herramientas/release/PE correctos; lint correcto. Ensayo real exige proxy: 3 solicitudes, 0 directas/prohibidas, mismos bytes/identidad/historial. docs/evidence/M4-M6-PROXY.md. HTTPS/CONNECT/otros transportes/ventana pendientes, W29 parcial e instalador previo.

- Control 2026-11-18 01:36 Bogotá: inventario trazable M3 de 45 clases/320 casos Android, hashes y referencias; 47 portados/42 adaptados/7 no aplicables/224 pendientes. Diagnóstico de espacio restante ausente reproducido/corregido y vectores/aserciones de nombres, calidad y medios ampliados. -Shell 221 Rust/19 nativas/71 UI/12 herramientas/release/PE; tras solo pruebas, check base 222 Rust/71 UI/12 herramientas. Ver docs/M3-COBERTURA.md. Verificador estricto bloquea por incompleto; M3 abierto, continuar las revisiones.

- Control 2026-11-18 05:34 Bogotá: publicación adelantada de un miembro de grupo reproducida en rojo y corregida, con espera solo ante anteriores activos. Seis pruebas de procesos cubren orden/parada/reintento/independencia; -Shell 231 Rust ordinarias/19 nativas/72 UI/12 herramientas/release/PE y lint correctos. Ensayo real de tres medios repetido con bytes/identidades/historial correctos. docs/evidence/M4-ORDEN-GRUPOS.md. Sin ventana, instalador anterior, ocho huecos de la matriz y todos los hitos abiertos.

- Control 2026-11-18 05:51 Bogotá: parser puro release estable/último JSON/candidata NSIS x64, con origen exacto, integridad y límites; rojo por módulo ausente y cinco pruebas verdes. -Shell 236 Rust ordinarias/19 nativas/72 UI/12 herramientas/release/PE. docs/evidence/M3-M6-CANDIDATO-ACTUALIZACION.md. Matriz 320: 94 portados/214 adaptados/8 no aplicables/4 huecos de índice UI. Sin transporte/firma de producto/instalación; proveedor TLS aún pendiente. M3 sigue abierto por comprobación de métodos fuera del corpus de pruebas; próximo UrlUtils.

Control del 22 de noviembre. M4 verificó la firma del manifiesto de gallery-dl 1.32.20 y la suma del binario incluido. M5 comprobó los eventos DOM de arrastre en WebView2, pendiente el gesto externo. M6 probó con respuestas sintéticas el transporte del instalador de tamaño y huella verificados. M8 excluyó las variables heredadas de proxy para descargas del teléfono. Quedan incorporar la verificación de firmas de distribución y la compuerta de conexiones del receptor. [Pruebas](ESTADO.md#ejecutado).

Control del 22 de noviembre. La ventana en Simple mostró tres imágenes de una galería pública, guardó la única foto seleccionada con el teclado y la mantuvo terminada al reabrir. M7 verificó también la descarga al destino de 310 caracteres con el directorio interno corto. [Galería](docs/evidence/M4-GALERIA-SINTETICA.md#descarga-de-una-foto-de-la-colección-pública) · [Ruta de destino](docs/evidence/M7-SECUENCIAS-DE-COLA.md#ruta-de-destino-de-310-caracteres).

Control del 22 de noviembre. La cola convirtió un AIFF de 24 bits a FLAC y conservó la huella del PCM decodificado. La clasificación de destinos de ENLACE-TEL y de galerías públicas incorporó tres rangos reservados. El ensayo de firma usó una copia temporal del instalador, conservó los archivos originales y comprobó la limpieza al pasar y al fallar. Sigue pendiente el ciclo de la candidata estable. [Pruebas de cola](docs/evidence/M7-SECUENCIAS-DE-COLA.md#conversión-de-aiff-a-flac) · [Destinos reservados](docs/evidence/M8-AVISOS-WINDOWS.md#prefijos-reservados-en-la-clasificación-de-destinos) · [Firma aislada](docs/evidence/M9-RECONSTRUCCION-20261119.md#firma-de-ensayo-en-una-copia-aislada).

Control del 22 de noviembre. El límite de 8 MiB rechazaba la vista previa de una colección pública grande. La salida reducida del motor permitió inspeccionar la colección, devolver 997 fotos y mostrar que se alcanzó el límite de 1.000 entradas. La colección pequeña volvió a guardar una foto y a recuperarla al reabrir. Queda repetir la vista previa con ventana en Avanzado. [Galería grande](docs/evidence/M4-GALERIA-SINTETICA.md#vista-previa-de-una-colección-grande).

## Decisiones de Claude recibidas el 22 de noviembre

- ENLACE-TEL. La revisión Kotlin contiene la corrección de la respuesta temprana de emparejamiento. El ensayo JVM posterior pasó contra el receptor de Windows.
- Papelera. El traslado por el Shell pasó con un archivo sintético y conservó en Historial el resultado al reabrir. Una discrepancia se registra para revisión manual. Escape cerró la confirmación y conservó el vídeo. Quedan la aceptación en la ventana y el uso de Restaurar.
- Varias salidas. La cola guarda los SRT junto al vídeo con el mismo nombre base y sufijo de colisión. El diario pasó las pruebas de recuperación parcial y el motor real guardó las dos pistas SRT con el vídeo. Quedan los capítulos divididos en una carpeta por trabajo. [Prueba](docs/evidence/M4-M5-SUBTITULOS-CAPITULOS.md#integración-en-la-cola).
- gallery-dl queda fijado en 0.1. La firma del manifiesto se verifica en el empaquetado, con GnuPG. La aplicación deja el motor de galerías fuera de su comprobación automática.
- La importación de sesiones conserva DPAPI. La versión 0.1 no entrega sesiones al motor. El criterio V5 se acepta con este límite.
- Motor en Windows. Con un alias corto disponible, la cola pasó con una raíz interna de 279 caracteres y un destino de 310. La aplicación avisa si el motor precisa ese alias y el volumen carece de uno. ENLACE-TEL conserva pendiente la compuerta por conexión y su verificación.

Control del 22 de noviembre. M5 añadió una línea fija entre las opciones de descarga y el área de navegación y cola. Se verificó en oscuro, claro y contraste forzado con la interfaz renderizada y datos de ensayo. La compilación de Windows pasó 677 pruebas ordinarias, formato, Clippy e inspección PE. [Prueba](docs/evidence/M5-ESPACIADO-BARRA.md#separación-entre-opciones-y-cola).

Control del 23 de noviembre. En WebView2, el separador permaneció fijo al desplazar las opciones y el historial de prueba mostró los SRT. El cliente Kotlin repitió el recorrido completo por bucle invertido. M6 corrigió la recuperación de la configuración anterior ante un cambio fallido. M8 probó el reinicio de ENLACE-TEL con la Papelera y una identidad nueva fuera del directorio anterior. M9 volvió a cotejar el instalador archivado y conserva los seis bloqueos. [Estado](ESTADO.md#ejecutado).

Control del 23 de noviembre. M4 y M7 pasaron la descarga pública en Avanzado. M5 conserva el foco y el desplazamiento de la sección de opciones al recibir un enlace. M6 pasó el cambio simulado de tema. M8 guarda también las identidades internas de los certificados. Pasaron 689 comprobaciones en la primera tanda. El ensayo siguiente restauró un archivo sintético mediante Windows y verificó la reactivación del original en el historial. [Estado](ESTADO.md#ejecutado) · [Restauración](docs/evidence/M4-MOSTRAR-EN-EXPLORADOR.md#verificar-un-original-restaurado).

Control final de la tanda del 23 de noviembre. Pasaron 691 comprobaciones ordinarias. A04 y A05 quedan verificadas tras probar la galería pública y las dos variantes del perfil. M9 mantiene bloqueado el paquete archivado aunque se simulen los nueve hitos cerrados, porque su registro lo marca como prueba y sin aceptación. Restan la división por capítulos, la integración de Seguidos para galerías, la compuerta de ENLACE-TEL y los criterios abiertos de M5–M9. [Estado](ESTADO.md#ejecutado) · [Paridad](docs/evidence/M7-PARIDAD.md).

Control posterior. La división por capítulos pasó en la cola con el motor fijado y un servidor local. Se conservó el vídeo completo cuando faltaban capítulos. La carpeta usa la plantilla de nombre de la descarga y aparece mientras se completa el traslado. Historial ofrece las salidas después de verificar todos los archivos y guardar el registro. En caso de elegir subtítulos, el selector impide dividir los capítulos. [Pruebas](docs/evidence/M4-M5-SUBTITULOS-CAPITULOS.md#división-desde-la-cola).

La compilación de esta tanda pasó 696 comprobaciones ordinarias. M6 conservó la opción de capítulos en el historial portable y omitió rutas locales. M7 volvió a medir la respuesta nativa de 5.000 filas. M8 valida el puerto de los trabajos del teléfono antes de reanudar, incluso con aprobaciones antiguas. M9 mantuvo bloqueado el instalador archivado. [Estado](ESTADO.md#ejecutado).

Control del 23 de noviembre. Pasaron 699 comprobaciones ordinarias y la inspección PE. M4 y M5 repitieron la solicitud de audio desde Historial, comprobaron el nuevo aviso y crearon una presentación con la foto pública y audio local. M8 unificó la validación DNS inicial y verificó HLS y CONNECT autenticado con los motores fijados en un ensayo aislado. Sigue pendiente imponer la compuerta a los procesos de descarga. M9 conservó el bloqueo del instalador archivado incluso al simular que se completaron los nueve hitos. [Estado](ESTADO.md#ejecutado).

La tanda siguiente pasó otras 699 comprobaciones ordinarias. M7 quitó una copia de los registros internos al preparar el historial. La respuesta conservó 1.198.056 bytes para 5.000 trabajos. En WebView2, el filtro dejó una fila y el cierre preservó la cola y los ajustes. La memoria observada sigue sobre la referencia de 200 MB. M8 añadió los bloques reservados de documentación y benchmarking verificados en IANA. [Estado](ESTADO.md#ejecutado).

M5 comprobó el separador, el formulario y el retorno de foco de Detalles con escala aplicada solo a WebView2. M6 repitió la verificación de firma sobre una copia temporal del paquete archivado con una clave de prueba. Se comprobó el rechazo de cuatro variantes defectuosas y la huella del original. Quedan la escala de Windows y el ciclo de actualización con el paquete firmado para distribución. [Estado](ESTADO.md#ejecutado).

M4 exige verificar la restauración antes de usar un medio marcado por la Papelera en una presentación. M5 y M7 corrigieron la recuperación de la cola tras un salto de secuencia y conservaron los avisos visibles. Pasaron 64 rondas con IPC simulado y un recorrido de cinco descargas simultáneas en Windows. El 24 de noviembre, se comprobó el anuncio en el DOM de una o varias tareas recuperadas. Queda comprobar la voz de Narrator. [Estado](ESTADO.md#ejecutado).

Control del 24 de noviembre. M4 y M6 superaron tres colisiones de archivos temporales del almacén y de la exportación. M5 pasó el recorrido de contraste forzado en WebView2. La compilación pasó 700 comprobaciones ordinarias. Retiré 428 cachés de depuración antiguas, con 22,55 GiB adicionales libres, y cotejé las huellas del ejecutable y el instalador archivado. M9 mantiene el bloqueo de publicación. [Estado](ESTADO.md#ejecutado).

M7 pasó el cierre de la ventana con cinco transferencias en curso. Al reabrir, mantuvo los cinco parciales. Cada transferencia retomó los bytes guardados y produjo un archivo idéntico a la fuente. Terminaron todos los procesos de motor observados. La matriz mantiene 5 de 22 funciones verificadas. [Cierre con descargas activas](docs/evidence/M7-LECTURA-HISTORIAL-GRANDE.md#cerrar-y-reabrir-durante-cinco-descargas) · [Paridad](docs/evidence/M7-PARIDAD.md).

M5 corrigió el foco al esperar fotogramas del recorte y descartó la respuesta tardía cuando se desactiva. Pasaron la interfaz renderizada con IPC simulado, los dos tamaños y el contraste forzado. [Recorte](docs/evidence/M4-M5-RECORTE.md#foco-mientras-se-cargan-los-fotogramas).

M4 y M5 probaron en Windows el recorte de los segundos 2 a 5. La cola publicó un MP4 de tres segundos y el historial mostró el intervalo. Queda la vista previa con una cuadrícula HTTPS real en la aplicación instalada. Pasaron las 700 comprobaciones ordinarias de la compilación `94b3c6de…856690`. [Recorte en Windows](docs/evidence/M4-M5-RECORTE.md#recorte-completo-en-windows).

M4 y M5 comprobaron el selector de SRT en la ventana de Windows. Al encontrar un SRT preexistente, los tres archivos conservaron un nombre base común y el vecino conservó sus bytes. La segunda apertura recordó inglés, español y el formato. M7 verificó A07 y recalculó la matriz a 59,09 de 100. [Subtítulos](docs/evidence/M4-M5-SUBTITULOS-CAPITULOS.md#srt-separados-en-la-ventana-de-windows) · [Paridad](docs/evidence/M7-PARIDAD.md).

M6 verificó el guardado, la prioridad y la retirada de reglas por sitio en Windows. La validación completa de direcciones rechazó credenciales ficticias y preservó ajustes. M7 marcó A03 como verificada según los modos de vídeo y audio del editor Android. Windows ofrece el recorrido en Ajustes. La matriz quedó en 61,36 de 100. M9 volvió a comprobar el instalador archivado y conservó el bloqueo de publicación. [Reglas por sitio](docs/evidence/M6-REGLAS-SITIO.md) · [Paridad](docs/evidence/M7-PARIDAD.md) · [Instalador](docs/evidence/M9-RECONSTRUCCION-20261119.md#firma-de-ensayo-en-una-copia-aislada).

M4 y M5 conservaron una inspección de lista ante cambios de la pantalla y descartaron su respuesta si el usuario se iba de Varios enlaces. El DOM pasó la selección de dos elementos; la prueba con el motor no pudo acceder al servidor local. M6 evitó volver a exportar la ruta o consulta de una regla importada. [Listas](docs/evidence/M4-M5-GRUPOS-ENLACES.md#inspección-de-listas-al-recibir-otro-enlace) · [Perfil](docs/evidence/M6-EXPORTAR-PERFIL.md#dominios-en-las-reglas-importadas).

M6 completó en Windows el ciclo de importación y exportación en una copia aislada. Los ajustes y la copia exportada conservaron el dominio y la calidad. El original conservó su huella. Pasaron 704 comprobaciones ordinarias de `fa9ea60c…c7e3f`. [Perfil](docs/evidence/M6-EXPORTAR-PERFIL.md#dominios-en-las-reglas-importadas).

M7 repitió dos muestras de memoria por tamaño de historial. Las dos de 5.000 trabajos quedaron entre 198,67 y 199,97 MB, y las vacías entre 186,29 y 190,28 MB. Historial mostró las 5.000 filas y el filtro dejó una. Faltan las medidas en una instalación limpia. [Memoria](docs/evidence/M7-LECTURA-HISTORIAL-GRANDE.md#dos-repeticiones-por-tamaño-de-historial).

M5 y M6 probaron por teclado los formatos de audio, las resoluciones Avanzadas y «Preguntar cada vez». Un enlace nuevo recuperó el valor guardado y la reapertura dejó la cola vacía. A02 queda verificada y la paridad de M7 sube a 63,64 de 100. [Calidad](docs/evidence/M3-M5-AUDIO.md#selector-en-windows) · [Paridad](docs/evidence/M7-PARIDAD.md).

M4 verificó etiquetas de álbum en siete opciones de audio y portada junto con subtítulos en MKV. M5 y M6 comprobaron en Windows los valores de portada para audio y vídeo, la exclusión de WAV y las preferencias al reabrir. A09 y A11 quedan verificadas. La paridad de M7 sube a 68,18 de 100. [Motores](docs/evidence/M4-M5-MUSICA-PORTADA.md#álbum-en-siete-opciones-de-audio-y-portada-con-subtítulos-mkv) · [Ventana](docs/evidence/M6-PREFERENCIAS-MUSICA.md#portada-y-etiquetas-en-la-ventana-de-windows).

M5 recorrió el selector de WAV y las etiquetas con el teclado al 200 % de zoom de contenido. El foco y el separador permanecieron visibles. M8 cotejó los 56 comandos y repitió las dos pruebas de origen. [Teclado](docs/evidence/M5-TEXTO-Y-ZOOM.md) · [Comandos](docs/evidence/M8-AVISOS-WINDOWS.md).

M5 y M6 probaron la plantilla global en Windows y corrigieron la reutilización de la plantilla individual tras aceptar o limpiar un enlace. Pasaron la regresión de reintento y edición concurrente, el recorrido nativo y las 704 comprobaciones ordinarias de `22d3b8ee…163d6`. A16 conserva pendiente el ensayo del servicio externo. [Plantillas](docs/evidence/M4-M5-NOMBRES.md#la-elección-individual-termina-con-la-descarga).

M8 acotó los ajustes entregados a la ventana. La regresión verificó que las respuestas omiten los campos antiguos y el almacén conserva sus bytes. En Windows guardé una paleta y comprobé la paleta, una regla de sitio y el límite de transferencia al reabrir. [Ajustes que recibe la ventana](docs/evidence/M8-AVISOS-WINDOWS.md#ajustes-que-recibe-la-ventana).

M5 y M6 comprobaron el límite del nombre de paleta con Enter en Windows. Se conservó el borrador y se guardó después de corregirlo. En Comentarios, los controles del reporte anterior ya quedan retirados si falla preparar otro. [Paletas](docs/evidence/M6-EDITOR-DE-PALETAS.md#límite-en-el-nombre) · [Comentarios](docs/evidence/M6-COMENTARIOS.md#reemplazar-un-reporte).

La compilación `1dcb0799…24cc5` pasó 707 pruebas ordinarias. M7 repitió la prueba explícita de 5.000 filas. En Windows, el recorrido de la Papelera canceló con Enter y conservó el original de ensayo. La vista previa de Comentarios reemplazó una sugerencia por un reporte de fallo. M9 volvió a comprobar el instalador archivado y conservó el bloqueo. [Estado](ESTADO.md#ejecutado).

M6 y M8 comprobaron un perfil combinado con paleta propia, regla de sitio y un campo de ensayo local. La prueba nativa verificó la respuesta de ventana, el archivo guardado y la exportación. El arranque comparte el constructor de respuesta con la aplicación del perfil. Pasaron 708 pruebas ordinarias de `1155e371…e80295`. Queda repetir el perfil combinado mediante el selector de Windows. [Perfil](docs/evidence/M6-EXPORTAR-PERFIL.md#perfil-con-paleta-y-regla-tras-acotar-los-ajustes-de-ventana).

26 de noviembre. Claude llevó ENLACE-TEL desde Kotlin y desde un Samsung hasta el receptor con compuerta por la conexión de depuración. Continúan pendientes la red local y una descarga pública por HTTPS. Windows dejó desactivado de forma explícita el inspector. Pasaron las pruebas de la configuración, las verificaciones que no requieren los sockets denegados, Clippy y la inspección PE. [Estado](ESTADO.md#ejecutado).
