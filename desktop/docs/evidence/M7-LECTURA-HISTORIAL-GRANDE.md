# M7 · Rendimiento del historial y la cola

## Medición reproducible en otro equipo

9 de diciembre. `tools/measure-desktop.ps1` verifica la huella de un ejecutable conocido, genera sus propios datos de ensayo y abre sucesivamente QuietDLP con 0 y 5.000 entradas. Con la compilación `b6f12ef9…a87ff` en este equipo, QuietDLP y los seis procesos WebView2 ocuparon 170.934.272 bytes (163,02 MiB) y 192.966.656 bytes (184,03 MiB), respectivamente. Ambos valores quedaron bajo la referencia de 200 MB. En ambas muestras, el árbol se mantuvo estable y usó 0,19 % de un procesador lógico durante unos ocho segundos. Las dos ventanas cerraron con código cero y conservaron las huellas de su cola y sus preferencias. El script rechazó también una huella incorrecta antes de crear datos. Registro `spikes/evidence/m7-portable-performance-20261209.json`.

Repetí la medición en este equipo desde la copia instalada `cd344e0b…12b5d`. Usó 166.928.384 bytes (159,20 MiB) y 183.435.264 bytes (174,94 MiB) con los mismos tamaños de historial. La CPU fue 0,19 % de un procesador lógico en ambos casos. La app salió con código cero y la retirada conservó los dos historiales. Registro `spikes/evidence/m7-installed-portable-performance-20261209.json`.

Con `-MeasureFirstInteraction`, el script pulsa «Ajustes» mediante la interfaz de accesibilidad de Windows y mide hasta que aparece habilitado «Buscar ajustes». Vuelve a Cola antes de tomar la muestra de reposo. Cada apertura usa un perfil WebView2 nuevo. La cifra incluye el costo de observar la ventana y pulsar el botón. El equipo y sus cachés de sistema ya estaban en uso.

| Compilación | Historial | Ajustes disponible | Memoria privada de QuietDLP y WebView2 | CPU en reposo |
| --- | ---: | ---: | ---: | ---: |
| Salida de compilación `6899d619…d609a` | 0 | 1.073,1 ms | 179,22 MB | 0,00 % |
| Salida de compilación `6899d619…d609a` | 5.000 | 948,6 ms | 194,03 MB | 0,00 % |
| Paquete instalado `5b78b163…d213` | 0 | 915,2 ms | 183,93 MB | 0,19 % |
| Paquete instalado `5b78b163…d213` | 5.000 | 996,2 ms | 196,96 MB | 0,00 % |

Se midió una apertura por fila. Las cuatro muestras quedaron bajo las referencias de 1,5 s y 200 MB. La CPU se midió durante ocho segundos sobre un procesador lógico. Cerraron las cuatro ventanas y conservaron sus archivos de estado. Registros `spikes/evidence/m7-first-interaction-20261209.json` y `m7-first-interaction-installed-20261209.json`.

Para repetir en Windows limpio con WebView2, usar el ejecutable y sus recursos de la candidata instalada. Pasar al script el SHA-256 del ejecutable **instalado**, que lleva la marca de NSIS. El script guarda `performance.json` bajo una carpeta nueva de pruebas y no requiere los datos de esta computadora.

```powershell
& .\tools\measure-desktop.ps1 -Executable $installedExe -ExpectedSha256 $verifiedSha256 -OutputDirectory $testOutput -MeasureFirstInteraction
```

El informe registra por separado el primer reposo del proceso y la primera interacción de la ventana. Queda repetirlo en Windows limpio.

## Medición del 8 de diciembre

En Cola, con la compilación `b15d09f1…3dd6f` y perfiles de prueba nuevos, QuietDLP y WebView2 ocuparon 175,18 MiB (183,69 MB) con el historial vacío y 175,12 MiB (183,63 MB) con 5.000 entradas. Tras 20 segundos de estabilización, el contador marcó 0,00 % y 0,20 % de un procesador lógico durante unos ocho segundos. Ambas ventanas salieron con código cero y conservaron las huellas de sus archivos de estado. Queda repetir en Windows limpio. Los archivos `memory.json` y `exit.json` están en `test-data/m7-compare-empty-20261208-bd3b099a` y `test-data/m7-compare-history-20261208-93eca623`.

## Repetición del 21 de noviembre

El almacén reabrió 5.000 registros sintéticos en 93 ms. Los servicios nativos abrieron 5.000 filas en 1.022 ms y prepararon la respuesta de la aplicación a los 1.138 ms. La serialización se completó a los 1.326 ms y produjo 2.533.007 bytes. Son tiempos acumulados del mismo ensayo. La ventana se midió por separado en el recorrido de abajo.

