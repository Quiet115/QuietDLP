# M4 · Transporte HTTPS acotado

2026-11-19. Rama `codex/desktop`. Es un adaptador previo a la integración del gestor de motores/actualizaciones; no acredita actualización real, descarga remota ni cierre de M1/M4.

## Decisión y alcance

Claude aprobó el 18 a las 23:40 `rustls =0.23.46`, ring por cliente y el verificador de plataforma ya fijado. Se añaden dependencias directas Windows a reqwest 0.13.5, rustls 0.23.46 y rustls-platform-verifier 0.7.1, sin paquetes nuevos: Cargo.lock mantiene 516 paquetes, comparación en `spikes/evidence/m4-https-lock-comparison.json` y árboles antes/después en esa carpeta. Los tres archivos publicados locales se cotejaron independientemente con sus checksum del lock; hashes y expresiones de licencia en LICENCIAS.md. No se afirma una consulta remota nueva de sus checksum.

El cliente configura ring y la confianza Windows por instancia, sin instalar proveedor global ni raíces. Solo admite HTTPS sin credenciales, fragmentos, espacios exteriores ni controles. Sigue como máximo cinco redirecciones HTTPS válidas, acota conexión a 10 s y petición a 120 s, y exige un límite de respuesta entre 1 byte y 512 MiB. Tanto Content-Length como el cuerpo por fragmentos respetan el límite. Errores públicos son claves fijas sin URL ni cabeceras. No hay almacén de cookies. `fetch_verified` valida el SHA-256 antes de devolver bytes; no instala, ejecuta ni escribe los bytes obtenidos.

La futura integración debe añadir confirmación de destinos privados/locales según B5 de Claude, fuente autorizada de metadatos y diario/propiedad de versiones. Este adaptador todavía no se expone en IPC/UI ni sustituye la actualización de la aplicación.

## Pruebas y límites

- Tres pruebas ordinarias del módulo: proveedor global intacto; política de redirecciones; certificado no confiable o malformado y nombre incorrecto rechazados por el verificador real. Una integración pública prueba rechazo de entradas/límites/SHA inválidos antes de red.
- Dos pruebas explícitas con servidor TLS de bucle local: respuesta válida, exceso declarado y por chunks, cuerpo cortado, estado 404, timeout, SHA válido/incorrecto, servidor no confiable sin petición HTTP, degradación a HTTP, límite de saltos y ausencia de cookies tras Set-Cookie. La confianza extra está solo en el cliente de prueba en memoria; nunca en Windows.
- Certificado DER y clave PKCS#8 en `spec/vectors/tls-synthetic-*` son datos públicos generados exclusivamente para este servidor de prueba, no secretos ni claves de firma. SAN localhost, validez 2026-11-19 a 2036-11-16; no se usan fuera de `cfg(test)`.
- Los intentos restringidos fallaron con socket 10013. Los primeros intentos en PC fallaron por el servidor sintético: los sockets aceptados heredaban modo no bloqueante en Windows. Se corrigió configurándolos como bloqueantes y cerrando TLS ordenadamente. Logs originales conservados; no se debilitó la validación TLS.
- Ejecución explícita final del binario de pruebas recién compilado: dos pruebas correctas, `m4-https-tls-host-final.log`, incluida la ampliación de cinco saltos permitidos. No se recompiló ni alteró ese binario mientras se ejecutaba.

La primera comprobación completa detectó una carrera de una prueba anterior de procesos: al exceder stderr su presupuesto, stdout podía haber enviado legítimamente END antes de que se cancelara el hijo. Se separaron los canales en esa prueba: exige InvalidData y ausencia de la línea excesiva en ambos, y solo permite END por stdout en el caso de exceso de stderr. No se cambió el comportamiento de producción para esconder el fallo. Logs de los intentos previos y diagnóstico sintético conservados en spikes/evidence.

Avisos regenerados sin descargas: 274 archivos de paquetes Windows verificados, 199 textos únicos, cero textos ausentes. El inventario global sigue distinguiendo 165 manifiestos no disponibles de otras plataformas; no equivale a revisión legal completa ni cubre todos los motores externos.

Validación final: `tools/check.ps1 -Shell` completo correcto, log `m4-https-check-reconciled.log`: 334 pruebas Rust ordinarias, 36 nativas, 105 UI y 19 de herramientas, formato, Clippy y release/inspección PE con timestamp cero. Se mantiene el aviso conocido del plugin updater aún sin integrar. Las dos pruebas TLS explícitas y la prueba NTFS de raíces pasaron además por separado. Release SHA-256 `76169ae1a934087ce70f5d4dcc270867f8856ed616b7c4cf05e8d152b3193e16`. Sin GUI, instalador nuevo, acceso a perfiles reales, firma ni publicación; M3 sigue siendo el único hito cerrado (1 de 9).
