# M4 · Sesiones importadas cifradas con DPAPI

Ficha del 2026-11-18. SessionStore de Windows conserva una colección importada de cookies en sessions.json y su backup atómico, dentro de la carpeta de datos que ya utiliza la app. No decide la migración/layout pendiente de Claude. Usa exclusivamente CryptProtectData/CryptUnprotectData del usuario de Windows; no hay criptografía propia, dependencia nueva, alternativa en texto claro ni acceso a perfiles del navegador.

El contenedor versionado exterior es el de AtomicStore. Su valor contiene únicamente bytes DPAPI: tanto principal como backup y temporales se escriben después de cifrar. La lectura tipada valida descifrado, estructura y cookies antes de aceptar o promover un principal a backup. Error y formato futuro conservan los archivos; recuperación desde backup queda indicada y forma parte del aviso nativo existente. Si no existe almacén, arranca vacío sin crear un archivo de credenciales.

La API de importación recibe el contenido que un futuro selector autorizado haya leído. Sustituye la colección importada completa, como la importación Android; no modifica nada si está vacía, es inválida, excede los límites, coincide con la actual o falla el guardado. La memoria solo avanza después del commit. El parser rechaza TRUE/FALSE mal escritos, controles en campos y dominios no canónicos; antes, un indicador de seguridad desconocido se interpretaba como falso. Una regresión primero roja demuestra esa aceptación indebida.

Límites actuales del motor: archivo de importación hasta 1.000.000 de bytes y colección JSON descifrada hasta 512.000 bytes, sin truncar ni aceptar una parte. El límite del JSON se comprueba también después de descifrar. Credenciales descifradas permanecen en memoria para utilizarlas; no se promete borrado seguro de memoria. El cifrado DPAPI depende del usuario/equipo: no es un formato portable de perfil de ajustes.

La selección es solo para el backend: conserva dominio/subdominios, secure, ruta y caducidad en segundos Unix; no habilita tráfico por sí misma. La estructura pública serializable SessionInfo contiene únicamente recuento y dominios, sin nombres ni valores. Services abre el almacén antes de crear cola/motores, bloquea el arranque ante datos futuros o ilegibles y añade solo esa información al snapshot. No hay comando que entregue las cookies a la página.

Ejecutado con datos exclusivamente sintéticos:

- API ausente primero roja y después importación/reapertura con DPAPI real. Selección positiva y cinco exclusiones por dominio, subdominio, HTTP, ruta y caducidad. Inspección de todos los archivos de la carpeta de prueba: sin los nombres/valores/dominios en claro; metadata sin valores ni nombres.
- Importación vacía/malformada no reemplaza la sesión previa. Casos de booleanos inválidos, dominio con ruta y controles en nombre/valor.
- Backup bloqueado por un directorio vacío: reimportación idéntica no escribe; colección distinta falla sin avanzar memoria ni principal. Retirar obstáculo permite reemplazar/reabrir; principal, backup y temporales siguen cifrados.
- Alteración de bytes DPAPI recupera backup válido. Guardar después de recuperar no promueve el cifrado dañado. Versión futura bloquea tanto una nueva apertura como un guardado desde una instancia anterior; bytes preservados.
- Principal ilegible con/sin backup presente: cuando no hay copia utilizable, error fijo sin contenido/ruta, sin transformar en colección vacía ni escribir defaults.
- Importación de tamaño excesivo y peticiones con ámbito inválido no cambian el estado previo.
- Integración nativa primero roja: apertura/recuperación/futuro/ambos archivos dañados conserva datos y no inicia cola al bloquear.

Seis pruebas dirigidas del almacén y una nativa correctas. Logs ignorados m4-session-store-red/green.log, m4-session-invalid-red/green.log, m4-session-store-atomic.log, m4-session-store-recovery.log, m4-session-store-targeted.log y m4-session-native-red/green.log. tools/check.ps1 -Shell correcto: 309 Rust ordinarias, 26 nativas, 81 UI y 16 herramientas; formato/Clippy/sintaxis/release/manifiesto/PE timestamp cero. Log m4-session-store-check.log. Sin nueva ventana tras esta integración de arranque; la última QA real corresponde a la ficha de salida.

Pendiente: selector y comandos de importación, UI de revisión y errores/límites EN/ES, borrado explícito autorizado, cookies de WebView aislado, claves de sitio y entrega temporal segura a los motores. No se abrió una sesión, leyó un perfil/cookie real ni conectó a un sitio. No se presenta el almacén como integración de sesión completa ni como auditoría de seguridad de todos los consumidores. M3 único hito cerrado; M4 abierto.
