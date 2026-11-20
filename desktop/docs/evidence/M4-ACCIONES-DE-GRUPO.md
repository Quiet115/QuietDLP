# M4 · Acciones de grupo desde Detalles

20 de noviembre de 2026. Detalles ofrece pausar un grupo, reanudar sus tareas pausadas y cancelar las que siguen sin terminar. Los botones se muestran cuando hay tareas que admiten la acción. La confirmación de cancelación muestra el nombre del grupo. Los archivos completados permanecen disponibles.

La cola resuelve el grupo por su identificador guardado. Envía los controles existentes a sus miembros y comunica cuántas solicitudes aceptó y cuántas fallaron. Cada tarea conserva su guardado y sus eventos de estado. Una solicitud de grupo pasa por el control de cola habitual. Para reanudar, ese control vuelve a comprobar que la tarea esté pausada en el momento de arrancarla. Las tareas canceladas y los diarios de publicación pendientes quedan fuera de la reanudación colectiva.

El ensayo con el motor sintético pausó dos miembros, canceló uno y reanudó el grupo. Solo se reanudó el miembro que seguía pausado. Una tarea independiente permaneció en espera. La cancelación del grupo se conservó tras cerrar y reabrir la cola. Se rechazó también un grupo desconocido. Pasaron las seis regresiones de orden de publicación, pausa y cancelación de miembros, y 124 pruebas de interfaz. Estas últimas comprobaron que una cancelación rechazada en el diálogo no envía ninguna solicitud y que un botón obsoleto no actúa sobre otro grupo.

Bloqueé la escritura del respaldo en otra cola sintética. Cancelar el grupo informó de dos fallos y dejó intacto el archivo de cola. Los dos trabajos siguieron pausados. Al restablecer el respaldo, la repetición canceló ambos. Pasaron diez pruebas de grupos y orden de publicación, 45 de la aplicación, Clippy e inspección del release. Logs `spikes/evidence/m4-group-control-write-failure-20261120.log`, `spikes/evidence/m4-group-controls-ui-20261120.log` y `spikes/evidence/m4-group-controls-native-20261120.log`.

En la ventana en español, Escape cerró la confirmación y los tres trabajos permanecieron pausados. Confirmar después canceló los dos trabajos del grupo. La tarea separada siguió pausada. Detalles mostró dos solicitudes y la comprobación del archivo de cola confirmó los tres estados tras cerrar. Release `aa7130a8…494ddf7`. El ensayo usó tareas sintéticas sin archivos de salida.

La cola mantiene el criterio individual de pausa, cancelación y reanudación. Quedan una fila colectiva con resumen y las pruebas con un grupo de descargas activas en la ventana.
