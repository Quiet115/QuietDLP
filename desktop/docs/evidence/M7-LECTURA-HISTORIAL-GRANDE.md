# M7 · Lectura local de un almacén grande

2026-11-19, Bogotá. Se ejecutó explícitamente `five_thousand_history_sized_records_load_within_the_local_budget` sobre el binario de pruebas Windows del árbol usado en la reconstrucción M9. La prueba escribió 5.000 entradas sintéticas en un almacén versionado, volvió a abrirlas y comprobó la igualdad de todos los registros y la ausencia de recuperación desde el respaldo. La lectura tardó 97,4449 ms, dentro del presupuesto local de 500 ms que fija la prueba. El proceso completo terminó en 0,21 s. Evidencia `spikes/evidence/m7-storage-5000-20261119.log`.

La medida corresponde a lectura deserializada del almacén bajo un ensayo local. Quedan el arranque hasta una ventana usable, el recorrido de búsqueda y desplazamiento con ese historial en la aplicación, y el rendimiento con cinco trabajos concurrentes. La muestra de reposo de M1/V2 está en [la ficha de la instalación](M2-INSTALACION-REAL.md). M7 sigue abierto.
