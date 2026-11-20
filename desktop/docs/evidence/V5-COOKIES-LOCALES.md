# V5 · cookies.txt hacia el motor con servidor local

2026-11-18, 22:28 Bogotá. Verificación desechable del camino 1 de S5/V5. No cierra V5 ni M1, ni conecta todavía el almacén de sesiones de la app al descargador.

Ejecutado: spikes/S5-cookies-local-20261118/verify.mjs, con yt-dlp 2026.10.26 fijado/SHA f5389d3698ecde4ef06f4e6b1ce0294fe9ac1396228c8990b8d3416d6d177a7d. El ejecutor es el ejemplo Rust run-engine, que utiliza ManagedProcess, Job Object y temporal privado; presupuesto interno 45 s y externo 55 s. Se compilaron el ejemplo offline/locked y se comprobó la sintaxis del helper. No cambió código de producto, dependencias ni lock.

Solo se usaron un vídeo generado (2.561.895 bytes), un archivo Netscape de cookies sintéticas creado para la prueba y servidores en 127.0.0.1/127.0.0.2. El motor ignora configuración, caché, proxy y componentes remotos del usuario. No se abrió ni leyó ningún perfil de navegador. La cookie de prueba auth lleva prefijo HttpOnly; otras cuatro prueban ruta distinta, Secure sobre HTTP, caducidad y dominio distinto. Los registros del servidor guardan nombres, nunca valores de cookies.

| Caso ejecutado | Resultado observado |
| --- | --- |
| Recurso protegido sin archivo de cookies | Un GET sin cookies, rechazo HTTP 403 y ninguna salida. run-engine termina 101 por su aserción de éxito: fallo esperado del caso negativo, no crash de la aplicación. |
| Mismo recurso con cookies.txt | Dos peticiones con solo auth, salida correcta/SHA idéntico. No aparecen las cookies de otro dominio/ruta, caducada o Secure sobre HTTP. |
| Ruta pública fuera de /private | Dos peticiones sin cookies, salida correcta/SHA idéntico. |
| Redirección de recurso privado a otro anfitrión local | Primera petición con auth; tres peticiones a 127.0.0.2 sin cookies. Salida correcta/SHA idéntico, sin filtrar la cookie original. |

Las tres salidas coinciden con la fuente SHA-256 299b61f0448f467a286341412c8aac9ed31ae0101b15b7fa05892b1fcacb43b2. La prueba se ejecutó en 7,44 s desde el entorno del PC. Los primeros intentos restringidos se conservaron: el motor devolvió WinError 10013 antes de alcanzar al servidor. El arnés inicialmente no mostraba el diagnóstico del caso negativo; se amplió para distinguir ese fallo de socket de un rechazo HTTP válido. No se cuenta el intento restringido como prueba de rechazo de sesión. Servidores cerrados por el arnés; consulta posterior confirma cero procesos de motor/ejecutor asociados al fixture.

Veredicto del camino 1: sirve para la entrada Netscape hacia la versión fijada del motor, con evidencia de ámbito en estos casos HTTP locales. Propuesta para la 0.1: conservar importación y dominio/ruta originales; usar un cookie jar con selección y reglas de ámbito, evitando convertirlo en un encabezado Cookie global que pueda filtrarse en redirecciones. El mecanismo de entrega segura desde DPAPI al motor aún requiere implementación y pruebas; esta propuesta no declara aprobado escribir cookies reales en un temporal en claro.

| Parte de V5 | Estado |
| --- | --- |
| cookies.txt → yt-dlp | Comprobado aquí, con límites locales descritos. |
| Almacén DPAPI por usuario, ámbito, recuperación/fallo y UI de importación | Comprobado antes en M4-ALMACEN-SESIONES y M4-IMPORTACION-SESIONES; no repetido aquí. |
| Ventana de sesión y lectura de sus cookies | Comprobada con una página HTTPS sintética en un perfil WebView2 nuevo y el lector nativo. Falta una sesión remota autorizada y su integración. |
| Lectura desde Firefox/Chromium de prueba | Sin comprobar; requiere perfiles explícitamente creados para la prueba, nunca los reales. |
| Descifrado desde otro usuario de Windows | Sin ejecutar; no crear ni usar otra cuenta. Mantener documentada la garantía de ámbito del sistema sin presentarla como prueba cruzada realizada. |
| HTTPS/Secure, subdominios, expiración durante descarga, gallery-dl y sitios remotos | Sin comprobar en este ensayo. |

Evidencias ignoradas: v5-cookies-local.json, v5-cookies-local-cleanup.json, v5-cookies-local-build.log, v5-cookies-local-run.log y los dos logs de fallos iniciales. Datos aislados test-data/s5-cookies-local-ABqJWg. No se repitió check.ps1: solo código desechable y documentación, producto intacto. Sin cuentas, cookies reales, firmas ni publicación.

## Lectura nativa de WebView2 · 2026-11-20

Un ejecutable de ensayo abrió una ventana Tauri con una carpeta WebView2 nueva. El protocolo de prueba presentó una página sintética como HTTPS bajo `qdlpfixture.localhost`. La página escribió una cookie Secure, limitada a `/private`. No hubo peticiones a internet.

`cookies_for_url`, invocado fuera del hilo de la ventana, encontró la cookie escrita por el JavaScript de la página. La consulta para `/public` y para otro origen devolvió cero coincidencias. También quedó vacía para una URL HTTP de otro origen. El proceso salió con código cero. Los resultados guardan valores booleanos. Registros `spikes/evidence/m1-v5-webview-20261120.json` y `spikes/evidence/m1-v5-webview-fixture-20261120.log`.

El ensayo demuestra lectura de una cookie de la propia ventana y su ámbito en el lector de WebView2. Quedan el inicio de sesión remoto, Chromium con perfil de prueba separado y la entrega al motor con garantías de ámbito. La app de producción no incorpora el ejecutable de ensayo.
