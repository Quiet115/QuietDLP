# M4 · No perder el error final del proceso

Comprobado el 2026-11-17, 20:26 Bogotá. Hallazgo reproducido: wait del proceso ya había terminado y unido sus lectores, pero el canal aún contenía mensajes. La selección asíncrona podía tomar la salida del proceso antes de consumir el último ERROR. Una descarga con `Connection reset by peer` quedaba con `download_failed` en vez de `errNetwork`.

Regresión primero roja con 32 procesos falsos, ocho huecos y cuatro hilos, cada uno con 4096 diagnósticos sintéticos y el error al final de stderr. Una fila perdió la clasificación. Se añadió drenaje del canal ya completado antes de decidir el error; no crea procesos, temporizadores ni almacena mensajes crudos adicionales. Después la misma regresión pasó: 32 filas fallidas con la clave amistosa correcta.

`tools/check.ps1` completo: 192 Rust núcleo/motor, 42 UI y 12 herramientas, formato y Clippy correctos. Se repitió formato tras una primera comprobación que detectó el bloque nuevo sin formatear. No se repitió -Shell en esta ficha: pasada anterior 191 Rust, 15 nativas, release/PE correctos. La prueba comprueba clasificación determinista ante la ráfaga, no recuperación de red. Los reintentos aún no están conectados. Sin dependencias, ventanas, instalador o publicación; hitos abiertos.
