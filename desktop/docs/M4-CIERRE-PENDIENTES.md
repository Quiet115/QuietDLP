# M4 · Lista de cierre del motor y la cola

Revisión del 2026-11-18. M3 ya está cerrado; M4 es el único hito principal. Esta lista distingue pruebas ejecutadas de lecturas. No reemplaza PLAN/DESIGN ni declara completo lo parcial.

| Criterio del plan | Evidencia existente | Pendiente para cerrar |
| --- | --- | --- |
| Almacenes versionados, atómicos, backup y fallo de segunda escritura | storage_test, queue_test, pruebas nativas de ajustes; arranque y avisos en M4-ARRANQUE-DATOS | FollowStore ya probado (M4-ALMACEN-SEGUIDOS), aún sin instanciar en producción; transacción de restauración de perfiles; limpieza duradera y rutas acordadas con Claude |
| No perder backup al recuperar estructura dañada | Regresión nueva: guardar tras recuperación tipada no puede promover el principal inválido, tanto si se interrumpe como si termina | Corregido y suite completa verde: docs/evidence/M4-BACKUP-TIPADO.md |
| Procesos/motores fijos, capturas acotadas, Job Object, pausa/cancelar/cierre | process_test, verified_binary_test, gate_test; pruebas reales separadas y cancelación concurrente | Integrar gestor de versiones con transporte aprobado; no confundir fixture con cierre sobre ventana real |
| Cola/grupos, concurrencia, duplicados y reintento | queue_test, group_queue_test, group_order_test, retry_budget_test, network_queue_test; ensayos reales documentados | Integraciones de galería/seguimiento y acciones de archivos completas |
| Espacio desconocido/insuficiente antes de usar ambas ubicaciones | space_test, pruebas de cola/servicio; diagnóstico Unknown propio | Mantener regresiones al añadir nuevos trabajos multimedia |
| Archivos sin sobrescritura, identidad y recuperación | publication_test, identity_test, conversion_queue_test; huella completa y diario antes de publicar | Abrir/mostrar/copiar/Papelera desde historial con autorización exacta de propiedad; no borrar work sin contrato |
| Recorte, música/portada, conversión, subtítulos/capítulos | Ensayos reales generados en docs/evidence/M4-M5-RECORTE, MUSICA-PORTADA y SUBTITULOS-CAPITULOS; varios formatos comprobados | Subtítulos en archivos separados, capítulos partidos, presentación real de fotos+música, formatos/estados no integrados |
| gallery-dl, fotos/galerías, sesiones y claves | Binario fijado/verificado e incluido; modelos puros; DPAPI con bytes sintéticos y parser cookies | Ejecutor/cola/publicación de varios archivos y controles; importación/session store. Login en ventana sigue bloqueado |
| Seguir página: checker, intervalos, pendientes/contador/Nuevo, planificador | follow.rs y sus pruebas puras retienen 501 novedades con overflow explícito | Persistencia conjunta ya probada con fallos/reinicio (M4-ALMACEN-SEGUIDOS). Faltan sondeo/cancelación, entrega idempotente a cola, scheduler dentro de app y avisos/controles |
| Límite >500 sin descarte silencioso | Modelo puro probado; las listas/grupos >1000 tienen política separada | Disco/reinicio/fallo/concurrencia probados; faltan cola y aviso al usuario para páginas seguidas |
| check completo, informe, estado y revisión | Ejecutados por ficha; M3-CIERRE como hito anterior | Repetir al cerrar M4 completo, revisión de cola/archivos para Claude |

Bloqueos reales aplazados: GUI (no eludir), TLS nuevo sin aprobación, migración/layout y limpieza duradera sin contrato (M4-RUTAS-PENDIENTES). No bloquean almacenes y pruebas con datos sintéticos. Tras backup y persistencia de páginas seguidas comprobados, el siguiente trabajo independiente es la entrega idempotente a cola antes del sondeo/planificador. No se abre M5/M6 para añadir pantallas a una función todavía incompleta.
