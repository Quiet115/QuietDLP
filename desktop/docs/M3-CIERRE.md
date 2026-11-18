# M3 · Cierre del núcleo puro

Comprobado el 2026-11-18, 12:18 Bogotá. Rama codex/desktop. M3 cerrado conforme a DESIGN §3 y PLAN Fase 1; M1/M2 y M4–M9 siguen abiertos. El cierre acredita lógica pura y sus pruebas, no integración completa de las funciones ni uso de la ventana.

## Criterios ejecutados

- [x] Correspondencia de todos los módulos marcados Portar y de FolderName, añadido por PLAN.
- [x] Casos Kotlin contrastados, con adaptaciones y omisiones registradas en spec/android-case-map.json y docs/M3-COBERTURA.md.
- [x] Vectores JSON en spec/vectors consumidos por pruebas ejecutables; los casos literales existentes se conservan o se trasladan sin quitar sus aserciones.
- [x] Revisión de funciones fuera del corpus: URL/presentación, etiquetas, modos, portadas, clasificación MIME y umbral opcional de espacio.
- [x] tools/check.ps1 -Shell completo: 255 pruebas Rust ordinarias de núcleo/motor, 20 nativas, 78 UI y 16 herramientas. Formato, Clippy, sintaxis, release x64, manifiesto y PE con timestamp cero correctos.
- [x] ESTADO/PIPELINE e informe para Claude actualizados. La revisión de muestra de Claude se mantiene como revisión posterior en el modo continuo, sin inventar una aprobación recibida.

## Correspondencia por módulo

Rutas abreviadas: código en core/qdlp-core/src; pruebas en core/qdlp-core/tests; todos los JSON de la tabla en spec/vectors. MC = module-contracts.json, que complementa los vectores anteriores. Varias pruebas agrupan casos Kotlin; los recuentos de funciones de prueba no representan equivalencia uno a uno.

| Referencia Android | Núcleo Rust | Vectores | Pruebas ejecutadas |
| --- | --- | --- | --- |
| UrlUtils | input.rs | MC firstLinks/allLinks | input_test, errors_test |
| QualityLevel | selection.rs | selection.json | selection_test |
| AudioOptions | selection.rs | audio-options.json, selection.json | audio_test, selection_test |
| DownloadMode | selection.rs | selection.json, audio-options.json | selection_test, audio_test |
| Models | media.rs, history.rs | names.json labels, history.json | names_test, history_test |
| SiteRules | selection.rs | selection.json hosts | selection_test, site_settings_test |
| Duplicates | selection.rs, history.rs | selection.json equivalent, history.json | selection_test, history_test |
| PlaylistInfo | selection.rs | MC playlist | selection_test |
| FileNameTemplate | names.rs | names.json | names_test |
| FolderName | names.rs | MC folder | names_test |
| MusicNaming | options.rs | MC music | options_test |
| CoverOptions | options.rs | MC cover | options_test, module_contract_test |
| TrimRange | media.rs | trim.json | trim_test |
| Storyboard | processing.rs | processing.json | processing_test |
| Subtitles | options.rs, media.rs | subtitles.json, MC subtitleModes/mediaProbe | subtitles_test, options_test, media_probe_test, module_contract_test |
| SponsorBlock | options.rs | sponsor.json | sponsor_test, options_test |
| MediaProbe | media.rs | MC mediaProbe | media_probe_test |
| FfmpegOutput | processing.rs | processing.json | processing_test |
| ConvertTargets | processing.rs | conversion-warnings.json, local-media.json, MC mime | processing_test, local_media_test, module_contract_test |
| Slideshow | processing.rs, media.rs | processing.json | processing_test |
| ProfilePhoto | sites.rs | sites.json | sites_test |
| Follow: intervalo/diff/JSON | follow.rs | follow.json | follow_test, history_test, profile_test |
| HistoryJson | history.rs | history.json | history_test |
| HistoryGroups | history.rs | history.json | history_test |
| HistoryFilter | history.rs | history-search.json | history_test y pruebas del modelo de búsqueda UI |
| ConcurrencyGate | gate.rs | MC gate | gate_test |
| FreeSpace | gate.rs | MC spaceBounds/spaceMessages/spaceFormat | gate_test, module_contract_test |
| Errors*: friendly/network/rate/cover | errors.rs | errors.json | errors_test |
| ErrorLogText | errors.rs | MC errorEntries | errors_test |
| Feedback | feedback.rs | feedback.json | feedback_test |
| SettingsBackup | profile.rs | MC profile, profile-keys.json | profile_test |
| PortableSettings | profile.rs | portable-settings.json, profile-keys.json | profile_test |
| SettingsSearch | settings_search.rs | settings-search.json | settings_search_test |
| ReleaseNotes | notes.rs | release-notes.json (20 casos) | notes_test |
| Palettes/Theme: lógica de colores | palettes.rs | palettes.json | palettes_test |

## Casos de referencia y omisiones

