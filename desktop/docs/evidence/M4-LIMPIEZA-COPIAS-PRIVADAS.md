# M4 · Limpieza de copias privadas ya publicadas

2026-11-19. Ficha A1 acordada con Claude. Afecta solo al archivo multimedia original de un trabajo de descarga dentro del espacio privado de QuietDLP. El archivo publicado permanece disponible.

La cola registra la identidad de cada nueva carpeta propia antes de arrancar el motor. El diario recoge la identidad obtenida del mismo archivo abierto que se copia, más el nombre relativo, SHA-256 y tamaño. La autorización de limpieza depende de una publicación marcada `Done` y guardada de forma atómica. En recuperación se guarda ese estado antes de actuar sobre la copia.

Windows conserva abierto el archivo publicado verificado e impide cambios concurrentes. La copia se abre con acceso de lectura y borrado, se cotejan su identidad y contenido y se solicita retirar ese archivo mediante el mismo identificador abierto. Se evita resolver de nuevo el nombre para ejecutar el borrado. Fuente: [SetFileInformationByHandle](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-setfileinformationbyhandle).

Un parcial, un vecino ajeno y una carpeta antigua sin propiedad registrada se conservan. Una identidad débil, un hash distinto o un bloqueo conserva la copia y genera un aviso de limpieza pendiente. La sustitución con distinta identidad pone en cuarentena el registro dentro del historial y preserva los archivos. Volver a abrir permite reintentar los fallos temporales. La limpieza correcta retira el registro de la copia en memoria para la siguiente escritura ordinaria. Después de un cierre anterior a esa escritura, la reapertura verifica que la copia ya está ausente.

La regresión inicial falló porque la copia persistió con un archivo final válido y el historial guardado, log `m4-a1-red.log`. Tras conectar el flujo, esa prueba pasó. Las pruebas dirigidas verifican también fallo de guardado durante recuperación, cambios en ambas copias, sustitución de identidad con los mismos bytes y bloqueo seguido de reapertura. Los fixtures son sintéticos y se mantienen fuera de las ubicaciones reales de usuario.

La primera suite completa encontró una carrera en una prueba de corte de red previa. Ver solo el nombre del parcial permitía detener el motor sintético antes de su primera escritura. La prueba ahora espera los bytes esperados y sigue verificando que queden intactos, que la tarea se reanude con el mismo identificador y que el resultado coincida. El fallo original se conserva en `m4-a1-check.log`.

Validación final `tools/check.ps1 -Shell` correcta: 346 pruebas Rust ordinarias, 36 nativas, 105 de interfaz y 19 de herramientas. Incluye la conservación de una carpeta no registrada aunque publicación y SHA coincidan. Formato, Clippy, compilación e inspección PE con timestamp cero correctos. Queda el aviso anterior del actualizador aún sin integrar. Log `m4-a1-check-final.log`. Solo se ejercitó con fixtures y motores sintéticos en esta ficha. M4 sigue abierto.
