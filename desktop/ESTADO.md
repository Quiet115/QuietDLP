# QuietDLP Windows — estado comprobado

Actualizado el 2026-11-16, 10:07 Bogotá. Rama `codex/desktop`. Objetivo: M1–M9 completos; ningún hito se declara cerrado todavía. Android sin cambios.

## Ejecutado

- `tools/check.ps1 -Shell`: formato y Clippy correctos; 28 pruebas Rust y 9 pruebas Node correctas; aplicación Tauri release compilada. GNU Rust 1.100.0, versiones directas previstas por el plan.
- Proceso suspendido asignado a Job Object antes de ejecutarlo. Pruebas de argumentos literales, progreso, cancelación del árbol y muerte forzada del propietario: correctas, sin descendientes vivos.
- Motor oficial con SHA-256 publicado comprobado antes de ejecutar. Descarga/pausa/reanudación de clip original: destino de 320 caracteres con Unicode/emoji; Range utilizado; hash idéntico al original y descarga limpia (`spikes/evidence/v1.json`).
- Cola real independiente: descarga, publicación sin sobrescritura e historial reabierto correctos (`spikes/evidence/queue.json`). La prueba no usa la ventana de la app.
- Almacenes con versión, backup, recuperación explícita y fallo inyectado antes de segunda escritura; archivos finales sin sobrescritura y con identidad registrada.
- Gestor de versiones de motores probado con hash malo, sondeo roto, carpeta parcial y cambio aplazado mientras exista un préstamo activo. Todavía no conectado a las actualizaciones del producto.
- Cookies sintéticas: dominio/ruta/seguro/caducidad; DPAPI: cifrado, descifrado y rechazo de alteración. No se han leído cuentas ni perfiles reales.
- Núcleo parcial: entrada, calidad, nombres, tiempos, metadatos, canvas, seguimiento, selección de releases de Windows y perfil portable validado. Faltan módulos/vectores de M3.
- Interfaz local con EN/ES, cola/historial virtualizados, acciones de pausa/reanudar/cancelar, seis paletas, registro/buscador inicial de ajustes. Compilada; no recorrido visual. Siguiendo, perfil y actualizaciones todavía incompletos.
- Instalador NSIS inicial generado (3.39 MiB antes de empaquetar motores), no instalado. Binarios oficiales principal y procesador con hashes verificados; la release de galería consultada no ofrece assets Windows.

## Pendiente por hito

| Hito | Estado y criterio todavía pendiente |
| --- | --- |
| M1 | Parcial: V1 visual, V2 ventana/instalación/rendimiento, elección/comparación V3, firma V4, vías de sesión V5 y licencias/distribución V6. |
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
- El enlazador GNU avisa `multiple non-default manifests`: inspeccionar el recurso final antes de afirmar soporte efectivo de manifiesto/rutas largas en la ventana.
- No se hacen publicaciones, push, merges, uso de claves reales ni cambios de Windows. Todos los datos de prueba viven dentro de `desktop/`.
- Los componentes oficiales GNU de formato/Clippy están en `spikes/rust-tools`, ignorados; verificación de hashes y preparación reproducibles. No se instaló software global.
- Los informes intermedios distinguen código implementado, pruebas ejecutadas y requisitos sin comprobar. Los documentos protegidos de diseño/plan no se modifican.

## Siguiente trabajo ejecutable

Completar módulos puros con vectores de Android, reforzar perfiles y adaptar motor/almacenes; después conectar funciones a comandos/UI y continuar M7–M9. Revisar el intercambio de Claude antes de cada bloque grande. Las dos reanudaciones solicitadas ya están programadas.
