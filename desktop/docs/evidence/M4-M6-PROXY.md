# M4–M6 · Proxy para inspecciones y descargas

2026-11-18, 01:24 Bogotá. W29 parcial; nueve hitos abiertos.

Ajuste win_proxy vacío por defecto, en el registro/buscador de red con recursos EN/ES. Acepta un origen HTTP/HTTPS de hasta 2048 bytes, puerto opcional y sin credenciales, rutas adicionales, consultas, fragmentos ni controles. SOCKS y autenticación quedan explícitamente fuera de esta implementación. Vacío omite --proxy, manteniendo los defaults de red del motor; no equivale a forzar conexión directa. La opción --proxy se contrastó con el README oficial de la versión fijada del motor.

Inspeccionar enlace/lista captura el proxy actual. Descargas y grupos nuevos lo guardan en sus opciones; reanudar conserva ese valor. La política guardada prevalece sobre un campo del procesamiento recibido por IPC. La conversión local no usa proxy. El detalle indica «Proxy configurado» sin mostrar su dirección. No cambia proxy de Windows, variables persistentes ni cortafuegos; no implementa un proxy para toda la aplicación ni para actualizaciones futuras.

Pruebas rojas por interfaces/campo ausentes y ajuste UI inexistente, seguidas de verde. El adaptador rechaza la política inválida antes de crear trabajo o tomar el turno; el motor falso comprueba un argumento literal canónico y el separador de enlace. Prueba de cola ampliada comprueba --proxy y valor tras reabrir. Validación cubre credenciales, esquemas ajenos, rutas, consultas, fragmentos, controles, tipos y límites. El detalle EN/ES evita incluir el host. Un error de orden de argumentos en el ejemplo de prueba se detectó al compilar y se corrigió antes de la suite final.

tools/check.ps1 -Shell correcto: 219 Rust ordinarias de núcleo/motor, 19 nativas, 71 UI y 12 herramientas; formato, Clippy, sintaxis, release x64/manifiesto correctos. Lint de aplicación 0 fallos/avisos. Evidencias ignoradas proxy-check.log, proxy-ui-red.log y proxy-ui-green.log. Sin dependencias nuevas.

tools/verify-proxy.mjs ejecutado en el contexto ampliado autorizado. Dos servidores exclusivamente loopback; el proxy solo reenvía al único archivo de prueba permitido y rechaza destinos/CONNECT ajenos. La fuente exige una marca efímera que solo añade el proxy: el acceso directo fallaría. Inspección real y descarga real correctas: 3 solicitudes por proxy, 3 aceptadas en la fuente, 0 directas y 0 destinos prohibidos. MP4 generado de 9361 bytes; SHA-256 5b7be41eedba03da76277dd1c6e78879494ba5999fbae5d06a317cb179cebd8e, resultado idéntico y original intacto. Identidad fuerte, proxy persistido e historial reabierto correctos. Evidencia proxy-real.json; ningún secreto de producción ni dato personal.

Sin comprobar: ventana, teclado/200 %, proxy HTTPS/TLS/CONNECT, autenticación, transportes de emisión y otros motores. No se ejecutó instalador ni se publicó. Las copias de trabajo duraderas siguen conservadas hasta definir su contrato de propiedad.

Referencia primaria: [opciones de red de yt-dlp 2026.10.26](https://github.com/yt-dlp/yt-dlp/blob/2026.10.26/README.md#network-options). El motor permite más formas de proxy; QuietDLP aplica deliberadamente el subconjunto documentado arriba.
