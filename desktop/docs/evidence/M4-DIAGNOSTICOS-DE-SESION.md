# M4 · Cabeceras privadas fuera de los diagnósticos

2026-11-18. Corrección previa a la entrega de sesiones al motor; M4 y M8 siguen abiertos.

Fallo reproducido: sanitize_log ocultaba Cookie: y Authorization: en su escritura simple, pero conservaba sus valores cuando un diagnóstico los representaba como diccionario, por ejemplo {'Cookie': 'valor-sintetico'}, o con espacio antes de los dos puntos. Además, el consumidor de metadatos llama al filtro por línea; una continuación de Authorization en la siguiente línea podía aparecer en ProbeInfo.warnings aunque se ocultara la cabecera. No se ha observado una filtración de credenciales reales; la reproducción usa marcadores inventados y un motor falso.

Cambio: filtro de cabeceras Cookie, Set-Cookie, Authorization y Proxy-Authorization con nombres entre comillas, prefijo de representación de bytes y espacios; se descarta la línea completa. DiagnosticFilter mantiene únicamente un booleano por flujo para ocultar continuaciones que empiezan por espacio/tabulador. No conserva el texto secreto. sanitize_log usa el mismo filtro para texto completo; cada inspección del motor crea uno propio para su stderr. Se mantienen el saneado de rutas/URL, los límites de longitud, las claves de error y los avisos no privados.

Pruebas ejecutadas en orden:

- Regresión por las API públicas sanitize_log/log_entry: seis variantes de cabeceras y continuación, más conservación del aviso útil. Primero roja «credential leaked», después verde.
- Integración por probe con proceso fake-engine: cabecera de diccionario y Authorization seguida de una línea privada, metadatos válidos y aviso final normal. Con el filtro inicial sin estado falló «synthetic-folded-header»; tras conectar el filtro por flujo, verde.
- Conjunto dirigido completo: once pruebas de errores y ocho de inspección correctas, incluidos límites de salida, plazos, errores de red y metadatos grandes.

Evidencias ignoradas: m4-session-diagnostics-red.log, m4-session-diagnostics-green.log, m4-session-diagnostics-stream-red.log, m4-session-diagnostics-stream-green.log y m4-session-diagnostics-check.log. Sin dependencias nuevas, cambios en el formato de datos, cuentas ni sesiones reales. La corrección cubre estas representaciones concretas: no convierte el filtro en una garantía sobre cualquier texto arbitrario o secreto sin etiqueta. No se debe activar un volcado de cabeceras en producción para confiar luego en su saneado.

Comprobación final tools/check.ps1 -Shell completada con código cero: 326 pruebas Rust ordinarias, 33 nativas, 105 UI y 16 herramientas; formato, Clippy, sintaxis, release y PE/timestamp cero correctos. Release SHA-256 A74B2B177F6FC5C6A4025BEBA9B5FB518D21FD8E10C2CF87FC23624DBB2B286E. Persiste únicamente el aviso conocido de dependencia tauri-plugin-updater aún sin conectar. No se abrió una nueva ventana ni se regeneró el instalador fijo anterior por esta ficha. La prueba de extremo a extremo del filtro emplea fake-engine; no es una descarga remota ni un recorrido visual nuevo.
