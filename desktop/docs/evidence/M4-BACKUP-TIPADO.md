# M4 · No perder la copia válida tras recuperar un almacén

Comprobado el 2026-11-18, 12:25 Bogotá. Fallo real reproducido en carpetas generadas dentro de test-data, sin leer datos del usuario.

Secuencia: guardar ajustes válidos; sustituir el principal por un envelope v1 con JSON legible pero de tipo incorrecto; recuperar Settings desde .bak; volver a guardar. AtomicStore comprobaba el principal como Value y promovía ese JSON inválido para Settings sobre el único backup válido. Si se interrumpía antes de reemplazar el principal, ambos archivos quedaban inutilizables para el lector tipado. Si el guardado terminaba, el backup quedaba mal y una corrupción posterior ya no se recuperaba.

Dos regresiones en storage_test.rs fallaron primero por pérdida de los bytes del backup: failed_save_after_typed_recovery_keeps_the_only_valid_backup y successful_save_after_typed_recovery_does_not_promote_an_invalid_primary. El fallo intermedio se inyecta mediante el punto de corte real de save_with, después de la preparación del backup y antes del reemplazo del principal; no es una prueba simulada del modelo.

Corrección: save/save_with requieren Serialize + DeserializeOwned y validan el principal con el mismo tipo T que se está guardando. Un principal de tipo incorrecto nunca desplaza el backup. Se lee una vez, en lugar de las dos comprobaciones anteriores. La versión futura sigue rechazándose antes de cualquier promoción; no se cambia el envelope ni el proceso atómico de temporal/sync/reemplazo. Las firmas compilan en todos los consumidores actuales: cola, ajustes, puntero de motores y diarios de publicación.

Resultado: ocho pruebas de almacén correctas; tools/check.ps1 -Shell completo con 257 Rust ordinarias, 20 nativas, 78 UI y 16 herramientas. Formato/Clippy, release x64/manifiesto/PE timestamp cero correctos. Logs ignorados m4-typed-backup-red.log, m4-typed-backup-green.log y m4-typed-backup-check.log.

Alcance: se valida estructura deserializable; reglas de dominio adicionales siguen siendo responsabilidad de cada servicio. No prueba todas las interrupciones posibles de Windows ni transacciones entre archivos. M4 sigue abierto; lista en docs/M4-CIERRE-PENDIENTES.md. M3 sigue cerrado, 1 de 9. Sin dependencias nuevas, interfaz, migración, instalación, borrado de datos reales, firma, push o publicación.
