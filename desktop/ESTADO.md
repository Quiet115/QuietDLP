# QuietDLP Windows — estado comprobado

Actualizado el 2026-11-16, 17:03 Bogotá. Rama `codex/desktop`. Objetivo: M1–M9 completos; ningún hito se declara cerrado todavía. Android sin cambios.

## Ejecutado

- Último `tools/check.ps1 -Shell`: formato, Clippy (incluida app/targets), 114 pruebas Rust, 19 del modelo/recursos UI y 4 de política de publicación correctas; sintaxis de todos los módulos JS, release e inspección del manifiesto único correctos. El actualizador firmado sigue verificado por su prueba separada.
- Plantillas: presets, vista previa y saneado común portados con vectores. Etiquetas compatibles de calidad y resolución. Nombres largos conservan extensión simple dentro del presupuesto UTF-16 completo; alias reservados con superíndices protegidos. Tres regresiones ejecutadas antes de corregir: extensión perdida, alias omitidos y límite de carpeta contado por escalares. Solo pruebas de texto/datos, sin acceder a dispositivos.
- Ajustes cargados mediante modelo validado: raíz/tipos/rangos de los nueve valores actuales, defaults coherentes con UI, actualización íntegra o error, extensiones almacenadas desconocidas conservadas, errores sin eco del contenido. JSON válido con estructura incorrecta recupera backup tipado y muestra indicador. Errores de escritura localizados; resto de ajustes M6 por completar.
- Eventos de cola por elemento y con secuencia; progreso sin clonar/emitir todo el historial. Alta en espera emitida inmediatamente. Instantánea consistente y resincronización si hay atraso/hueco; pruebas de orden, duplicados y estado antiguo correctas. Eventos dirigidos solo a main. Lista con nodos estables, acciones identificadas, foco gestionado y región de anuncios por hitos (25/50/75/terminar/fallar). Modelo probado y app compilada; foco/Narrator/fluidez reales aún sin comprobar.
- Temporales de todos los procesos nuevos registrados por identidad: se limpian al terminar/cancelar; se recuperan al volver a iniciar y al abrir una cola. Se conservan pausas y archivos parciales. Avisos de backup recuperado y limpieza pendiente conectados al estado inicial de la app. Pruebas de bloqueo y reapertura correctas. Flujo real repetido 16:16 con hash y reapertura correctos, sin UI.
- Sondeo conectado a comando de app y control de lectura: título/duración/resoluciones, rechazo de resultados de otro enlace y una comprobación a la vez. Errores y avisos de limpieza localizados. Acciones de cola visibles también en ventana estrecha y distribución vertical flexible. Código compilado/modelo probado; recorrido nativo y teclado aún sin comprobar.
- Temporales de sondeo registrados fuera de su carpeta, con identidad de directorio de Windows y bloqueo mientras están activos. Limpieza parcial conserva registro y reintenta al abrir; no toca vecino sin registro ni carpeta sustituta con otro ID. Regresiones rojas/verde ejecutadas. Flujo real repetido 16:02 confirma limpieza privada, descarga, huella y reapertura; evidencia en `spikes/evidence/queue.json`. Temporales antiguos de otros ejecutores aún requieren trabajo.
- Sondeo real + cola con clip sintético local comprobados a las 15:38: metadatos, descarga, publicación, huella idéntica y reapertura (`spikes/evidence/queue.json`); no UI. Sondeo sintético de lista de 1001 elementos conserva 1000 y expone indicador de límite; errores de datos/red/tiempo no se convierten en lista vacía.
- Espacio: consulta nativa en volumen de destino y temporales, antes de encolar y otra vez tras esperar turno. Desconocido y menos de 300 MiB bloquean con claves localizadas, sin iniciar proceso. Pruebas de ambos volúmenes y cambio de espacio durante espera correctas. Presupuesto básico; estimación completa de tamaño de medios aún pendiente.
- Paletas en Rust: colores, contraste, HSV, hex, sugerencias, pares del sistema y formatos propios antiguo/actual comprobados. Conversión: categorías por tipo, calidad y avisos portados. Búsqueda Unicode en Rust pendiente de aprobación de dependencia por Claude (informe 15:19); NFD ya funciona en el modelo de la interfaz.
- Ejecutor: presupuesto distinto para metadatos grandes (8 MiB stdout / 512 KiB stderr), canales separados, errores explícitos por límite/UTF-8, espera de lectores y cancelación sin tareas lectoras desprendidas. Pruebas con JSON de 200 KB y rechazo de 9 MB. Cola: reintentar reconcilia una publicación pendiente antes de descargar otra vez; fallo de guardado del error visible sin destruir el diario comprometido. Ambas regresiones ejecutadas.
- Historial compatible: JSON antiguo y actual, grupos, filtros y duplicados con comprobación de existencia; referencias importadas descriptivas, sin permiso de archivo. Perfil: tipos y tamaño UTF-16 de exportación validados, elementos activos importados como interrumpidos. Seguimiento: URL, títulos, intervalos, vencimiento, JSON y más de 500 pendientes conservados con indicador. Reglas de fotos de perfil/claves portadas; la conexión con sesiones aún falta. Informes de errores/sugerencias preparados sin abrir ni enviar nada.
- Regresiones ejecutadas antes de corregir: los nombres de emojis superaban el presupuesto UTF-16 y anchura de vídeo cero eliminaba resoluciones. Corregidas y pruebas verdes. Estos dos hallazgos pertenecen al port Windows; no se cambió Android.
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
- V3: QuickJS-NG 0.18.0 MIT verificado, 1 873 152 bytes. Caso real de metadatos: 33 formatos sin intérprete, 39 con QuickJS y resolución JS confirmada en el log; Node detectado pero agotó el presupuesto de 40 s durante peticiones API. La primera prueba con cliente web forzado solo devolvió imágenes y no cuenta como extracción multimedia. Ver `docs/evidence/V3.md`.
- El ejecutor limita TEMP/TMP a una carpeta comprobada dentro del trabajo privado, con prueba roja y luego verde; no cambia el entorno de Windows. Cola configura QuickJS explícito cuando está presente y desactiva componentes remotos. La configuración de recursos incluye los cinco motores; instalador anterior de cuatro aún pendiente de regenerar.
- Notas de versión: los veinte casos Kotlin, incluidos 21 vectores de variantes, anidado, texto sin marcas sueltas y límites explícitos. Errores de red/sesión/portada/límite de solicitudes, saneado de logs (rutas, credenciales y consultas) y tamaño UTF-8 comprobados. Mensajes del backend disponibles en EN/ES.
- `tools/verify-updater.mjs`: prueba con el actualizador oficial 2.14.1 y runtime simulado de Tauri correcta: firma buena aceptada; firma mala, hash malo, descarga cortada y sustitución de versión firmada rechazados. Clave solo de prueba; cero ventanas e instalaciones. Evidencia `spikes/evidence/updater.json`.
- Diario de publicación comprobado: propiedad registrada antes de mover el archivo final, recuperación tras perder el último guardado del historial, identidad de archivo de Windows más hash completo. No se adopta un archivo preexistente de contenido idéntico. Datos de versión futura rechazados sin degradarlos a backup. Regresiones primero rojas y después verdes.

## Pendiente por hito

| Hito | Estado y criterio todavía pendiente |
| --- | --- |
| M1 | Parcial: V1 visual; V2 integración de instancia/protocolo/bandeja/avisos y ventana/instalación/rendimiento; vías de sesión V5 y avisos/licencias V6. V3 recomendado con evidencia y límites; firma de prueba V4 comprobada. |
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
- Una pasada detectó colisión entre carpetas de pruebas basadas solo en hora: tres pruebas habían creado dos carpetas. Se añadió contador atómico y creación exclusiva a todos los fixtures afectados. La pasada completa posterior, incluida compilación release, pasó. No fue una sobrescritura de archivos del usuario por la cola.

## Siguiente trabajo ejecutable

Completar módulos puros con vectores de Android, reforzar perfiles y adaptar motor/almacenes; después conectar funciones a comandos/UI y continuar M7–M9. Revisar el intercambio de Claude antes de cada bloque grande. Las dos reanudaciones solicitadas ya están programadas.
