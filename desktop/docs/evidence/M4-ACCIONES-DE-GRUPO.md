# M4 · Acciones de grupo desde Detalles

20 de noviembre de 2026. Detalles ofrece pausar un grupo, reanudar sus tareas pausadas y cancelar las que siguen sin terminar. Los botones se muestran cuando hay tareas que admiten la acción. La confirmación de cancelación muestra el nombre del grupo. Los archivos completados permanecen disponibles.

La cola resuelve el grupo por su identificador guardado. Envía los controles existentes a sus miembros y comunica cuántas solicitudes aceptó y cuántas fallaron. Cada tarea conserva su guardado y sus eventos de estado. Una solicitud de grupo pasa por el control de cola habitual. Para reanudar, ese control vuelve a comprobar que la tarea esté pausada en el momento de arrancarla. Las tareas canceladas y los diarios de publicación pendientes quedan fuera de la reanudación colectiva.

El ensayo con el motor sintético pausó dos miembros, canceló uno y reanudó el grupo. Solo se reanudó el miembro que seguía pausado. Una tarea independiente permaneció en espera. La cancelación del grupo se conservó tras cerrar y reabrir la cola. Se rechazó también un grupo desconocido. Pasaron las seis regresiones de orden de publicación, pausa y cancelación de miembros, y 124 pruebas de interfaz. Estas últimas comprobaron que una cancelación rechazada en el diálogo no envía ninguna solicitud y que un botón obsoleto no actúa sobre otro grupo.

Bloqueé la escritura del respaldo en otra cola sintética. Cancelar el grupo informó de dos fallos y dejó intacto el archivo de cola. Los dos trabajos siguieron pausados. Al restablecer el respaldo, la repetición canceló ambos. Pasaron diez pruebas de grupos y orden de publicación, 45 de la aplicación, Clippy e inspección del release. Logs `spikes/evidence/m4-group-control-write-failure-20261120.log`, `spikes/evidence/m4-group-controls-ui-20261120.log` y `spikes/evidence/m4-group-controls-native-20261120.log`.

En la ventana en español, Escape cerró la confirmación y los tres trabajos permanecieron pausados. Confirmar después canceló los dos trabajos del grupo. La tarea separada siguió pausada. Detalles mostró dos solicitudes y la comprobación del archivo de cola confirmó los tres estados tras cerrar. Release `aa7130a8…494ddf7`. El ensayo usó tareas sintéticas sin archivos de salida.

## Resumen en la cola

La cola coloca un resumen antes del primer miembro visible. Cuenta los miembros en curso, pendientes, completados y sin completar. Conserva el orden de las tareas y reutiliza la lista que dibuja solo las filas cercanas a la vista. Cuando ningún miembro permanece en la cola, el resumen deja de aparecer.

En la ventana en español vi «2 por completar · 1 con éxito» al 100 % y al 200 %. Después de cerrar los detalles de la tarea independiente con Escape, Tab enfocó los detalles del primer miembro. Enter abrió el diálogo de ese miembro. El resumen permaneció legible y el archivo de cola conservó su SHA-256 al cerrar. Release `90454708…31d84d`.

Pasaron 125 pruebas de interfaz. Un ensayo del modelo en Node agrupó 5.000 trabajos sintéticos en 101 muestras con una mediana de 0,215 ms y un percentil 95 de 0,544 ms. Ese ensayo mide la preparación de filas. La respuesta bajo descargas activas en la ventana sigue pendiente. Logs `spikes/evidence/m4-group-summary-ui-20261120.log`, `spikes/evidence/m4-group-summary-final-20261120.log` y `spikes/evidence/m4-group-summary-model-20261120.json`.

La batería general después de la consulta de versiones y las acciones y el resumen de grupos terminó sin fallos. Pasaron 378 pruebas de núcleo y motor, 45 de la aplicación, 125 de interfaz y 21 de herramientas. Registro `spikes/evidence/m1-m4-general-regression-20261120.log`.

En un ensayo posterior, la ventana mostró «2 en curso» al admitir los dos enlaces del servidor sintético, después del aviso de dirección local. Los dos motores pasaron a esperar reintento sin transferir datos. Una conexión HTTP de diagnóstico contra un servidor del mismo proceso devolvió `EACCES`. Cerré la aplicación normalmente y detuve el servidor. Queda repetir la pausa y reanudación cuando el entorno permita transferir los archivos.

## Reanudar y pausar cinco tareas con la ventana abierta

20 de noviembre de 2026, 14:36 Bogotá. En el release `91046b3e…c46393e`, abrí una cola aislada con cinco trabajos de un grupo y un sexto fuera de él. Todos empezaron en pausa. En Detalles, «Reanudar las pausadas del grupo» informó de cinco solicitudes. La cola mostró «5 en curso» durante un intento y después informó de espera para reintentar.

«Pausar grupo» informó de cinco solicitudes. Cotejé los seis trabajos guardados. Los cinco miembros quedaron en pausa y la tarea de control conservó todos sus campos. El servidor escuchaba en bucle invertido y recibió cero solicitudes. Una prueba TCP desde el entorno de la app a ese puerto devolvió acceso denegado. Queda medir cinco transferencias efectivas con la ventana abierta. Cerré la copia de prueba con código cero y detuve el servidor. El ensayo generó cero archivos de salida. Registro `spikes/evidence/m4-m7-active-group-20261120.json`.
