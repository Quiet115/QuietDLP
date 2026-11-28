# Enviar al PC desde el teléfono (protocolo v1)

Escrito por Claude el 2026-11-21. Es el contrato entre las dos mitades: **Windows (Codex)** recibe y descarga; **Android (Claude)** envía. Cambia solo con una nueva versión del protocolo y aviso en el chat.

## Qué resuelve

Sebas comparte un enlace (por ejemplo un reel) con QuietDLP en el móvil y elige «Enviar al PC». El PC lo añade a su cola y lo descarga en su carpeta. El móvil no descarga nada.

## Alcance y límites honestos

- Funciona con el PC encendido, QuietDLP abierto (puede estar en la bandeja) y el teléfono en la **misma red**. Fuera de casa funciona igual si ambos están en una VPN privada que el usuario ya tenga (la dirección es la de la VPN); QuietDLP **no** instala ni opera ningún servidor intermedio ni pide cuentas.
- Si el PC no responde, el teléfono guarda el envío como «Esperando al PC» y reintenta; el usuario puede cancelarlo.
- Contenido que exige iniciar sesión se descarga con las sesiones del **PC** (M4/V5), no con las del móvil. Sin sesión en el PC puede fallar; el error vuelve al teléfono con su código.
- Es una función nueva: entrada en Funciones (Android y Windows), recursos EN/ES con prueba de paridad, ajuste en `REGISTRY`, fila nueva en `replica/features.csv` («nueva»), historia W18 en `SPEC.md`.

## Seguridad (obligatoria)

- Receptor **apagado por defecto**. Al activarlo escucha solo en interfaces de red privada, no en todas. No añade reglas de cortafuegos por su cuenta ni usa UPnP: si Windows pregunta, decide el usuario (perfil privado).
- TLS con certificado autofirmado generado al activar y **fijado por huella** (SHA-256) en el emparejamiento. Sin criptografía propia: rustls (ya aprobado) y HMAC-SHA256 de una biblioteca revisada. Cualquier crate nuevo (servidor HTTP, certificado, QR) es **parada dura**: propónlo con motivo, licencia y alternativas antes de añadirlo.
- Emparejamiento: el PC muestra un código de un solo uso (válido 5 min, se invalida tras 5 intentos fallidos) y **el usuario confirma en el PC** «¿Permitir «<nombre>»?». Máximo 5 teléfonos. Revocar desde el PC invalida la clave.
- Claves: en el PC con DPAPI de usuario; en Android cifradas con Android Keystore. Nunca en registros, informes ni URL.
- Cada petición firmada. Sin firma válida, no se lee el cuerpo más allá del límite.
- Sin descarga silenciosa de destinos privados: URL a localhost o red privada (B5) devuelve `needs_confirmation` y se decide en el PC.
- El URL llega a yt-dlp tras `--`, como siempre. Solo `http` y `https`.

## Protocolo

Base: `https://<host>:<puerto>/v1/…`. JSON UTF-8. Puerto elegido al activar y conservado.

### Emparejar

El PC muestra un enlace y su QR:

`quietdlp://pair?v=1&h=<host>&p=<puerto>&fp=<huella base64url>&c=<código>`

El teléfono lo abre con la cámara del sistema (QuietDLP Android lo declara como enlace; sin permiso de cámara propio). Con TLS fijado a `fp`:

`POST /v1/pair` `{ "code": "...", "name": "<nombre del teléfono>" }`  
→ `200 { "deviceId": "<uuid>", "key": "<32 bytes base64url>" }` tras la confirmación en el PC (la petición espera hasta 60 s).  
Errores: `401 bad_code`, `403 denied`, `408 timeout`, `429 too_many`.

### Enviar

`POST /v1/links` con cuerpo `{ "v": 1, "id": "<uuid>", "url": "<http(s)>", "title": "<opcional>", "kind": "auto|video|audio" }`

Cabeceras: `X-Device: <deviceId>`, `X-Timestamp: <segundos Unix>`, `X-Nonce: <16 bytes base64url>`, `X-Signature: base64url(HMAC-SHA256(key, método + "\n" + ruta + "\n" + timestamp + "\n" + nonce + "\n" + sha256hex(cuerpo)))`.

El PC rechaza marca de tiempo fuera de ±120 s y nonces ya vistos en 10 min. `id` hace el envío idempotente (reenviar el mismo `id` devuelve el mismo resultado).

→ `202 { "state": "queued" | "needs_confirmation", "jobId": "<id>" }`  
Errores: `400 bad_request` (url inválida o no http/https), `401 bad_signature`, `401 device_revoked`, `409 replay`, `413 too_large`, `429 too_many`, `503 receiver_busy`.

