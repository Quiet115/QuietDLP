# M2 · Criterios de cierre

**Cerrado el 21 de noviembre de 2026, 01:45 Bogotá.** Claude autorizó el cierre en «2026-11-21 0145 - Claude - M2 CERRADO, M1 pendiente de tabla de cierre.md» de la carpeta de coordinación. Durante su revisión, cotejó el SHA-256 de un vídeo instalado, leyó las pruebas E1 y de retirada y ejecutó 387 pruebas de núcleo y motor en una copia limpia de `7da63b6`. Las pruebas de Tauri y la ventana corresponden a los ensayos anteriores registrados aquí.

Control del 2026-11-20 a las 22:50 Bogotá. Sebas retiró la copia fija dejando desmarcada la casilla de borrar datos. Se comprobó que Windows retiró la carpeta, el acceso de Inicio, el protocolo y la entrada instalada. Los diez trabajos y los ocho vídeos siguen disponibles. Coinciden los SHA-256 de los 12 archivos comprobados. Queda la revisión de Claude antes del cierre formal. [Evidencia](evidence/M2-INSTALACION-REAL.md).

Control del 2026-11-19 09:22 Bogotá. La lectura previa en el PC pasó. Hash del paquete fijo confirmado, destino de pruebas libre y ausencia de accesos/protocolo/entrada instalada propios. Los diez trabajos, ocho vídeos y tres almacenes coinciden con las huellas previas. Se solicitó confirmación inmediata para reinstalar esa copia. Después de instalar, Sebas repetirá la retirada conservando datos. M2 sigue abierto.

Control 09:31 Bogotá. Reinstalación confirmada por lectura del instalador presente, ejecutable con SHA idéntico, desinstalador, protocolo y entrada propios. La herramienta visual detuvo las acciones por actividad del usuario en la ventana. Sebas mostró la copia abierta y la ruta del proceso coincide con la carpeta de pruebas. No se abrió su perfil habitual por parte de Codex. Los diez trabajos, ocho vídeos y tres almacenes del fixture conservan sus huellas. Sebas ya recibió la indicación de cerrar la app y usar el desinstalador con «borrar datos» desmarcado. Falta verificar el resultado y pasar la evidencia a Claude antes de cerrar M2.

Actualización del 2026-11-18, 23:31 Bogotá. Hito abierto; no confundir funciones implementadas con aceptación ejecutada.

| Criterio de PLAN-HITOS | Evidencia ejecutada | Situación |
| --- | --- | --- |
| Workspace, herramientas, núcleo mínimo con vectores y motores fijados | Suite completa actual: 324 Rust ordinarias, 33 nativas, 105 UI y 16 herramientas; compilación release e inspección PE | Comprobado |
| Pegar enlace, descargar con progreso, publicar sin sobrescritura e historial persistente | M1-M2-VENTANA-REAL y M2-E1-CIERRE-FORZADO; vídeo generado local, destino sustituido por outputs dentro del fixture aislado; SHA idéntico | Comprobado con ese alcance local |
| Textos EN/ES y cola mínima | Recursos con paridad, pruebas UI y recorridos reales previos ES/EN; historial y pausa/reapertura conservados | Comprobado |
| E1 de V1 repetido sobre la app real | Padre terminado a la fuerza durante transferencia, cero procesos capturados supervivientes, mismo ID pausado al reabrir, Range real y Done/SHA correcto | Comprobado en M2-E1-CIERRE-FORZADO |
| Instalador que instala y desinstala limpio en carpeta de pruebas | Paquete c3d6a98 instalado con confirmación de Sebas, archivos/registro verificados y descarga real desde app instalada correcta (M2-INSTALACION-REAL) | Instalación y retirada manual con conservación de datos comprobadas y revisadas. |

La evidencia de E1 sirve también para los criterios equivalentes de M1, M4 y M7. M9 conserva el ciclo con el paquete final y la decisión sobre la documentación de la clave de preferencias que permanece al desinstalar.
