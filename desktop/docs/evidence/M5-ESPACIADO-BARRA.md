# M5 · Separación de etiquetas en la barra de descarga

Comprobado el 2026-11-18, 14:45 Bogotá. Sebas señaló en su captura que Quality y Media type estaban pegados a los selectores. La ventana real confirmó el problema: la etiqueta era un contenedor inline sin separación respecto al control.

app/ui/css/app.css convierte las etiquetas de inputbar en columnas flex con 6 px entre texto y campo. La barra alinea los elementos al extremo inferior, de modo que los botones comparten la línea de los controles. Conserva selectores nativos, etiquetas asociadas, flex-wrap y anchos mínimos existentes; no cambia opciones, textos, paletas ni comportamiento de descarga.

Se comprobó la aplicación release real tras reconstruir: en español Enlace multimedia, Calidad y Tipo de contenido aparecen encima de sus campos, con separación y sin la colisión original. Se usaron datos aislados y se conservó historial, archivo y preferencia de idioma después del reinicio. Detalle del recorrido en M1-M2-VENTANA-REAL.md.

Validación ejecutada: 78 pruebas UI, sintaxis incluida por importación del conjunto; lint visual estático 0 fallos/0 avisos; cargo build --offline --locked --release -p quietdlp-desktop y tools/inspect-exe.mjs correctos. No se añadieron pruebas que repitan declaraciones CSS. Última suite completa anterior: 273 Rust ordinarias/20 nativas/78 UI/16 herramientas; no se presenta como repetida en esta ficha CSS. Persistió el aviso conocido de dependencia de actualizador aún sin integración, sin error de compilación.

Evidencias ignoradas gui-toolbar-ui-tests.log, gui-toolbar-lint.log, gui-toolbar-build.log y gui-toolbar-pe.json. No se ejecutó inspector de navegador sobre un sitio web: la inspección visual fue sobre WebView2 en la aplicación de escritorio mediante Computer Use. Tampoco se da por comprobado tamaño mínimo ni escala 200 %: el intento de redimensionar no modificó el ancho observado. M5 sigue abierto; la separación pedida está corregida en el ancho real revisado. Instalador anterior, sin publicar.

## Enlaces recibidos al 100 % y al 200 %

21 de noviembre de 2026. El contador de enlaces recibidos aparecía pegado al borde y su botón ocupaba otra línea incluso cuando había espacio. Ahora el contador y el botón comparten el margen de la barra y se reubican si necesitan más espacio. La tira forma parte de la zona desplazable al ampliar.

En Windows, inicié un perfil aislado con dos enlaces sintéticos. Al 100 % se vieron las etiquetas, el contador y el botón separados. Al 200 % desplacé el formulario hasta el contador. Al retirar el primer enlace, el segundo apareció en el campo, el contador bajó a uno y el foco volvió al campo. Ctrl+0 restableció la vista. Pasaron 45 pruebas de interfaz, compilación e inspección PE del ejecutable `2ca446c6…dc14c28`. Registros `spikes/evidence/m5-incoming-ui-20261121.log`, `spikes/evidence/m5-incoming-release-20261121.log` y `spikes/evidence/m5-incoming-pe-20261121.json`.

## Separación entre opciones y cola

El 22 de noviembre añadí una línea de 2 px entre los controles de descarga y el área de navegación y cola. La línea pertenece al área inferior y se mantiene fija al desplazar los controles. El panel abierto tiene un fondo propio y un margen interior al final. Con colores forzados, la línea usa `CanvasText`.

El navegador cargó el CSS y la interfaz reales con datos de prueba y un IPC simulado. El panel se desplazó 80 px y la línea mantuvo su posición en los cuatro recorridos. Se comprobó tema oscuro con 1.374 px de ancho efectivo, tema claro y contraste forzado con 678 px, y el selector SRT tras simular una inspección. La línea obtuvo entre 3,14:1 y 4,36:1 frente a los fondos contiguos en los dos temas normales. El recorrido estrecho conservó 160 px de alto para navegación y cola y no produjo desplazamiento horizontal de la página. Registros `spikes/evidence/m5-download-divider-20261122.log` y `spikes/evidence/m5-divider-{dark,light,forced}-20261122.png`.

El 23 de noviembre abrí la compilación de Windows en un perfil aislado con una descarga SRT. Al desplazar las opciones en WebView2, la línea separó la parte inferior en ambas posiciones. Historial mostró el vídeo y Detalles indicó «Subtítulos solicitados: es, en · SRT». Escape cerró Detalles y Alt+F4 cerró la aplicación con código cero. Coincidieron las huellas de la cola, los ajustes y los cuatro archivos del ensayo. Registro `spikes/evidence/m5-srt-divider-native-20261123.json`.