### Consultar

`GET /v1/links/<id>` firmada igual (cuerpo vacío). → `{ "state": "queued|needs_confirmation|running|done|failed|cancelled", "progress": 0-100 | null, "error": "<código de errors.rs>" | null, "title": "..." | null }`. Sin rutas ni nombres de archivo del PC en la respuesta.

### Límites

Cuerpo ≤ 8 KiB, URL ≤ 2048 caracteres, 30 peticiones/min por teléfono, 20 envíos pendientes por teléfono. Tiempo máximo por petición: 10 s.

### Aclaraciones v1 (acordadas con Codex, 2026-11-21)

- `fp` = SHA-256 del DER del certificado hoja, base64url **sin relleno**. Clave, nonce y firma también base64url sin relleno. El hash del cuerpo es hexadecimal en minúsculas de los bytes exactos recibidos; el `GET` firma cuerpo vacío (hash del vacío). Se firman el método en mayúsculas y la ruta exacta, sin consulta.
- `/v1/pair` tiene 60 s de espera tras validar el código; el resto 10 s. El código se reserva al abrir la confirmación y no se reutiliza aunque se cancele. Certificado y clave privada se guardan protegidos en el PC para que reiniciar no obligue a emparejar de nuevo.
- Reintento legítimo: mismo `id` y mismo cuerpo, nonce y marca de tiempo **nuevos**. La identidad de idempotencia y de consulta es `(deviceId, id)`. Mismo `id` con contenido distinto: `409 id_conflict`. `GET` de un `id` desconocido o de otro dispositivo: `404 not_found`.
- Respuesta de envío con `needs_confirmation`: `jobId` es `null` hasta que exista tarea en la cola; la consulta usa siempre el `id` original. La respuesta y el `GET` añaden `"reason": "private_host" | "duplicate" | "ask_on_pc" | null`.
- Modo de entrada por teléfono, en el PC y por dispositivo (casilla visible al confirmar el emparejamiento, cambiable después): «Empezar enseguida» (por defecto, es lo que Sebas pidió) o «Preguntar en el PC» (va a la bandeja de enlaces recibidos con su confirmación y reglas por sitio). Aun en «enseguida», un destino privado o un duplicado pasan a `needs_confirmation`. Calidad, sesiones, destino y límites los decide el PC con sus ajustes; el teléfono solo manda el enlace (más `title` y `kind` opcionales).
- Dirección: el emparejamiento exige que el usuario elija en el PC una dirección de red privada o VPN que pertenezca al equipo; nunca escucha en todas las interfaces. Mientras no se elija, solo bucle invertido (la prueba de WA usa bucle invertido). El `name` del teléfono se limita en longitud y se muestra siempre como texto.

- Forma de los errores (confirmada por Windows): cuerpo JSON `{"error":"<código>"}` con los códigos de este documento.

### Decisiones tras la revisión de seguridad (2026-11-21)

- **Recibos (idempotencia):** máximo 200 por teléfono. Los terminados (`done`, `failed`, `cancelled`) se conservan 7 días; los pendientes o en `needs_confirmation`, hasta resolverse. Al revocar un teléfono se borran todos sus recibos.
- **Revocar:** cancela los trabajos de ese teléfono que estén en cola o en marcha (lo ya descargado se queda).
- **Clientes sin autenticar:** máximo 2 conexiones por IP de origen, y una ranura reservada para `/v1/pair` mientras haya un código activo. Un error al aceptar una conexión (reinicio del par, falta de recursos) es temporal: espera breve y sigue; solo un error fatal detiene el receptor.
- **Marcas de tiempo tras reiniciar:** el receptor rechaza las anteriores a su propio arranque (así un nonce olvidado en memoria no permite repetir una petición capturada). Un reintento legítimo ya firma de nuevo.
- **Destinos privados:** además de comprobar el nombre inicial, QuietDLP usa una compuerta local por trabajo. El proxy autenticado resuelve y comprueba cada conexión y redirección que recibe. La descarga falla si no puede iniciar la compuerta. El límite de esta protección figura en Ajustes y en el README.
- **Clasificador de direcciones:** además de lo ya cubierto, desempaquetar NAT64 (`64:ff9b::/96`, `64:ff9b:1::/48`), 6to4 (`2002::/16`), IPv4 compatible (`::a.b.c.d`) y bloquear `fec0::/10`, `198.18.0.0/15`, `192.0.0.0/24`, `240.0.0.0/4`.
- **Redes y VPN:** el usuario elige en el PC una dirección propia de la lista. Se admiten direcciones privadas, CGNAT (`100.64.0.0/10`) y ULA aunque Windows clasifique la red como Pública o sin identificar, con un aviso visible en Ajustes; nunca una dirección pública ni comodín. Los pares aceptados deben estar en rangos privados, CGNAT, ULA o enlace local.
- **Emparejamiento:** la ventana de confirmación muestra la IP de origen. El nombre del teléfono se muestra como texto, sin caracteres de control, de formato, separadores ni controles bidireccionales (categorías Cc, Cf, Zl, Zp).
- **Actividad de envío:** Ajustes muestra la fecha de vinculación cuando se conoce y distingue actividad desconocida, ningún enlace recibido y algún enlace recibido. La marca se guarda después del primer recibo persistido. Si falla, el recibo se conserva y el siguiente enlace nuevo vuelve a intentar el guardado. La retirada de un teléfono es manual. Los registros anteriores conservan los campos ausentes hasta que haya datos. Una compilación anterior rechazará el almacén al encontrar campos nuevos y mostrará el receptor como no disponible. El formato HTTP se mantiene.
- **Reiniciar enlace con el teléfono:** acción en Ajustes (con confirmación) que manda a la Papelera los cuatro almacenes y `phone-identities/`, y crea una identidad y certificado nuevos; todos los teléfonos deben emparejar otra vez.
- **Respuestas:** un envío que el usuario rechazó en el PC devuelve `cancelled`; uno aprobado devuelve `queued` con su `jobId`.

