# M2 · Instalación real en carpeta de pruebas

2026-11-18, 22:21 Bogotá. Sebas confirmó explícitamente instalar la copia de prueba en test-data/installed-m2-20261118. Instalación y ejecución completadas; desinstalación todavía no ejecutada. M2 abierto, M3 único cerrado.

Se usó la copia fija QuietDLP-M2-c3d6a98-setup.exe: fuente limpia c3d6a98, versión 0.1.0 x64, 107.884.138 bytes/SHA-256 4bcce51d1d9024b6fa7c118ec867dcbecbf5f2524f23d11c90c8bc33025261ba. No incluye la ficha visual posterior fcc3080.

Inmediatamente antes de instalar se repitieron las comprobaciones de SHA, destino inexistente y ausencia de registros/accesos/autoinicio propios. El asistente NSIS mostró instalación completada correctamente. Antes de Finish se desmarcaron Run QuietDLP y Create desktop shortcut, comprobado en pantalla; no se abrió el perfil habitual ni se creó acceso de escritorio. WebView2 ya estaba disponible, sin instalación adicional solicitada.

Comprobaciones ejecutadas:

- El ejecutable instalado tiene SHA 21604c545a6dea1853b1b57a25a86000133eadf738f6477b6414a85c04341b59, correspondiente al marcador NSS documentado durante el empaquetado, frente a UNK en el artefacto compilado. Inspección PE correcta, timestamp cero.
- Los cinco motores coinciden con spec/engines.json. WebView2Loader.dll y las tres licencias/avisos coinciden con sus entradas de empaquetado. Se generó uninstall.exe.
- Registro por usuario: versión 0.1.0 y destino previsto. NSIS guarda InstallLocation entre comillas; la primera aserción estricta lo rechazó, se leyó el valor y se normalizó antes de comprobarlo. No fue un fallo de instalación ni se modificó el registro para corregirlo.
- Protocolo quietdlp con propietario app.quietdlp.desktop y comando exacto del ejecutable instalado con --protocol "%1"; acceso en Inicio presente, escritorio/autoinicio ausentes. Se verificó el registro sin invocar el protocolo, porque esa invocación usaría el perfil habitual.
- Apertura mediante wrapper propio con --data-dir gui-authorized-20261118-a. Cola previa y datos ES disponibles. Los procesos del descargador procedían de engines/yt-dlp.exe dentro de la carpeta instalada.
- Nueva descarga del vídeo generado en 127.0.0.1:60429/installed-test.mp4, trabajo 18e95412bbfe61d0-1. La primera instancia del servidor local, en el entorno restringido, no recibió solicitudes y la app mostró espera/reintento de conexión. Se detuvo ese servidor, se conservó su registro vacío y se abrió el mismo servidor/puerto desde el entorno del PC. La misma tarea terminó automáticamente, sin nuevo ID ni reenvío manual: dos GET observados y Done/100 %.
- Salida installed-test [installed-test].mp4: 2.561.895 bytes/SHA 299b61f0448f467a286341412c8aac9ed31ae0101b15b7fa05892b1fcacb43b2, idéntica a la fuente. Historial real mostró 8 de 8 tareas terminadas. Diez trabajos en total, incluidas dos pausas anteriores; ocho vídeos con el mismo SHA. Ajustes, seguimiento y sesiones conservan sus bytes anteriores. App cerrada y servidor detenido.

Evidencias ignoradas: m2-install-confirmed-preflight.json, m2-installed-files.json, m2-installed-pe.json, m2-installed-registry.json, m2-installed-processes.json, m2-installed-server-isolated-no-requests.json, m2-installed-server.json y m2-installed-gui-proof.json. No se repitió la suite de producto: el paquete es el mismo artefacto verificado en M2-INSTALADOR-PREPARADO, con 324 Rust ordinarias/33 nativas/105 UI/16 herramientas.

Se pidió confirmación para desinstalar únicamente esta copia, conservar todos los datos y dejar desmarcada la opción de borrar datos. La política de computer-use exige confirmación al retirar archivos mediante interfaz; el permiso general del PC sigue vigente. Hasta completar esa acción y comprobar archivos/registro/datos, no se cierra M2. No es una prueba de actualización desde otra versión, firma real, entorno limpio ni publicación.

## Control de desinstalación · 22:25 Bogotá

Sebas confirmó retirar la copia conservando datos. Preflight repetido correcto; Computer Use rechazó abrir el ejecutable exacto uninstall.exe con «product policy blocks this app». No se ejecutó la desinstalación, no se borró nada y no se usó otra vía para eludir el bloqueo. Es una restricción de la herramienta, no una aprobación automática rechazada ni autorización pendiente. Se solicitó a Sebas abrir manualmente ese desinstalador y dejar desmarcada la opción de borrar datos; después se comprobarán archivos/registros/almacenes. Evidencia m2-uninstall-confirmed-preflight.json. M2 permanece abierto.

## Desinstalación manual y repetición pendiente

