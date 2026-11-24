# M6 · Reglas por sitio

Comprobado el 2026-11-17, 21:41 Bogotá. Preferencia portable site_rules y editor de Sitios conectados: guardar/actualizar/quitar, elegir preset y máximo 50. Una regla coincide con dominio/subdominios y la más específica prevalece sobre última calidad y modo global al abrir el siguiente enlace. No inicia descargas ni altera la selección manual del enlace ya abierto.

Adaptador Windows estricto separado del decodificador de compatibilidad Android: máximo 64 KiB, 50 entradas, tipos/formatos/altura válidos, dominios canónicos únicos. Internacionales a IDNA; rutas, consultas, credenciales y puertos no entran en el dominio guardado. Etiquetas DNS vacías o inválidas se rechazan. Foto se rechaza en este adaptador porque su motor/cola aún no están conectados; no se degrada a vídeo. El decodificador Kotlin existente conserva sus pruebas y comportamiento. Preferencia dañada se rechaza, no se convierte en lista vacía ni se corta silenciosamente. Carga fallida sigue la protección existente de datos.

Guardar una regla nueva al alcanzar 50 devuelve aviso y conserva las existentes; actualizar un dominio existente sigue permitido. Cambios nativos requieren ventana/origen autorizados y guardan atómicamente antes de actualizar memoria. Snapshot copia ajustes bajo un único bloqueo y lo libera antes de serializar reglas, evitando dos adquisiciones sobre el mismo Mutex. Prueba de servicios: fallo de backup conserva bytes y memoria; guardado/relectura/borrado correctos conservan idioma y modo global. No se ejecutó ventana ni IPC real.

Tres pruebas Rust de selección, límite, entradas dañadas, normalización internacional y preservación. Cuatro pruebas de modelo/controlador UI: límites de dominio, prioridad, doble envío bloqueado, lista solo tras confirmación, borrador/error retenidos y controles antiguos sin autoridad para guardar/quitar. Nodos sintéticos, no navegador. Editor EN/ES con ayuda, contador y errores junto al formulario; no roba foco a otro campo que el usuario esté usando al terminar el guardado. Esa intención de foco sigue pendiente de prueba real. Diez assets de producto, sin pruebas empaquetadas.

`tools/check.ps1 -Shell`: 204 Rust ordinarias núcleo/motor, 17 nativas, 53 UI y 12 herramientas; un ensayo largo ignorado por defecto, ejecutado previamente. Formato, Clippy, sintaxis, release/PE correctos. Lint app JS/CSS: cero fallos/avisos. Sin nuevas dependencias, visitas a sitios, datos reales, instalador o publicación. Quedan fotos, resto de ajustes/portabilidad integrada y QA de interfaz; ningún hito cerrado.

## Guardado, prioridad y retirada en Windows

El 24 de noviembre, guardé en Ajustes una regla de vídeo a 720p para `media.example` a partir de una URL con ruta y consulta. El almacén guardó solo el dominio. Añadí MP3 a 192 kb/s para `deep.media.example`. Al reabrir con un enlace del subdominio específico, la ventana preseleccionó su formato de audio. Otro subdominio obtuvo 720p y un dominio de nombre parecido conservó la última calidad. Las comprobaciones usaron dominios reservados de prueba y se limitaron a editar el formulario.

Quité la regla más específica y la ventana devolvió el foco al editor. Tab avanzó al selector de calidad. Los ajustes conservaron la regla de 720p, la calidad predeterminada y la última calidad. La cola y la carpeta de salidas quedaron vacías. Registro `spikes/evidence/m6-site-rules-window-20261124.json`.

La revisión del código Android confirmó que el editor admite vídeo y audio y que el acceso rápido desde la inspección excluye fotos. En Windows, esta función se configura en Ajustes. La comparación de alcance usa los modos que Android permite guardar desde su editor.

## Validación de la dirección completa

Una regresión reprodujo que la regla podía guardar un nombre de usuario que pareciera un dominio. La validación ahora usa el analizador HTTP(S) del núcleo para comprobar la dirección completa. Las cuatro pruebas de reglas confirmaron el rechazo de credenciales y esquemas ajenos, la compatibilidad con puertos y la extracción del dominio aunque la consulta incluya otra URL.

En Simple, la compilación `d65c4698…6df2` aplicó la regla MP3 a 192 kb/s como calidad Media. El formulario rechazó la dirección con credenciales ficticias y conservó la única regla original. Al cerrar, los ajustes coincidieron byte por byte y la carpeta de salidas siguió vacía. Registro `spikes/evidence/m6-site-rules-validation-window-20261124.json`.