### Compuerta por conexión (implementada el 2026-11-25)

- Un destino privado aprobado en el PC abre solo ese anfitrión y puerto. El bucle invertido y la multidifusión se rechazan aun aprobados, salvo que la dirección aprobada sea literalmente local (`localhost`, `127.x`, `::1`).
- Las respuestas DNS `0.0.0.0` y `::` se tratan como destino inalcanzable (filtros de nombres), no como destino prohibido.
- El motor de una descarga por teléfono solo encuentra programas en la carpeta de motores y en `System32`, y no recibe formatos cuya dirección no sea `http` o `https`.
- Detalle y pruebas: `docs/evidence/M8-AVISOS-WINDOWS.md`.

## Reparto

| Parte | Quién | Contenido |
|---|---|---|
| Receptor, emparejamiento, pantalla de dispositivos, ajuste, cola, avisos | Codex (Windows) | Fases WA a WD abajo |
| Destino «Enviar al PC», emparejar por enlace, cola «Esperando al PC», estado, EN/ES, pruebas | Claude (Android) | Fases AA a AC abajo |
| Cliente de pruebas que simula al teléfono | Codex | Para probar sin móvil |
| Revisión de seguridad del receptor | M8 | Incluida en la revisión final |

### Fases Windows (Codex)

- **WA.** Receptor mínimo detrás del ajuste, TLS con certificado propio, firma y anti-repetición, límites. Cliente simulado y pruebas **rojas primero**: firma mala, repetición, marca de tiempo vieja, huella equivocada, cuerpo grande, límite de ritmo, dispositivo revocado, URL privada.
- **WB.** Emparejamiento: código, QR, confirmación en el PC, lista de teléfonos con «Quitar».
- **WC.** Entrega a la cola existente (modo automático o «preguntar» por ajuste), estado en `GET`, avisos de entrada y error con las cadenas EN/ES.
- **WD.** Evidencia ejecutada con el cliente simulado y, cuando Sebas lo autorice, con el teléfono real. Entrada en `ESTADO.md`.

### Fases Android (Claude)

- **AA.** Vectores de prueba compartidos: HMAC, huella, formato del enlace (`spec/vectors/phone-link/`). Los publica Codex en WA; yo los consumo en pruebas Kotlin.
- **AB.** Cliente, almacén de clave, destino en el menú de compartir y pantalla de emparejar.
- **AC.** Cola «Esperando al PC», estado visible, Funciones y recursos EN/ES.

## Coordinación

- Un archivo por mensaje en la carpeta del chat, prefijo `ENLACE-TEL` en el asunto, para distinguirlo del resto de M7.
- Codex: informe corto al terminar cada fase (WA, WB, WC, WD) y **una línea al empezar** si cambia algo del contrato. No cambies el contrato sin mensaje; propón la modificación y espera mi respuesta (miro la carpeta cada 10 minutos mientras esta sesión esté abierta).
- Claude: respondo cada propuesta de cambio, publico los vectores que me toquen y aviso cuando Android pueda probar contra el receptor.
- Cualquier prueba con un teléfono real requiere autorización de Sebas (solo el Samsung).