Control posterior a las 22:36–22:37 Bogotá, registrado al retomar a las 23:31. Sebas informó que desinstaló manualmente y seleccionó por error la opción de borrar datos. No se observó ese clic por control visual; se distingue su relato de las comprobaciones siguientes.

Ejecutado: carpeta instalada/uninstall.exe ausentes, acceso de Inicio y protocolo/entrada de desinstalación retirados, cero procesos de la copia instalada. Quedó la clave de preferencias del fabricante HKCU/Software/quietdlp/QuietDLP; no se eliminó manualmente ni se declara retirada total del registro. Las dos rutas por defecto app.quietdlp.desktop no existían al comprobarlas; no se había inventariado su contenido anterior, por lo que no se puede afirmar qué borró allí la opción seleccionada.

El fixture externo de datos aislados sigue exactamente intacto: misma huella del archivo de cola con diez trabajos, ocho vídeos con hashes idénticos y ajustes/sesiones/seguimiento sin cambios. Esto no valida la opción de desinstalar conservando datos, porque esa opción no fue la elegida. Evidencias m2-after-user-uninstall-data-selected.json y m2-after-user-uninstall-registry.json.

Sebas pidió repetir la instalación y avisarle para desinstalar él dejando desmarcada la opción de borrar datos. El preflight de repetición no llegó a ejecutarse: la revisión automática falló por límite de uso, sin determinar que la acción fuera insegura. No se eludió la revisión ni se reinstaló por otra vía. Se avisará cuando haya una copia preparada; por ahora M2 sigue abierto y no hay una acción manual de desinstalación lista.

## Copia reinstalada para el segundo ensayo · 2026-11-19

Sebas completó la reinstalación autorizada. Se identificó en ejecución la copia de `test-data/installed-m2-20261118` y se cotejaron sus archivos con el paquete fijo. El fixture externo conservaba los SHA de diez trabajos, ocho vídeos y los tres almacenes. Se le avisó que ya puede retirar esa copia dejando desmarcada la opción de borrar datos. En la última comprobación de las 11:25, `uninstall.exe` y la ventana de esa copia seguían presentes. Pendientes la retirada manual, el cotejo posterior y la revisión de Claude.

## Muestra de reposo para M1/V2 · 12:43 Bogotá

Se identificó la copia por la ruta exacta del binario instalado y se midieron el proceso principal y seis descendientes WebView2 durante 7,943 segundos. Los siete procesos conservaron identidad y fecha de inicio durante la muestra. CPU acumulada de 0,0156 segundos. Al finalizar, la suma de los conjuntos de trabajo fue 146280448 bytes (139,50 MiB) y la de memoria privada fue 174608384 bytes (166,52 MiB). Los conjuntos de trabajo pueden contar páginas compartidas varias veces. La memoria privada corresponde a memoria comprometida privada. La lectura se hizo sobre la copia preparada y no movió ni cerró su ventana. Quedan por medir el tiempo de apertura y el rendimiento bajo carga.

2026-11-20. La copia fija todavía tiene `uninstall.exe`. El almacén aislado contiene diez trabajos y los ocho MP4 tienen el mismo SHA-256 que el vídeo original de prueba. Siguen pendientes la retirada manual con conservación de datos, el cotejo posterior y la revisión de Claude.

## Retirada con conservación de datos · 2026-11-20

A las 22:50 Bogotá, verifiqué el resultado de la retirada manual de la copia fija. Las capturas de Sebas muestran el destino test-data/installed-m2-20261118, la casilla «Delete the application data» desmarcada y la pantalla «Uninstallation Complete».

Comprobé que desaparecieron la carpeta de instalación, el ejecutable, el desinstalador y el acceso en Inicio. No quedaban procesos del ejecutable instalado ni acceso de escritorio. La lectura directa del registro de usuario confirmó en las vistas de 32 y 64 bits que ya no figuran la entrada de aplicaciones instaladas ni el protocolo quietdlp. La clave de preferencias del fabricante sigue presente, como corresponde a la opción de conservar datos. La consulta inicial al registro estaba restringida y no era concluyente. La comprobación final se hizo con permisos de solo lectura.

Cotejé el SHA-256 de los 12 archivos del registro previo, con coincidencia en todos. El almacén conserva los diez trabajos. Se conservan los ocho vídeos sintéticos, los ajustes, el seguimiento y las sesiones de prueba. La comprobación cubre la carpeta de datos aislada usada en el recorrido de M2.

Registros locales spikes/evidence/m2-retention-preflight-20261120.json y m2-retention-result-20261120.json. Prueba superada. Claude autorizó el cierre formal de M2 el 21 de noviembre a las 01:45 Bogotá. [Criterios y revisión](../M2-CIERRE-PENDIENTES.md).

El 21 de noviembre volví a cotejar los 12 archivos del ensayo con las huellas anteriores a la retirada. Coinciden los 12 y el desinstalador de la copia sigue ausente. Registro local `m2-retention-recheck-20261121.json`.
