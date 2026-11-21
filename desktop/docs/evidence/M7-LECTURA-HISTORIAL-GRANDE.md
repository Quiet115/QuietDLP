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

## Consumo con el historial cargado · 2026-11-20

En el release `91046b3e…c46393e` abrí la ventana inicial de Cola con el almacén aislado de 5.000 entradas y sin descargas activas. Medí QuietDLP y sus seis procesos descendientes de WebView2. Las dos muestras conservaron los mismos procesos entre mediciones.

La primera medición comenzó tras esperar tres segundos desde el primer bucle de mensajes inactivo. Durante los 6,09 s siguientes, el conjunto usó el 19,74 % de un núcleo lógico. La segunda comenzó tras 24 segundos de espera y midió el 1,35 % de un núcleo lógico durante 8,09 s. Al final de la segunda muestra, los siete procesos sumaban 214,10 MiB de memoria privada y 441,66 MiB de conjunto de trabajo. Este último total puede contar páginas compartidas más de una vez. La primera ejecución marcó 85,4 ms hasta el primer bucle de mensajes inactivo, una medida del arranque nativo. Queda medir cuándo se puede interactuar con la ventana.

Las dos ejecuciones cerraron con código cero. La cola y los ajustes conservaron sus SHA-256. Los siete procesos de la segunda muestra habían terminado al verificar. Registros `spikes/evidence/m7-idle-history-processes-20261120.json` y `spikes/evidence/m7-idle-history-steady-20261120.json`. Queda medir CPU y memoria con cinco descargas activas y repetir en un entorno limpio.

## Consumo con cinco transferencias en la ventana

20 de noviembre de 2026. Al reanudar el grupo, medí 5,33 s con cinco transferencias de un servidor local sintético. La ventana aceptó Escape para cerrar Detalles durante el progreso. Los 17 procesos observados en ambos extremos sumaron el 32,84 % de un núcleo lógico durante ese intervalo. El recuento incluye diez procesos de yt-dlp para cinco descargas, además de QuietDLP y WebView2. Apareció un proceso adicional de WebView2 entre muestras. Los 18 procesos de la última muestra sumaron 534,79 MiB de memoria privada.

Esta es una muestra de una ejecución en este PC. La cifra de CPU excluye al proceso que apareció durante la medición. Queda medir el tiempo hasta una ventana usable y repetir en un entorno limpio. Registros m7-active-window-processes-20261120.json y m7-active-window-summary-20261120.json en spikes/evidence. [Pausa y reanudación](M4-ACCIONES-DE-GRUPO.md).

## Primera interacción observada

20 de noviembre de 2026. En una reapertura de la copia aislada, Windows informó de su primer bucle de mensajes inactivo a los 52,4 ms. La herramienta de escritorio observó la ventana a los 173 ms, localizó el botón Ajustes a los 1.180 ms y confirmó a los 1.344 ms que pulsarlo había abierto «Buscar ajustes». La última cifra incluye el muestreo y la automatización, por lo que es un límite superior observado en esa ejecución. Se reutilizó el perfil WebView2 de la copia de prueba.

Una primera apertura con perfil nuevo llegó a Ajustes y cerró con código cero, pero la herramienta no detectó el control a tiempo para medirlo. La última ventana quedó minimizada al detectarse actividad del usuario. Al retomar comprobé que cerró con código cero. Quedan varias muestras con perfil nuevo y una repetición en un entorno limpio. Registro spikes/evidence/m7-window-startup-20261120.json.

## Comparación con el presupuesto del plan

El presupuesto orientativo de diseño es una ventana usable en menos de 1,5 s, reposo cercano al 0 % de CPU, menos de 200 MB de memoria en reposo con WebView2 y un instalador menor de 150 MB. Las siguientes cifras corresponden a copias y condiciones concretas.

| Medida | Resultado observado |
| --- | --- |
| Primera interacción al reabrir | Ajustes respondió como máximo a los 1,344 s de esa reapertura. Falta la muestra en frío con perfil nuevo. |
| CPU sin descargas, con 5.000 entradas cargadas | 1,35 % de un núcleo lógico durante 8,09 s tras estabilizarse. |
| Memoria privada en reposo con WebView2 | 166,52 MiB (174,61 MB) en la copia instalada de ensayo y 214,10 MiB (224,50 MB) con 5.000 filas cargadas. La muestra con historial grande supera la referencia de 200 MB. |
| Instalador de prueba | 109.100.744 bytes (109,10 MB). Queda repetir la medida con el paquete final. |

[Reposo de la copia instalada](M2-INSTALACION-REAL.md) · [Paquete de prueba](M9-RECONSTRUCCION-20261119.md).
