# M7 · Rendimiento del historial y la cola

## Lectura de 5.000 entradas

2026-11-19, Bogotá. Ejecuté `five_thousand_history_sized_records_load_within_the_local_budget` en la revisión usada para reconstruir el instalador M9. La prueba escribió 5.000 entradas sintéticas y las recuperó del almacén principal. Las 5.000 coincidieron. La lectura y deserialización tardaron 97,4449 ms frente al presupuesto de 500 ms de la prueba. El proceso completo terminó en 0,21 s. Evidencia `spikes/evidence/m7-storage-5000-20261119.log`.

## Cinco descargas al mismo tiempo

Ejecuté `node tools/verify-group-queue.mjs parallel` con el motor fijado y un vídeo de prueba de 52.004 bytes. El servidor de bucle invertido esperó a recibir cinco solicitudes de direcciones distintas antes de responder a cualquiera. Entre la primera y la quinta transcurrieron 210,0 ms.

La prueba terminó en 12,31 s desde el inicio del programa de ensayo hasta la reapertura del historial. Incluye la verificación de los motores, las descargas y la escritura de los cinco archivos. Cada salida coincidió con el SHA-256 de la fuente, conservó su propia identidad y reabrió como terminada. El SHA-256 de la fuente permaneció igual. Los dos intentos bajo el entorno aislado terminaron con `errNetwork` y cero solicitudes en el servidor. La ejecución en Windows sí llegó al servidor y completó el ensayo. Evidencia `spikes/evidence/parallel-queue.json` y `spikes/evidence/m7-parallel-host-20261119.log`.

Volví a ejecutar las pruebas anteriores de tres enlaces y tres elementos de una lista. Ambas guardaron las tres salidas y reabrieron el historial. `tools/check.ps1` pasó 372 pruebas Rust y 134 de interfaz y herramientas.

Quedan medir el arranque hasta una ventana usable, buscar y desplazarse con 5.000 filas, y repetir las cinco descargas con la ventana y WebView2 activos para medir CPU, memoria y respuesta. La muestra previa de reposo está en la ficha de instalación. [M2 · Instalación real](M2-INSTALACION-REAL.md).
