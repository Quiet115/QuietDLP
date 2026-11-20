# M7 · Rendimiento del historial y la cola

## Lectura de 5.000 entradas

2026-11-19, Bogotá. Ejecuté `five_thousand_history_sized_records_load_within_the_local_budget` en la revisión usada para reconstruir el instalador M9. La prueba escribió 5.000 entradas sintéticas y las recuperó del almacén principal. Las 5.000 coincidieron. La lectura y deserialización tardaron 97,4449 ms frente al presupuesto de 500 ms de la prueba. El proceso completo terminó en 0,21 s. Evidencia `spikes/evidence/m7-storage-5000-20261119.log`.

## Cinco descargas al mismo tiempo

Ejecuté `node tools/verify-group-queue.mjs parallel` con el motor fijado y un vídeo de prueba de 52.004 bytes. El servidor de bucle invertido esperó a recibir cinco solicitudes de direcciones distintas antes de responder a cualquiera. Entre la primera y la quinta transcurrieron 210,0 ms.

La prueba terminó en 12,31 s desde el inicio del programa de ensayo hasta la reapertura del historial. Incluye la verificación de los motores, las descargas y la escritura de los cinco archivos. Cada salida coincidió con el SHA-256 de la fuente, conservó su propia identidad y reabrió como terminada. El SHA-256 de la fuente permaneció igual. Los dos intentos bajo el entorno aislado terminaron con `errNetwork` y cero solicitudes en el servidor. La ejecución en Windows sí llegó al servidor y completó el ensayo. Evidencia `spikes/evidence/parallel-queue.json` y `spikes/evidence/m7-parallel-host-20261119.log`.

Volví a ejecutar las pruebas anteriores de tres enlaces y tres elementos de una lista. Ambas guardaron las tres salidas y reabrieron el historial. `tools/check.ps1` pasó 372 pruebas Rust y 134 de interfaz y herramientas.

## Apertura de los servicios y búsqueda con 5.000 filas

La prueba `five_thousand_history_rows_reach_the_application_snapshot` abrió los servicios de QuietDLP con un almacén nuevo de 5.000 entradas. Comprobó los datos que el comando de inicio entrega a la interfaz y cotejó el archivo de cola antes y después. Los servicios abrieron en 362,763 ms. La respuesta estuvo lista a los 413,516 ms y el JSON de 2.532.870 bytes quedó serializado a los 499,336 ms. La prueba se ejecutó en segundo plano con la configuración de depuración.

Usé esa respuesta en el modelo de búsqueda de la interfaz. «video sintetico 5000» encontró solo `qa-5000`. La mediana de 21 búsquedas fue 6,183 ms y el percentil 95 fue 11,978 ms. En el modelo de desplazamiento al final, diez filas bastaron para incluir la última en un área de 528 px. Evidencias `spikes/evidence/m7-app-snapshot-5000-20261119.log` y `spikes/evidence/m7-app-history-filter-5000-20261119.json`.

En la ventana del release `3327c6b0…f9ec086`, Historial mostró 5.000 de 5.000 tareas. «video sintetico 5000» dejó una sola coincidencia. Limpiar búsqueda recuperó las 5.000. Al arrastrar la barra hasta abajo, el árbol de accesibilidad mostró nueve filas, de la 4992 a la 5000. Abrí Detalles sobre la última, comprobé el título y cerré el diálogo. El historial quedó al final de la lista. La app cerró con código cero, con el mismo SHA-256 de cola y ajustes que antes de abrirla.

Windows informó de su primer bucle de mensajes inactivo a los 72 ms en ese arranque. La medición hasta que WebView2 queda usable sigue pendiente. Queda repetir las cinco descargas con la ventana activa y medir CPU, memoria y respuesta. La muestra previa de reposo está en la ficha de instalación. [M2 · Instalación real](M2-INSTALACION-REAL.md).

## Regresión del historial, 2026-11-20

En la ventana del release `79e744bf…118326` volví a verificar el recuento de 5.000 entradas, el desplazamiento hasta abajo y Detalles de «Vídeo sintético 5000». Cerró con código cero y la copia de cola conservó el mismo SHA-256 que su fuente. Windows registró el primer bucle de mensajes inactivo a los 55,5 ms. Al consultar los descendientes de la aplicación, CIM denegó el acceso. La muestra de CPU y memoria de este release y la medición hasta una ventana usable siguen pendientes.
