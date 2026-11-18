# M5 · Separación de etiquetas en la barra de descarga

Comprobado el 2026-11-18, 14:45 Bogotá. Sebas señaló en su captura que Quality y Media type estaban pegados a los selectores. La ventana real confirmó el problema: la etiqueta era un contenedor inline sin separación respecto al control.

app/ui/css/app.css convierte las etiquetas de inputbar en columnas flex con 6 px entre texto y campo. La barra alinea los elementos al extremo inferior, de modo que los botones comparten la línea de los controles. Conserva selectores nativos, etiquetas asociadas, flex-wrap y anchos mínimos existentes; no cambia opciones, textos, paletas ni comportamiento de descarga.

Se comprobó la aplicación release real tras reconstruir: en español Enlace multimedia, Calidad y Tipo de contenido aparecen encima de sus campos, con separación y sin la colisión original. Se usaron datos aislados y se conservó historial, archivo y preferencia de idioma después del reinicio. Detalle del recorrido en M1-M2-VENTANA-REAL.md.

Validación ejecutada: 78 pruebas UI, sintaxis incluida por importación del conjunto; lint visual estático 0 fallos/0 avisos; cargo build --offline --locked --release -p quietdlp-desktop y tools/inspect-exe.mjs correctos. No se añadieron pruebas que repitan declaraciones CSS. Última suite completa anterior: 273 Rust ordinarias/20 nativas/78 UI/16 herramientas; no se presenta como repetida en esta ficha CSS. Persistió el aviso conocido de dependencia de actualizador aún sin integración, sin error de compilación.

Evidencias ignoradas gui-toolbar-ui-tests.log, gui-toolbar-lint.log, gui-toolbar-build.log y gui-toolbar-pe.json. No se ejecutó inspector de navegador sobre un sitio web: la inspección visual fue sobre WebView2 en la aplicación de escritorio mediante Computer Use. Tampoco se da por comprobado tamaño mínimo ni escala 200 %: el intento de redimensionar no modificó el ancho observado. M5 sigue abierto; la separación pedida está corregida en el ancho real revisado. Instalador anterior, sin publicar.