El subconjunto del corpus correspondiente al núcleo puro exigido comprende 37 clases y 290 casos: 92 portados, 197 adaptados y uno no aplicable (Wallpaper, excluido por DESIGN §4). No quedan casos pendientes ni huecos en ese subconjunto. Selección reproducible sobre files de spec/android-case-map.json: excluir data/AppOrientationTest.kt, data/PermissionListTest.kt, data/StringsParityTest.kt, data/UpdateNoticeTimerTest.kt, data/UpdateOperationStateTest.kt, ui/SettingsIndexTest.kt, update/AppIdentityTest.kt y update/AppUpdaterTest.kt. Los diez casos de temporizador/estado de actualización y los de parser/identidad también están comprobados como extras, pero no se necesitan para inflar el alcance puro requerido.

El corpus global sigue con 320 casos: 94 portados, 216 adaptados, ocho no aplicables y dos huecos. Ambos huecos son descubrimiento/título de perfiles en el registro de Ajustes (M6). node tools/audit-android-cases.mjs verificó inventario, hashes de referencia y existencia de pruebas. Devuelve complete=false correctamente. Es verificador estructural: no ejecuta ni demuestra semántica; esa evidencia procede del contraste manual y de las pruebas anteriores. No se han reclasificado huecos como cumplidos para cerrar M3.

Adaptaciones conservadas y comprobadas:

- Los enums y null de Kotlin usan tipos Rust/Option. Models se distribuye entre calidad, historial portable y modelo operativo del motor. HistoryJson Android no persiste ETA ni el progreso transitorio: reconstruye progreso 100/0 al leer. El codec puro conserva esa regla; progreso fraccionario/ETA durante procesos pertenece a M4. Los helpers de etiqueta/resolución, conversión y actividad tienen aserciones propias.
- Nombres/cadenas cuentan UTF-16 donde corresponde; Windows protege reservados, extensión y longitud completa. Los argumentos son vectores planos. Funciones de conveniencia privadas o byId se representan mediante búsqueda tipada; no se exige una copia nominal de cada método Kotlin.
- Gate usa permisos RAII, límite 1–8 y liberación única; la espera cancelable y notificación son del motor. FreeSpace mantiene comparación firmada/umbral opcional del modelo, pero la puerta de producción tiene mínimo fijo 300 MiB y estado desconocido distinto. El formateador Windows recibe tamaños sin signo; el mensaje de espacio negativo se acota a cero, igual que la referencia.
- Portada disponible en vídeo y audio excepto WAV; nunca en fotos. Se conservaron conversiones/recorte cuadrado explícitos para ffmpeg Windows. Clasificar MIME no concede permiso para leer archivos.
- El modo de subtítulos desconocido/ausente vuelve a inside en el modelo. Decodificación de opciones ejecutables y códigos siguen siendo estrictas por seguridad. Modo archivo separado y capítulos partidos tienen lógica pura, pero todavía no publicación/controles completos en el producto (M4/M5).
- Extracción léxica de un primer enlace no valida origen. web_url valida antes de I/O; heurística de dominio y abreviación solo presentan texto, nunca autorizan cookies. Reglas de URL/sitio rechazan credenciales y falsos límites de host.
- Historial/perfiles dañados o de versión futura producen errores tipados, no listas vacías ni recorte silencioso. Se cuentan omisiones; importar rutas nunca autoriza archivos locales. El contrato portable y sus 31 casos se detallan en M3-PERFILES.md; transacciones/UI siguen M4/M6.
- Palettes conserva seis presets, HSV/hex, sugerencias, mezcla, contraste, roles, pares y propias. Wallpaper no aplica. Typography/Shapes/SideEffect de Compose son mecanismos Android, no lógica de colores omitida: interfaz Segoe UI/CSS y modo del sistema Windows quedan sujetos a M5/M6/M7. Las mejoras de contraste Windows se registran en evidencia previa; pruebas numéricas no sustituyen Narrator ni la ventana.
- ErrorLogText oculta también rutas y cabeceras privadas Windows; friendly errors entregan claves para recursos EN/ES. Los fallos de datos y límites se informan expresamente. No se ha modificado Android ni se afirma haber descubierto en esta tanda un defecto de Android.

## Última ficha y evidencias

Se añadieron helpers ausentes de disponibilidad de portada, modos de subtítulo, clasificación MIME y comparación de umbral. Tres pruebas agrupadas fallaron primero por APIs ausentes y después pasaron. El cambio de cover_arguments/can_convert delega en esos helpers sin variar su conducta. MC extrae entradas/salidas que antes estaban solo en Rust: música, carpeta, enlaces, sondeo, listas, registros, perfil, espacio y concurrencia. Las pruebas de argumentos, seguridad, límites y casos generados se conservan. Un error de edición en el encabezado de media_probe_test se corrigió antes de la verificación final; no fue un fallo del producto.

Logs locales ignorados: spikes/evidence/m3-contract-check.log, m3-vector-contracts.log, m3-closure-check.log y m3-closure-case-audit.json. El último check completo terminó con código 0. No se amplían pruebas sin cambios nuevos o una incertidumbre concreta.

## Siguiente hito

M4 es el siguiente foco único: inventariar sus criterios de cierre contra lo ya ejecutado y resolver una ficha de motor/cola por vez. GUI bloqueada, dependencia TLS no aprobada y contrato de limpieza de work pendientes se aplazan; no autorizan atajos. El instalador ccf0332 de 07:03 sigue siendo un snapshot anterior a historial/helpers actuales. Sin nueva dependencia, ventana, instalación, dispositivos, datos privados, clave real, push ni publicación.
