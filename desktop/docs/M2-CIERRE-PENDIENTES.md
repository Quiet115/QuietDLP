# M2 · Criterios de cierre

Actualización del 2026-11-18, 22:25 Bogotá. Hito abierto; no confundir funciones implementadas con aceptación ejecutada.

| Criterio de PLAN-HITOS | Evidencia ejecutada | Situación |
| --- | --- | --- |
| Workspace, herramientas, núcleo mínimo con vectores y motores fijados | Suite completa actual: 324 Rust ordinarias, 33 nativas, 105 UI y 16 herramientas; compilación release e inspección PE | Comprobado |
| Pegar enlace, descargar con progreso, publicar sin sobrescritura e historial persistente | M1-M2-VENTANA-REAL y M2-E1-CIERRE-FORZADO; vídeo generado local, destino sustituido por outputs dentro del fixture aislado; SHA idéntico | Comprobado con ese alcance local |
| Textos EN/ES y cola mínima | Recursos con paridad, pruebas UI y recorridos reales previos ES/EN; historial y pausa/reapertura conservados | Comprobado |
| E1 de V1 repetido sobre la app real | Padre terminado a la fuerza durante transferencia, cero procesos capturados supervivientes, mismo ID pausado al reabrir, Range real y Done/SHA correcto | Comprobado en M2-E1-CIERRE-FORZADO |
| Instalador que instala y desinstala limpio en carpeta de pruebas | Paquete c3d6a98 instalado con confirmación de Sebas, archivos/registro verificados y descarga real desde app instalada correcta (M2-INSTALACION-REAL) | Instalación comprobada; desinstalación autorizada; apertura bloqueada por Computer Use, retirada manual solicitada y comprobación posterior pendiente |

Próximo trabajo: desinstalar la copia de prueba conservando los datos y comprobar la retirada de registros/archivos propios. Sebas confirmó; Computer Use bloqueó la apertura del desinstalador. Solicitada retirada manual y verificación posterior. No se abre otra función M4 para posponer este criterio. Los demás hitos permanecen abiertos salvo M3; la evidencia de E1 se comparte solo con sus criterios equivalentes de M1/M4/M7.
