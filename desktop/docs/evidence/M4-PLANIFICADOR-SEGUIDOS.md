# M4 · Planificador de páginas seguidas

Ficha del 2026-11-18. Servicio del motor, todavía sin conectar a Services/IPC/UI de la aplicación.

FollowScheduler separa revisión, descubrimiento y admisión durable en cola. Revisa primero las páginas con last_check más antiguo y solo si ha vencido su intervalo. Una página manual conserva las novedades como pendientes. Una página automática entrega también pendientes anteriores, aunque su siguiente revisión aún no venza: así puede reconciliar una confirmación de guardado fallida sin crear nuevos trabajos ni incrementar dos veces el contador.

El ciclo consume un controlador y escucha cambios de ajustes, red, almacén y parada. No usa un temporizador por página: cuando hay trabajo conserva una sola espera de 5–60 s; sin páginas o con la política de red bloqueada espera notificaciones. El reloj se vuelve a leer después de cada tanda. Unknown/Offline y, por defecto, Metered/CostUnknown impiden sondeo y admisión. Cambiar red o ajustes durante un sondeo cancela la operación antes de avanzar la página; parar el controlador hace lo mismo. No modifica los ajustes ni el reloj del sistema.

Un permiso RAII impide tick simultáneos y se libera incluso al abortar. Un fallo de página se devuelve con una clave estable y permite continuar con la siguiente. Los informes observables del controlador exponen bloqueos y fallos de entrega; no se convierte un error en una lista vacía. La aplicación aún debe consumir esos informes y mostrar avisos. Las notificaciones del almacén se emiten después del guardado confirmado, nunca antes.

Pruebas públicas del motor, con páginas sintéticas y ejecutable falso local:

- Vencimiento y páginas manuales; repetir el mismo instante no vuelve a sondear.
- Una página con fallo no impide entregar otra automática.
- Añadir una página despierta el controlador inicialmente vacío; parada explícita.
- Solapamiento rechazado, cancelación y posterior liberación del permiso.
- Cuatro estados de red bloqueados conservan bytes/memoria/cola; permiso explícito permite red medida.
- Cambio de red interrumpe un sondeo; cambio de ajuste lo reanuda; cierre durante el sondeo no avanza fecha, contador ni vistos. Sondeador reabierto limpia temporales y vuelve a funcionar.
- Fallo real de la escritura de confirmación conserva pendientes; reintento antes del intervalo reconcilia el mismo ID sin nuevos eventos de cola.
- 1.001 pendientes: indicador overflow inicial, tanda de 1.000 y resto de uno, conservación tras reapertura y contador/vistos finales sin duplicados.
- Informe de red bloqueada y confirmación fallida accesible al consumidor del controlador.

Las API de tick, continuación tras fallos, run e informes se añadieron con pruebas primero rojas. La prueba de solapamiento reprodujo el comportamiento anterior sin rechazo del segundo tick. Red/cancelación y reconciliación ejercitan garantías existentes; no se presentan como defectos adicionales reproducidos en rojo.

La tanda grande detectó además un problema de rendimiento de AtomicStore: el parser leía directamente de File, sin búfer. Cada guardado valida el principal tipado para conservar un backup correcto; repetir esa lectura sobre una cola grande multiplicaba el coste. Se conservan validación tipada, límites, versiones y escritura atómica y se introduce BufReader. Una medición explícita con 5.000 registros sintéticos pasó de 1,8594653 s a 88,783 ms para reabrirlos. El presupuesto local de 0,5 s reserva parte del objetivo orientativo de arranque de 1,5 s; la prueba temporal queda ignorada por defecto y se ejecuta expresamente, pues depende del equipo. La primera medición exploratoria con límite de 2 s pasó en 1,9366508 s; no fue un fallo. El rojo documentado corresponde al presupuesto de 0,5 s. Esto no acredita el arranque real ni la fluidez de 5.000 filas en WebView.

La primera ejecución de 1.001 pendientes se detuvo al observar la lentitud; no cuenta como prueba pasada. Un intento de recompilar el mismo ejecutable mientras seguía abierto falló por bloqueo del archivo de Windows; se repite después del cierre, sin cambiar herramientas ni permisos del sistema. Los registros ignorados m4-follow-scheduler-*.log y m4-store-large-read-*.log conservan estos resultados.

La repetición dirigida pasó las nueve pruebas en 106,77 s, incluida la parada de los 1.001 trabajadores en espera. El cambio de lectura mejora el almacén, pero la cola aún hace muchas escrituras al cambiar el estado de cada fila: esta duración en debug se conserva como hallazgo de rendimiento, no como presupuesto aceptado de cierre de la aplicación. Hace falta reducir esas escrituras sin debilitar diarios ni confirmaciones antes de cerrar M4/M7.

Pendientes: integración de ciclo/almacén/informes con arranque y cierre nativos, controles/avisos localizados y desbordamiento en pantalla, Gallery y fuentes de más de 1.000 entradas. M4 sigue abierto; M3 es el único hito cerrado. Sin dependencia nueva, instalación, datos reales, dispositivos, firma real, push ni publicación.

Cierre de ficha 15:33 Bogotá: tools/check.ps1 -Shell correcto con 290 pruebas Rust ordinarias, 20 nativas, 78 de interfaz y 16 de herramientas; formato, Clippy, sintaxis, compilación release y manifiesto/PE timestamp cero correctos. La prueba temporal ignorada del almacén se ejecutó además expresamente y pasó. El instalador existente es anterior; no se regeneró ni instaló. La duración del caso grande sigue siendo un hallazgo pendiente.
