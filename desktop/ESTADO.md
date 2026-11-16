# QuietDLP Windows — estado comprobado

Actualizado el 2026-11-16, 11:00 Bogotá. Rama `codex/desktop`. Objetivo: M1–M9 completos; ningún hito se declara cerrado todavía. Android sin cambios.

## Ejecutado

- Último `tools/check.ps1`: formato y Clippy correctos; 52 pruebas Rust, 9 pruebas del modelo/recursos UI y 3 de política de publicación correctas. Aplicación release compilada e inspeccionada antes del último cambio de diario de archivos; recompilación pendiente de ese cambio.
- Proceso suspendido asignado a Job Object antes de ejecutarlo. Pruebas de argumentos literales, progreso, cancelación del árbol y muerte forzada del propietario: correctas, sin descendientes vivos.
- Motor oficial con SHA-256 publicado comprobado antes de ejecutar. Descarga/pausa/reanudación de clip original: destino de 320 caracteres con Unicode/emoji; Range utilizado; hash idéntico al original y descarga limpia (`spikes/evidence/v1.json`).
- Cola real independiente: descarga, publicación sin sobrescritura e historial reabierto correctos (`spikes/evidence/queue.json`). La prueba no usa la ventana de la app.
- Almacenes con versión, backup, recuperación explícita y fallo inyectado antes de segunda escritura; archivos finales sin sobrescritura y con identidad registrada.
- Gestor de versiones de motores probado con hash malo, sondeo roto, carpeta parcial y cambio aplazado mientras exista un préstamo activo. Todavía no conectado a las actualizaciones del producto.
- Cookies sintéticas: dominio/ruta/seguro/caducidad; DPAPI: cifrado, descifrado y rechazo de alteración. No se han leído cuentas ni perfiles reales.
- Núcleo parcial: entrada, calidad, nombres, tiempos, metadatos, canvas, seguimiento, selección de releases de Windows y perfil portable validado. Faltan módulos/vectores de M3.
- Interfaz local con EN/ES, cola/historial virtualizados, acciones de pausa/reanudar/cancelar, seis paletas, registro/buscador inicial de ajustes. Compilada; no recorrido visual. Siguiendo, perfil y actualizaciones todavía incompletos.
- `build-windows.ps1` generó instalador NSIS de prueba con cuatro motores: 106 433 023 bytes (101,50 MiB), SHA-256 `3263adc81dbfae9437b941d704f6bb715421b69eeebc02c4b784febdd1f848d6`. Sin el último cambio del diario, no instalado ni publicado; no candidata completa.
- Galería 1.32.20 encontrada en Codeberg, sede oficial enlazada desde GitHub. SHA256SUMS coincidente antes de ejecutar `--version`: `e14e498e0d95a216b3019b4f899d813ebb322868052f4f0ecfa3a0600deb84b0`, 22 639 307 bytes. La ausencia de assets en GitHub no era bloqueo de empaquetado.
- `tools/verify-updater.mjs`: prueba con el actualizador oficial 2.14.1 y runtime simulado de Tauri correcta: firma buena aceptada; firma mala, hash malo, descarga cortada y sustitución de versión firmada rechazados. Clave solo de prueba; cero ventanas e instalaciones. Evidencia `spikes/evidence/updater.json`.
- Diario de publicación comprobado: propiedad registrada antes de mover el archivo final, recuperación tras perder el último guardado del historial, identidad de archivo de Windows más hash completo. No se adopta un archivo preexistente de contenido idéntico. Datos de versión futura rechazados sin degradarlos a backup. Regresiones primero rojas y después verdes.

## Pendiente por hito

| Hito | Estado y criterio todavía pendiente |
| --- | --- |
| M1 | Parcial: V1 visual, V2 ventana/instalación/rendimiento, elección/comparación V3, vías de sesión V5 y avisos/licencias V6. Firma de prueba V4 comprobada; conexión del actualizador a la app pendiente. |
| M2 | Parcial: motor/cola/historial probados sin UI; falta recorrido real, cierre forzado sobre app y prueba del instalador. |
| M3 | Parcial: completar todos los módulos/vectores Kotlin y registrar omisiones. |
| M4 | Parcial: grupos, duplicados, espacio, Papelera, cadena multimedia, galería, seguimiento y pruebas de fallo integradas. |
| M5 | Parcial: diálogos/funciones pendientes y recorrido completo de teclado y 5 000 filas en la app real. |
| M6 | Parcial: ampliar ajustes, perfiles, actualización, comentarios, funciones/acerca de; lista del estándar completa. |
| M7 | Abierto: QA real, caos, paridad 100 %, Narrator/200 % y medidas de rendimiento. |
| M8 | Abierto: revisión de seguridad y requisitos, avisos/licencias finales y documentación de producto. |
| M9 | Abierto: script reproducible, instalar/actualizar/desinstalar aislado y ensayo de firma/publicación sin publicar. |

## Límites comprobados

- La herramienta de control de aplicaciones pidió autorización para abrir el ejecutable y terminó por timeout. No se elude por otra vía. Se aplazan los recorridos visuales y se continúa con tareas independientes.
- Advertencia del enlazador GNU resuelta: un único manifiesto combinado, `asInvoker`, Common Controls y `longPathAware`, comprobado en el recurso PE real. Especificación GCC solo para este proyecto; herramientas instaladas intactas. El ejecutable de pruebas también recibió su manifiesto para probar Tauri sin ventanas.
- No se hacen publicaciones, push, merges, uso de claves reales ni cambios de Windows. Todos los datos de prueba viven dentro de `desktop/`.
- Los componentes oficiales GNU de formato/Clippy están en `spikes/rust-tools`, ignorados; verificación de hashes y preparación reproducibles. No se instaló software global.
- Los informes intermedios distinguen código implementado, pruebas ejecutadas y requisitos sin comprobar. Los documentos protegidos de diseño/plan no se modifican.
- NSIS 3.13 y plugin oficial 0.5.3 preparados dentro de `target/.tauri`, con SHA-256 de sus releases. `useLocalToolsDir` evita cambiar herramientas globales. La preparación local verificada resolvió el fallo de acceso de red del primer ensayo de empaquetado.

## Siguiente trabajo ejecutable

Completar módulos puros con vectores de Android, reforzar perfiles y adaptar motor/almacenes; después conectar funciones a comandos/UI y continuar M7–M9. Revisar el intercambio de Claude antes de cada bloque grande. Las dos reanudaciones solicitadas ya están programadas.
