# V5 · Lectura de Firefox con perfil sintético aislado

2026-11-18, 23:28 Bogotá. Camino 3 de V5 parcialmente comprobado; V5/M1 siguen abiertos. No es una prueba de la ventana de sesión Tauri ni autoriza leer perfiles reales.

Preparación anterior ejecutada: perfil nuevo test-data/v5-firefox-profile-20261118, Firefox 160.0 y wrapper propio que fija --profile y --no-remote. Esos parámetros se contrastaron con la documentación oficial de Mozilla, que define selección explícita de ruta y una instancia sin reenvío de órdenes. La página local puso una sola cookie inventada HttpOnly, dominio 127.0.0.1, ruta /private y duración de una hora. El servidor observó GET /set sin cookie y GET /private/ready con auth; solo registró el nombre. No se introdujeron cuentas ni contraseñas. [Parámetros de Firefox](https://firefox-source-docs.mozilla.org/browser/CommandLineParameters.html).

El control visual de Firefox fue detenido por la herramienta: «browser URL policy enforcement is not yet supported for the current Windows browser». Se respetó la parada de acciones de interfaz. No se abrió Edge ni se manejó el navegador por otra herramienta. El servidor local quedó detenido; la ventana sintética de Firefox podría seguir abierta, no se ha cerrado por una vía alternativa.

Prueba posterior independiente, sin automatización de interfaz ni conexión de red: helper extract-offline.mjs, yt-dlp fijado 2026.10.26/SHA verificado y ManagedProcess del ejemplo Rust. --load-info-json aporta metadatos inventados completos; --simulate/--skip-download evitan pedir el vídeo. --cookies-from-browser siempre recibe una ruta absoluta explícita dentro del proyecto. Nunca se permite la búsqueda de perfiles por defecto.

Resultados ejecutados:

- Lectura directa del perfil abierto: yt-dlp informó «Extracted 0 cookies» y produjo un jar vacío, aunque la consulta SQLite de solo lectura a ese perfil mostraba una fila válida y no caducada. No se cuenta como éxito.
- Copiar solamente cookies.sqlite y consultarlo devolvió cero filas; consultar el perfil original devolvió una. Esto reprodujo la pérdida de cambios aún presentes en WAL. El código oficial de esa versión copia la base antes de leer; no se modificó código de terceros. [Lector de cookies de yt-dlp fijado](https://raw.githubusercontent.com/yt-dlp/yt-dlp/2026.10.26/yt_dlp/cookies.py).
- Una copia coherente mediante SQLite online backup, abriendo el origen solo para lectura e incluyendo WAL, se creó en un perfil de prueba aparte. El motor leyó ese perfil explícito y exportó exactamente una cookie. Dominio/ruta/nombre/valor coinciden con la cookie inventada original. No se reescribió la base de origen: SHA idéntico antes/después.
- Ejecución final 2,47 s, salida cero. El mensaje «Downloading 1 format(s)» es el texto de selección de formato de yt-dlp: con simulate no se pidió una descarga. Esta prueba verifica lectura/exportación, no recepción de cookies por un servidor.

Veredicto: Firefox sirve con límites para un perfil de prueba coherente. La lectura directa en caliente no es fiable en el caso reproducido; cero cookies no puede interpretarse como una sesión válida. El mecanismo SQLite usado aquí pertenece solo al spike Node y no es una dependencia de producto aprobada. Cierre del navegador y lectura posterior sin snapshot, HTTPS, descarga con este jar, Chromium y la entrega segura desde DPAPI siguen sin comprobar. No se propone integrar la lectura de navegadores sin resolver estos límites y el consentimiento explícito de perfil.

Evidencias ignoradas: v5-browser-server.json, v5-firefox-live-profile-zero.log, v5-firefox-offline-first-failure.log, v5-firefox-offline-run.log y v5-firefox-offline.json. La evidencia final registra rutas de fixtures y nombres de cookie, sin valores. Los jars en claro son exclusivamente sintéticos, dentro de test-data. Sin dependencias nuevas ni cambios de producto por este spike.
