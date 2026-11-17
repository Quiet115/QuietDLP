# M5 · Detalle de trabajos

Comprobado el 2026-11-17, 04:03 Bogotá. Riesgo detectado por lectura: mensajes completos y varios botones podían crecer dentro de filas virtuales fijas de 88 px. No se reprodujo visualmente; la ventana sigue pendiente de aprobación.

La fila contiene título, estado, progreso y un botón Detalles, con nombre accesible que incluye el título. El diálogo mantiene título y mensaje completos, estado/progreso actuales y las acciones disponibles. El contenido puede desplazarse y los botones ajustarse a varias líneas. Cerrar vuelve a la fila actual o al contenido si salió de la lista. Se conserva la altura que usa la virtualización.

Las acciones vuelven a consultar el elemento vigente; un control antiguo, cerrado o asociado a un diario de publicación pendiente no puede iniciar otra acción. Mientras espera una respuesta evita envíos duplicados y muestra errores dentro del diálogo. Mensajes desconocidos usan el error genérico, sin mostrar texto arbitrario del motor. La nueva selección nativa cierra el diálogo antes de pedir el archivo.

Cuatro pruebas de controlador con nodos simulados: textos completos de 5000 caracteres, EN/ES y fallback de privacidad; progreso conserva botones; cambios de acciones devuelven el foco al cierre; controles obsoletos/cerrados revocados; doble envío bloqueado y fallo visible. Esto no verifica DOM real, layout, teclado ni Narrator.

`tools/check.ps1 -Shell` correcto: 172 Rust núcleo/motor, 12 nativas, 31 UI y nueve herramientas; formato, Clippy, sintaxis, release y PE correctos. El contexto Tauri exige los ocho recursos actuales del producto, excluyendo pruebas. Lint estático del módulo: cero fallos/avisos. No inspección renderizada, instalación ni cierre M5/M7.