La búsqueda de duplicados para 1.000 enlaces sobre esas 5.000 filas tardó 27 ms en mediana y 28 ms como máximo usando el lote. Las consultas individuales tardaron 18,7 s. En una prueba distinta, una conexión fallida agotó sus seis reintentos en 106 s. Conservó el identificador del único trabajo. Registro `spikes/evidence/m7-release-baselines-retry-20261121.log`.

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

## Primera apertura con perfil nuevo · 2026-11-21

Abrí el release `40D8F167…BE3FD` con un perfil WebView2 nuevo y 5.000 registros sintéticos. La herramienta observó la ventana a los 200 ms y el nombre accesible de Ajustes a los 1.432 ms. Ya en la ventana, Historial mostró las 5.000 filas al observarlo 378 ms después de pulsar el botón. Ajustes mostró su buscador 410 ms después de pulsarlo desde Historial.

Los tiempos incluyen la observación y la automatización. Esta muestra separa el tiempo hasta que aparece el control del tiempo de la acción medido después. Cerró con código cero y se conservaron las huellas de la cola y los ajustes. Registro local `m7-first-profile-window-20261121.json`.

## Comparación con el presupuesto del plan

El presupuesto orientativo de diseño es una ventana usable en menos de 1,5 s, reposo cercano al 0 % de CPU, menos de 200 MB de memoria en reposo con WebView2 y un instalador menor de 150 MB. Las siguientes cifras corresponden a copias y condiciones concretas.

| Medida | Resultado observado |
| --- | --- |
| Primera interacción al reabrir | Ajustes respondió como máximo a los 1,344 s de esa reapertura. Con un perfil WebView2 nuevo, el nombre accesible del botón se observó a los 1,432 s. Falta medir la acción en frío dentro del mismo intervalo. |
| CPU sin descargas, con 5.000 entradas cargadas | 1,35 % de un núcleo lógico durante 8,09 s tras estabilizarse. |
| Memoria privada en reposo con WebView2 | 166,52 MiB (174,61 MB) en la copia instalada de ensayo y 214,10 MiB (224,50 MB) con 5.000 filas cargadas. La muestra con historial grande supera la referencia de 200 MB. |
| Instalador de prueba | 109.100.744 bytes (109,10 MB). Queda repetir la medida con el paquete final. |

[Reposo de la copia instalada](M2-INSTALACION-REAL.md) · [Paquete de prueba](M9-RECONSTRUCCION-20261119.md).

## Comparación con y sin historial · 2026-11-22

Abrí dos perfiles WebView2 nuevos con el mismo ejecutable `29d22f84…58433`. Los dos tenían la misma configuración y las actualizaciones desactivadas. Uno tenía una cola vacía y el otro 5.000 trabajos sintéticos. Medí ocho segundos en Cola tras esperar 20 segundos desde el primer bucle de mensajes inactivo. La muestra incluyó el proceso nativo y seis descendientes WebView2 en ambos casos.

| Perfil | Memoria privada total | Proceso nativo | CPU de un procesador lógico |
| --- | ---: | ---: | ---: |
| Vacío | 201,77 MB | 7,04 MB | 4,68 % |
| 5.000 trabajos | 217,70 MB | 18,19 MB | 1,56 % |

La diferencia observada fue de 15,93 MB en total, de los que 11,15 MB corresponden al proceso nativo. Los dos perfiles superaron la referencia de 200 MB en esta tanda. Una muestra por perfil permite dimensionar la diferencia. Hace falta repetir para comparar CPU y separar el efecto del historial del arranque de WebView2.

Historial mostró los dos recuentos esperados. En el perfil grande, escribir el dígito «5» en el buscador dejó 1.356 de 5.000 tareas. Las dos ventanas cerraron con código cero y las huellas de la cola y los ajustes coincidieron con las iniciales. Registros `test-data/m7-compare-empty-20261122-6775b85e` y `test-data/m7-compare-history-20261122-64155b14`, archivos `memory.json` y `exit.json`.

Quité la copia del árbol JSON que el almacén hacía antes de deserializar. La prueba de lectura recuperó los 5.000 registros en 84,628 ms y las regresiones conservaron el respaldo válido y el rechazo de versiones futuras. La siguiente compilación, `b54f87cd…205d05`, dio 208,94 MB sin historial y 217,81 MB con 5.000 trabajos. El proceso nativo ocupó 7,07 y 18,59 MB respectivamente. Ambas copias cerraron con código cero y conservaron sus datos. La comparación todavía supera los 200 MB. Registros `spikes/evidence/m4-m7-reopen-and-history-storage-20261122.log` y `test-data/m7-compare-empty-20261122-ca28d87b` y `test-data/m7-compare-history-20261122-7c6627d6`.