Repetí el recorrido en Avanzado con un factor de escala 2 aplicado solo al proceso WebView2 de prueba. El formulario distribuyó el enlace, la calidad y el tipo en dos filas. La línea permaneció fija al desplazar las opciones. Historial abrió los detalles del vídeo y mostró su título completo en dos líneas. Escape devolvió el foco al botón que abrió el diálogo. La cola conservó tres trabajos y las dos salidas conservaron sus huellas. Este ensayo deja pendiente la prueba con el escalado global del escritorio. Registro `spikes/evidence/m5-webview-scale-200-20261123.json`. [Opciones de ensayo de WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/webview-features-flags).

24 de noviembre. Forcé los colores de alto contraste solo en WebView2 al abrir la copia de ensayo. La línea quedó fija mientras se desplazaban las opciones. Historial conservó sus tres filas, y Detalles mostró el aviso de audio sobre el fondo del sistema. Escape cerró el diálogo y devolvió el foco visible a su botón. La cola y los ajustes conservaron sus huellas. Queda repetir con el tema de contraste configurado en Windows. Registro `spikes/evidence/m5-webview-native-contrast-20261124.json`. [Opción de contraste del motor](https://chromium.googlesource.com/chromium/src/%2B/master/ui/base/ui_base_switches.h).

### Foco y desplazamiento al recibir otro enlace

Con el DOM real y el puente de Tauri simulado, un evento de enlaces entrantes hacía perder el foco del encabezado y devolvía las opciones al principio. También podía reabrirlas si el usuario acababa de cerrarlas. Al reconstruir la vista, QuietDLP conserva ahora el estado de la sección, el foco del encabezado y el desplazamiento dentro de la misma página. En las pruebas de 1.392 × 982 y 696 × 490, se conservaron los 75 px ya desplazados. Cerrar la sección siguió surtiendo efecto después del evento y al volver desde Historial. Registros `spikes/evidence/m5-options-continuity-red-20261123.log` y `spikes/evidence/m5-options-continuity-20261123.log`.

## Arrastrar un enlace al campo

El 22 de noviembre habilité el manejo de arrastre de WebView2 en la ventana. El campo acepta una sola URL HTTP o HTTPS, conserva los parámetros codificados y devuelve el foco al campo. Los archivos y las entradas que no forman un enlace válido dejan intacto el enlace presente. Un aviso en el idioma activo informa al usuario. La entrega por sí sola deja la cola tal como estaba.

En una ventana de Windows, un control de ensayo entregó dos eventos DOM de WebView2. El evento válido conservó literalmente `?name=A%2FB&start=15` y dejó el foco en Enlace multimedia. El segundo evento conservó ese valor y la ventana mostró «Suelta un solo enlace web cada vez». La cola siguió vacía y el proceso cerró con código cero. Los intentos de automatizar el gesto físico no produjeron un evento de entrega. Sigue pendiente arrastrar desde otra aplicación. El código del control de ensayo vive fuera del producto.

Pasaron 49 pruebas del modelo y 668 comprobaciones generales. Registros `spikes/evidence/m5-native-drop-dom-result-20261122.json`, `spikes/evidence/m5-drop-green-20261122.log` y `spikes/evidence/quietdlp-m5-drop-m8-proxy-env-20261122.log`.

5 de diciembre. En la interfaz renderizada en Edge, soltar un enlace con una confirmación abierta cambiaba de pantalla. La corrección mantiene la confirmación, el foco y la pantalla. Al cerrar el diálogo se vuelve a admitir un enlace completo y la navegación regresa a Cola sin iniciar descargas. La prueba automática usó un evento de arrastre y la URL reservada de ensayo. Queda el arrastre entre aplicaciones en Windows. Registros `spikes/evidence/m5-drop-dialog-red-20261205.log` y `m5-drop-dialog-green-20261205.log`.

## Formulario, opciones y cola

27 de noviembre. «Limpiar este enlace» se agrupó con el campo. «Leer detalles del contenido» y «Descargar» pasan juntos a otra línea cuando falta ancho. Las opciones tienen margen propio, un encabezado fijo al desplazarse y una línea fina que separa el área de trabajo. La cola ganó 62 px de alto en la vista de 1.120 × 720 con las opciones abiertas.

En WebView2 con datos aislados, el ejecutable `d27c0c03…e2ba14` mantuvo la línea tras desplazar los controles 64 px. Pasaron las vistas de 1.120 × 720, 800 × 560, ancho equivalente a una ampliación del 200 % y colores forzados. El selector presentó «Mejor disponible» completo y el encabezado quedó visible en las cuatro. Se comprobó también Paper en inglés. Según los colores calculados por WebView2, la línea obtuvo entre 3,33:1 y 4,64:1 con los fondos contiguos de Paper y Obsidian. La ampliación y los colores forzados se aplicaron a la vista de ensayo.

En esa compilación, Tab llegó a Enlace multimedia, Espacio activó Avanzado y Escape devolvió el foco al campo al cancelar el acceso local. El motor completó dos descargas sintéticas, una en cada modo, con el SHA-256 del original. La vista filtró 5.000 filas y mostró la única coincidencia buscada. Registros `spikes/evidence/m5-layout-final-20261127.log`, `spikes/evidence/m5-layout-final-paper-20261127.log` y `spikes/evidence/m5-native-final-two-modes-20261127.log`.
