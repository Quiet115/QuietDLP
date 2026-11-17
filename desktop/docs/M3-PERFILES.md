# M3 · Perfiles portables

Comprobado el 2026-11-16, 23:34 Bogotá. Fuente leída: `SettingsBackup.kt` y sus 31 casos `SettingsBackupTest.kt` de Android. Destino: `core/qdlp-core/src/profile.rs` y `tests/profile_test.rs` (16 pruebas, algunas agrupan varios casos).

| Casos Android | Evidencia Rust ejecutada |
| --- | --- |
| Round trip de ajustes; campos del dispositivo y claves desconocidas excluidos; tipos erróneos ignorados al importar | `settings_round_trip_and_import_types_match_android` |
| Lista sin claves del teléfono; secretos excluidos; cada ajuste pertenece a una pestaña | `every_portable_key_has_a_section_and_machine_keys_have_none`, `portable_settings_exclude_machine_keys_and_secrets` |
| Basura/otra app; secciones dañadas; formato no entero; versión futura | `invalid_envelopes_and_damaged_sections_never_yield_a_restore`, `newer_and_damaged_profiles_are_rejected` |
| Historial sin tareas activas; duplicados y acciones de archivo excluidos; fila inválida omitida; recuento de inválidos/duplicados; solo filas malas no impiden ajustes | `history_filters_active_exports_and_counts_every_omission`, `imported_history_never_authorizes_local_files_and_bad_rows_are_counted` |
| Origen de conversión y miniatura local no viajan; enlaces de historial inválidos omitidos pero seguimiento exige web | `conversion_paths_and_local_thumbnails_cannot_travel` |
| Seguimientos sin pendientes/errores | `followed_pages_export_without_machine_state_or_pending_work`, `followed_pages_cannot_smuggle_machine_paths_or_private_fields` |
| Exceso de bytes al importar; exceso de filas al exportar; exportación demasiado grande falla; 3000 filas caben | `byte_and_history_limits_never_produce_an_unimportable_copy` |
| Clave conocida con tipo erróneo al exportar falla; sin historial produce lista vacía; ajustes vacíos válidos; cadena enorme rechazada | `invalid_export_values_fail_and_absent_history_is_empty`, `settings_round_trip_and_import_types_match_android` |
| Perfil válido cuenta cambios; ajustes omitidos cuentan como vuelta al valor predeterminado | `preview_counts_changes_and_resets_by_section_as_android_does` |
| Restaurar resetea omitidos y conserva secretos/datos del equipo; perfil inválido no empieza a escribir | `restore_resets_omitted_preferences_without_touching_device_data`, validación anterior a producir un `Profile`; ninguna API de este núcleo escribe archivos |

Adaptaciones deliberadas: se rechaza el perfil completo si la envoltura no es válida, en vez de ofrecer decodificadores auxiliares que devuelven listas vacías. No se exportan `orientation`, `battery_hint_off` ni `folder_name`, según DESIGN §11. Las cuatro preferencias Windows se agrupan explícitamente: proxy en Sitios; red medida y velocidad en Cola; bandeja en Apariencia. Inglés implícito al restaurar, igual que Android. Ajustes no portables y extensiones desconocidas del almacén actual se conservan.

Extras Windows comprobados: límite de cadenas en UTF-16 sin contar emoji como una sola unidad, historial importado activo convertido a interrumpido, identificadores de seguimiento nuevos y originales no mutados durante la preparación. El plan de restauración vuelve a filtrar las preferencias, incluso si el consumidor alteró el objeto público después de validarlo.

`tools/check.ps1` correcto: 149 pruebas Rust de núcleo/motor, 22 UI, 4 política de publicación, formato, Clippy y sintaxis JS. Sin cambios de dependencias. No ejecutado en esta ficha: ventana, selector nativo, importación/exportación desde UI, guardado conjunto de historial/seguimientos/ajustes ni recuperación de una transacción entre esos almacenes. Esto es lógica pura preparada para una confirmación y escritura atómica posteriores; no se anuncia como función disponible ni cierra M3/M6.
