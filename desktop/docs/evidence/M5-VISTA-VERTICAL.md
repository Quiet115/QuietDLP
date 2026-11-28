# M5 · Vista vertical

27 de noviembre. Pedido de Sebas: la ventana en vertical debía ser legible, presentable y sin molestias, con disposición en lista.

## Antes

En WebView2 a 768 × 824, el enlace y las opciones ocupaban 387 px en todas las secciones, las opciones se leían en un recuadro con desplazamiento propio donde cabían una y media, la barra lateral cortaba los títulos de la cola y las secciones de Ajustes se salían hacia la derecha. El mínimo de 800 px impedía usar media pantalla de un equipo de 1.536 px útiles. Captura `spikes/evidence/m5-vertical-antes-768-20261127.png`.

## Disposición

Se usa en ventanas más altas que anchas hasta 1.200 px, y en ventanas de hasta 640 px de ancho con al menos 600 de alto (`STACKED_LAYOUT_QUERY`). En apaisado se mantiene la disposición anterior.

- Orden en pantalla y con el teclado: nombre y modo, secciones, formulario de la sección, lista.
- El enlace ocupa todo el ancho; calidad o formato y tipo van a la par; las dos acciones debajo.
- Las opciones de descarga empiezan cerradas. Abiertas, cada una es una línea (nombre a la izquierda, control a la derecha) y todo se desplaza junto, dejando dos filas de la cola.
- El formulario del enlace aparece en la Cola. En las demás secciones solo mientras hay un enlace escrito o recibido.
- Los títulos usan dos líneas (una si hay barra de progreso o es un grupo). La fila sigue midiendo 88 px.
- Ajustes: secciones en columnas parejas; cada ajuste muestra nombre, explicación y control a lo ancho.
- El ancho mínimo de la ventana pasa de 800 a 480.
- En audio, el formato pasa junto al tipo de contenido también en apaisado.

## Comprobado

Compilación de desarrollo, datos sintéticos aislados, ventana real movida por Windows a 960 × 1.032 px físicos (754 × 788 útiles), a 500 px de ancho y en apaisado. Además, vistas emuladas de 480 × 800, 768 × 824, 864 × 1.500, 960 × 1.040, 800 × 560, 560 × 380 y 240 × 400, en Obsidian/español/Avanzado y Paper/inglés/Simple.

- Sin desplazamiento horizontal de la ventana en las vistas medidas.
- Ninguna fila de la cola desborda sus 88 px, con una descarga real en curso desde el bucle invertido.
- Tabulador: modo, Ajustes, secciones, enlace, limpiar, calidad, tipo, detalles, descargar, opciones. Las flechas siguen cambiando de sección en Ajustes.
- Soltar un enlace desde otra sección muestra el formulario con ese enlace (evento simulado en WebView2).
- Capturas `spikes/evidence/m5-vertical-*-20261127.png`.

Sin comprobar: Narrator, alto contraste de Windows, escalado del sistema distinto de 125 %, un monitor girado y el arrastre desde otra aplicación.

## División lateral en apaisado

28 de noviembre. A petición de Sebas, desde 960 px de ancho útil la Cola y el Historial tienen las opciones avanzadas a la derecha, con una línea vertical y desplazamiento propio. El formulario del enlace sigue arriba. En Historial, el buscador queda encima de sus resultados. Cerrar las opciones devuelve ancho a la lista. En ventanas más estrechas se apilan los controles y en orientación vertical se conserva la vista en lista.

En WebView2, la compilación `936111d5…c38943` comprobó la vista ancha a 1.536, 1.120 y 960 px, el cambio a 959 px y el modo vertical a 760 × 820. En español con Obsidian y en inglés con Paper, la lista mantuvo su posición al desplazar las opciones y la cabecera del panel quedó visible. Historial filtró 5.000 filas a una coincidencia y conservó el foco en el buscador. Se comprobó el separador con colores forzados de WebView2 y los controles ajustaron su ancho sin desbordar. Registros `spikes/evidence/m5-m6-native-final-side-20261128.log` y `spikes/evidence/m5-m6-native-final-side-paper-20261128.log`.

## Formulario solo en la Cola

28 de noviembre. Sebas pidió conservar las secciones y que la descarga no apareciera en todas. El formulario del enlace y sus opciones salen solo en la Cola, en ambas disposiciones. Un enlace soltado o recibido abre la Cola. Pasaron las pruebas de interfaz; en la ventana de desarrollo a pantalla completa, Historial, Varios enlaces y Siguiendo quedaron sin formulario. El arrastre y la entrega recibida no se repitieron en la ventana.

## Aprobación

28 de noviembre. Sebas aprobó el diseño en la compilación de desarrollo con estos cambios. Con esto queda cerrada la Puerta 3.