La respuesta inicial para 5.000 filas pasó de 2.532.870 a 1.198.056 bytes, un 52,7 % menos. La ventana recibe solo los indicadores que necesita para las acciones del historial. La prueba cotejó las 5.000 filas y la huella de la cola. Desde el inicio hasta dejar serializada la respuesta transcurrieron 465,708 ms en depuración en esta muestra. Registro `spikes/evidence/m7-native-snapshot-projection-20261122.log`. [Acciones comprobadas en ventana](M8-AVISOS-WINDOWS.md#datos-de-historial-en-la-ventana).

Con esa versión, `ba120545…abc053`, medí 198,24 MB con el historial vacío y 225,82 MB con 5.000 trabajos. El proceso nativo registró 7,08 y 18,53 MB respectivamente. Reducir la respuesta no acreditó una reducción de memoria en reposo. En la ventana, el teclado filtró de 5.000 a una sola fila al escribir «5000». Las dos copias cerraron con código cero y conservaron cola y ajustes. Registros `test-data/m7-compare-empty-20261122-f5601493` y `test-data/m7-compare-history-20261122-45c3d1f8`.

El 23 de noviembre repetí la prueba nativa de 5.000 filas tras añadir los nombres de capítulos al historial. La respuesta con trabajos de un archivo conservó los 1.198.056 bytes anteriores. Los servicios abrieron en 365,377 ms y la respuesta quedó serializada en 440,724 ms en esta ejecución de depuración. Queda la medición de memoria y respuesta con WebView2 en la candidata. Registro `spikes/evidence/m7-snapshot-after-chapters-20261123.log`.

## Preparación directa del historial para la ventana

23 de noviembre. El estado inicial y las recuperaciones de la vista construyen los datos que usa WebView2 directamente a partir de la cola, sin copiar primero cada registro interno. La secuencia y las filas se toman bajo el mismo bloqueo. La regresión comparó la respuesta con la del cambio individual y confirmó que los datos privados del diario y las salidas quedan fuera. La prueba nativa volvió a serializar 5.000 filas en 1.198.056 bytes y conservó la cola en disco. Registro `spikes/evidence/m7-direct-projection-5000-20261123.log`.

En un perfil WebView2 nuevo con el ejecutable `db9dcc80…d9fd`, medí 212,50 MB de memoria privada del conjunto y 18,09 MB del proceso nativo. Durante 8,024 s en Cola, el conjunto ocupó el 0,19 % de un procesador lógico. Historial mostró 5.000 filas y el filtro «5000» dejó una. La aplicación cerró con código 0 y conservaron su huella la cola y los ajustes. La muestra sigue por encima de la referencia de 200 MB. Vale como medida de esta ejecución y queda por repetir en un Windows limpio. Registros `spikes/evidence/m7-direct-projection-window-20261123.log` y `test-data/m7-compare-history-20261123-d64c6d66`.

### Dos repeticiones por tamaño de historial

El 24 de noviembre repetí con el ejecutable `fa9ea60c…c7e3f` en cuatro perfiles aislados nuevos. Alterné vacío, 5.000, 5.000 y vacío. En Cola, cada medición de CPU duró unos ocho segundos tras esperar veinte. El cálculo incluye la aplicación y sus seis procesos WebView2.

| Entradas guardadas | Memoria privada del conjunto | CPU de un procesador lógico |
| --- | --- | --- |
| 0 | 190,28 y 186,29 MB | 0,39 % y 2,53 % |
| 5.000 | 199,97 y 198,67 MB | 0,39 % y 0,98 % |

Las dos muestras de 5.000 quedaron por debajo de la referencia de 200 MB en este equipo. Fuera de la medición de reposo, Historial mostró 5.000 filas y la búsqueda «5000» dejó una. Las cuatro aperturas conservaron la cola y los ajustes y cerraron con código cero. Queda la medición en una instalación limpia. Registro `spikes/evidence/m7-idle-two-pairs-20261124.json`.

La prueba nativa explícita volvió a verificar las 5.000 filas después de acotar los ajustes de arranque. Fue una prueba de la respuesta nativa, sin otra medición de memoria en la ventana. Registro `spikes/evidence/m7-five-thousand-preference-projection-20261124.log`.

## Recuperación cuando llegan más cambios durante una consulta

23 de noviembre. Reproduje en la interfaz renderizada que Historial omitía el resultado de una descarga terminada si su evento llegaba mientras se recuperaba un salto anterior de secuencia. Si ya hay una consulta en curso, la ventana conserva la secuencia más alta recibida. Cuando la consulta termina, pide otra vista si entretanto llegó un evento que la vista actual aún no refleja. Si ya llegó un estado completo más nuevo, evita repetir la consulta. Una consulta correcta de fondo conserva el aviso que el usuario tenía en pantalla.

La interfaz con IPC simulado pasó 64 rondas distribuidas entre dos arranques. Incluyeron eventos sucesivos, retrasados, fuera de orden, consultas fallidas y estados completos que sustituyeron eventos pendientes. También pasaron el cambio entre Cola e Historial, el filtro y los detalles. En las rondas de recuperación llegaron todos los estados finales y se consumió solo el número de consultas esperado. Registros `spikes/evidence/m7-queue-recovery-red-20261123.log`, `spikes/evidence/m7-queue-recovery-notice-red-20261123.log` y `spikes/evidence/m7-queue-recovery-20261123.json`.

En Windows, el ejecutable `aecb0b66…1d5e` reanudó cinco descargas de bucle invertido. Escape cerró Detalles durante las transferencias. Pasé a Historial y allí aparecieron los cinco resultados al terminar. Cada archivo tuvo 1.165.896 bytes, la huella de la fuente y una identidad registrada. Se conservó el archivo vecino y la tarea de control siguió pausada. El servidor quedó sin transferencias abiertas y la app salió con código cero. Registro `spikes/evidence/m7-queue-sequence-window-20261123.json`.

24 de noviembre. La región de anuncios del DOM quedó vacía al recuperar una tarea terminada. La corrección anuncia el estado si recupera una tarea conocida y resume el recuento si recupera varias. En la prueba, un evento duplicado mantuvo un solo anuncio y una tarea antigua del historial no entró en el recuento. Queda escuchar los avisos con Narrator. Registros `spikes/evidence/m5-queue-live-recovery-red-20261123.log` y `spikes/evidence/m5-queue-live-recovery-green-20261124.log`.

## Cerrar y reabrir durante cinco descargas

24 de noviembre. Cerré la ventana con cinco descargas activas contra el servidor de prueba. El primer proceso salió con código 0 y la cola guardó cinco pausas entre el 41 % y el 43 %. Tras reabrir y reanudar el grupo, las cinco peticiones HTTP retomaron bytes ya guardados. Historial mostró cinco tareas terminadas. Cada archivo coincidió con la fuente, el vecino conservó sus bytes y la otra tarea siguió pausada. Los diez procesos de motor observados en cada apertura terminaron y el servidor quedó sin transferencias abiertas. Registros `spikes/evidence/m7-reopen-five-window-20261124.json` y `spikes/evidence/m7-reopen-five-process-verification-20261124.json`.

## Medición de la compilación del 28 de noviembre

Con `daa635e3…c0f1ad` repetí una muestra de reposo por perfil. Tras esperar 20 segundos se tomaron dos lecturas separadas por unos ocho segundos. La aplicación y WebView2 usaron 157,65 MiB con historial vacío y 175,43 MiB con 5.000 entradas. Ambas muestras quedaron por debajo del presupuesto orientativo de 200 MB. No hubo consumo de CPU detectable con la resolución de la medición. Las dos copias cerraron con código cero y conservaron las huellas de sus ajustes y su cola.

La secuencia de estabilidad detectó los controles de la cola y su estado inicial a los 598 ms en un perfil nuevo y a los 609 ms al reabrirlo. Esta medida incluye la comprobación de WebView2 y se obtuvo en el equipo de trabajo con seis filas de prueba. Queda repetir el arranque y el reposo en una instalación limpia. Registros `spikes/evidence/m7-current-memory-pair-20261128.log` y `spikes/evidence/m7-chaos-window-nBt9ms.json`.

El equipo de trabajo usa Windows 11 Home. La revisión local no encontró Windows Sandbox ni una máquina virtual de Windows registrada mediante el proveedor de Hyper-V. Falta un equipo o entorno de Windows limpio para repetir las medidas.

## Medición de la compilación del 29 de noviembre

La compilación `fc9b3a97…ff340` y sus procesos WebView2 ocuparon 161,94 MiB con el historial vacío y 177,51 MiB con 5.000 entradas. Cada muestra incluyó 20 segundos de estabilización y ocho de medición. El contador registró 0,00 % de un núcleo lógico al redondear a dos decimales. Las dos ventanas conservaron las huellas de cola y ajustes y cerraron con código cero. La medida del primer bucle de mensajes inactivo fue de 93,5 ms con cero entradas y 43,1 ms con 5.000. Falta medir la primera interacción en una instalación limpia. Registros `spikes/evidence/m7-current-memory-empty-20261129.log` y `spikes/evidence/m7-current-memory-history-20261129.log`.

4 de diciembre. La prueba nativa cargó las 5.000 filas sintéticas con los cambios de Seguimiento y Sesiones. Los servicios abrieron en 354 ms y la respuesta de 1.198.011 bytes quedó serializada en 429 ms. La prueba conservó la cola. Queda la medición de memoria y arranque de WebView2 en Windows limpio. Registro `spikes/evidence/m7-snapshot-follow-and-sessions-20261204.log`.
