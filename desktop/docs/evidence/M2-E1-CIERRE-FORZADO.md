# M2 · E1 de cierre forzado sobre la ventana real

Comprobado el 2026-11-18, 21:39 Bogotá. Revisión de producto `e9c49cf`; release SHA `9bda608ae4f65615393afa66476180a65c9181dc1084071bd2c781161f97cb0e`. M2 sigue abierto por instalación/desinstalación. M3 sigue siendo el único hito cerrado.

Se reutilizó exclusivamente la instancia y carpeta de prueba marcadas, con siete vídeos generados y sin datos/cuentas reales. Servidor HTTP propio en 127.0.0.1, lectura de motores fijados con SHA correcto y vídeo sintético de 2.561.895 bytes, SHA `299b61f0448f467a286341412c8aac9ed31ae0101b15b7fa05892b1fcacb43b2`. Transferencia limitada en el servidor a bloques de 8 KiB cada 200 ms y soporte Range. El destino es outputs dentro de esa carpeta aislada, en lugar de Videos del usuario.

Recorrido ejecutado:

1. Desde la ventana real ES, pegar el enlace y Descargar crea un único trabajo `18e951aece8d13c0-1`; se observó progreso en la interfaz antes de interrumpirlo.
2. Se capturaron los identificadores del padre y sus nueve descendientes, incluidos dos procesos yt-dlp, conhost y seis WebView2. Antes de terminar únicamente el padre PID 13048 se verificaron ejecutable exacto, argumento --data-dir de prueba, único trabajo y estado persistido downloading. El primer intento de comprobación esperaba erróneamente el nombre running y abortó antes de cerrar nada; se corrigió la comprobación al estado real.
3. Tras el cierre forzado, cero de los diez procesos capturados seguían vivos. El parcial conservó 1.766.644 bytes. No se cerraron otros procesos ni aplicaciones.
4. Reabrir con el mismo wrapper recuperó nueve trabajos totales, el mismo ID en pausa y el aviso visible «Se interrumpió al cerrar la aplicación». No arrancó automáticamente ni duplicó el trabajo.
5. Reanudar desde Detalles inició una petición HTTP 206 desde el byte 1.766.644, registrada por el servidor. Se observó progreso y Terminada · 100 % en Detalles; el mismo ID terminó Done con salida de 2.561.895 bytes y SHA idéntico al original y a las descargas limpias previas.
6. Cola con nueve trabajos, siete salidas; seis archivos anteriores y los bytes de seguimiento/sesiones/ajustes conservados exactamente. Cierre normal final y servidor detenido; no queda proceso propio de app/servidor.

No hubo cambio de producto durante esta prueba. El mismo release ya pasó `tools/check.ps1 -Shell`: 324 Rust ordinarias, 33 nativas, 105 UI y 16 herramientas, formato/Clippy/sintaxis/release/PE correctos. No se repitió toda la suite tras una prueba exclusivamente de ejecución y documentación.

Evidencia ignorada en spikes/evidence: m2-e1-before.json, m2-e1-processes-running.json, m2-e1-at-kill.json, m2-e1-after-kill.json, m2-e1-reopened.json, m2-e1-completed.json y m2-e1-host.json. El servidor de prueba se conserva como código desechable en spikes/S2-gui-authorized-20261118/serve-e1-host.mjs.

Esta ejecución acredita el criterio de padre terminado sin motores huérfanos de M1/V1, E1 sobre app real de M2 y el caso concreto de persistencia/recuperación de M4/M7. No acredita todos los criterios de esos hitos, instalación, apagado de Windows, corte de energía, publicación interrumpida en otro punto, cinco descargas simultáneas ni rendimiento total de WebView. No instala, registra protocolos ni cambia ajustes de Windows.

Siguiente: reconstruir y revisar el instalador actual, comprobar que la carpeta destino y las entradas de instalación no pertenecen a otra instalación, y preparar el recorrido de instalación/desinstalación preservando datos. La acción de instalación mediante Windows requiere confirmación inmediatamente antes de ejecutarla, según la política de computer-use; la autorización general de uso del PC sigue vigente.
