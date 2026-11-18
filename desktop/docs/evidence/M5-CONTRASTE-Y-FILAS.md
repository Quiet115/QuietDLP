# M5 · Contraste del botón principal y acciones en anchura reducida

Comprobado el 2026-11-18, 00:48 Bogotá. Revisión estática encontró dos problemas del adaptador visual: todos los botones principales usaban texto #111 con independencia del acento, y la regla de hasta 850 px ocultaba .row .actions. Tras trasladar las acciones de trabajo al diálogo de detalles, esa regla ocultaba el único control que permite abrirlas.

Se define onAccent por paleta, con blanco en Paper/Sky y negro en las cuatro oscuras, coherente con la selección de máximo contraste del núcleo. El tema lo aplica mediante --on-accent; las reglas de colores forzados siguen usando ButtonText/ButtonFace. No cambian los colores de marca ni los textos EN/ES.

Verificación numérica de los RGB declarados, con la fórmula de luminancia relativa: Paper pasa de 3,6296:1 a 5,2025:1; Sky de 3,4275:1 a 5,5094:1. Las seis superan 4,5:1 para el texto del botón. El núcleo ya comprueba por separado 7:1 en texto de fondo/superficie de los presets. Esto no certifica todos los estados ni implica 7:1 en los botones. Se cotejó el CSS anterior directamente desde HEAD para acreditar el valor previo; evidencia primary-contrast-compact.json.

La fila conserva sus 88 px, la columna de detalles permanece visible también en la regla estrecha y las columnas de contenido usan minmax(0,1fr)/min-width:0 para permitir truncar el título sin empujar el botón fuera. No se incorporan acciones ocultas nuevas ni se cambia la virtualización. La posibilidad real de operar con teclado/escala/lector aún requiere ventana; no se deduce de la revisión de reglas.

Las cuatro guías visuales solicitadas se aplicaron conservando Segoe UI, paletas Quiet, controles nativos y el modo de aplicación operativa. Lint app de tres fuentes: cero fallos/avisos. Verificación estática y matemática, sin capturas o inspector de navegador; el recorrido nativo sigue aplazado por el bloqueo de autorización ya comunicado.

`tools/check.ps1 -Shell`: 213 Rust ordinarias núcleo/motor, 19 nativas, 69 UI y 12 herramientas correctas; formato, Clippy, sintaxis y release/PE correctos. Sin nueva dependencia ni prueba que solo copie estas reglas CSS; se mantienen las pruebas de color del núcleo y las de la fila/modelo existentes. Evidencia contrast-compact-check.log. Instalador 00:30 anterior a esta corrección y a la de duplicados activos. Todos los hitos siguen abiertos.
