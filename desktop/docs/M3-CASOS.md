# M3 · Casos puros de Android

Comprobado el 2026-11-17, 03:32 Bogotá. Este registro distingue las pruebas portadas de la integración en la aplicación. No cierra M3 ni acredita recorridos de interfaz.

## Subtítulos

Fuente leída: `Subtitles.kt` y los 15 casos de `SubtitlesTest.kt`. Tres pruebas agrupadas en `core/qdlp-core/tests/subtitles_test.rs`, con datos en `spec/vectors/subtitles.json`, ejercitan:

- Orden manual primero; exclusión de chat y pistas vacías; selección de originales automáticos cuando existen y de todos los automáticos si no hay originales.
- Ausencia de pistas, etiquetas regionales, nombre no vacío para códigos desconocidos y sufijo automático.
- Preferencias recordadas disponibles, idioma del dispositivo, inglés y ausencia de coincidencias; preferencia por pista manual y extracción del idioma regional.
- Codificación y lectura de la selección, entradas inválidas, flags exactos de incrustación o archivo separado, contenedor MKV y defaults sin selección.

Se añadieron adaptadores puros para selección opcional, extensiones de subtítulos y etiqueta automática. La primera ejecución falló por las API ausentes; después pasó. Android usa nombres de idioma en inglés. Rust reconoce doce idiomas y usa el nombre del sitio/código como alternativa: no se ha portado todo el catálogo de `Locale`. No hay todavía descarga de subtítulos conectada al motor o a la interfaz.

## SponsorBlock y capítulos

Fuente leída: `SponsorBlock.kt` y sus 11 casos. Dos pruebas agrupadas en `tests/sponsor_test.rs`, con `spec/vectors/sponsor.json`, comprueban defaults, categorías conocidas sin duplicados y orden estable, serialización y rechazo de selecciones inválidas, fallback de modos, flags de quitar/marcar, incrustación una sola vez, plantilla exacta al dividir y clasificación de archivos de capítulos. Los límites de host admitido se ejercitan además en `tests/options_test.rs`.

Se añadieron constantes de categorías predeterminadas y adaptación de modos ausentes/desconocidos. Regresión inicial por las API ausentes y ejecución posterior correctas. No se hicieron solicitudes a servicios ni se conectó la publicación de múltiples capítulos al motor.

## Preferencias portables

Fuente leída: `PortableSettings.kt` y sus dos casos de tipos y copia completa. `spec/vectors/portable-settings.json` contiene valores sintéticos tomados de los literales de prueba, nunca preferencias del usuario: 42 campos comunes aplicables y cuatro de Windows. `complete_android_typed_snapshot_keeps_every_applicable_field_and_declared_type` comprueba las 46 claves, sus tipos y que exportar/importar conserva todos los valores. Pasó con el código de perfiles existente. Las exclusiones del teléfono y la vista previa/restauración se detallan en `M3-PERFILES.md`.

## Verificación ejecutada y límites

`tools/check.ps1` completo: 171 pruebas Rust de núcleo/motor, 25 UI y siete herramientas correctas; formato, Clippy y sintaxis JS correctos. Esta tanda no ejecutó `-Shell`: la última comprobación de aplicación nativa sigue siendo la anterior, con ocho pruebas nativas y 165 de núcleo/motor. No cambia dependencias, Android, datos de usuario, instalador ni aceptación de hitos. Quedan por completar la matriz global de casos Kotlin y los módulos pendientes.

## Presentaciones y avisos (20:11 Bogotá)

Se completaron opciones/cálculo total de Slideshow y diez casos de temporizador/estado de actualización antes no representados por completo. Pruebas agrupadas y límites en `evidence/M3-PRESENTACION-Y-AVISOS.md`; check base: 190 Rust, 39 UI, 12 herramientas. No son funciones de ventana y no cierran la matriz global.

## Integración posterior (22:12 Bogotá)

Subtítulos dentro de MP4/MKV y capítulos dentro del vídeo ya conectados y probados con motores reales; ver evidence/M4-M5-SUBTITULOS-CAPITULOS.md. La afirmación anterior de ausencia de integración corresponde a las 03:32. Catálogo completo de idiomas, sidecars y división siguen pendientes.

## Catálogo Windows posterior (01:07 Bogotá)

La integración Windows ahora consulta el catálogo del sistema para nombres ingleses; el núcleo conserva un respaldo portátil. Idiomas/regiones y códigos inválidos comprobados en pruebas y ejemplo OS: evidence/M3-M4-IDIOMAS-SUBTITULOS.md. Corrige la limitación histórica de doce idiomas de la integración. Sidecars y división siguen pendientes.

## Auditoría global iniciada (2026-11-18 01:36 Bogotá)

M3-COBERTURA.md y spec/android-case-map.json conservan 320 casos de 45 clases con decisiones por caso, hashes y referencias. Esta tanda revisó 96: 47 portados, 42 adaptados y siete no aplicables; 224 siguen pendientes. El verificador estricto impide declarar cierre. Incluye corrección roja/verde del diagnóstico de espacio restante y ampliación de casos de nombres/medios.

## Métodos sin prueba Kotlin propia (06:02 Bogotá)

El inventario ya clasificado de 320 casos no sustituye comprobar métodos adicionales. UrlUtils aporta extracción inicial, ruta de vídeo individual, host, indicio de dominio y abreviación UTF-16; cuatro pruebas agrupadas rojas/verdes y control -Shell 240 Rust ordinarias/19 nativas/72 UI/12 herramientas correctos. evidence/M3-URLS-Y-PRESENTACION.md. Sin nueva integración UI ni cierre de M3.
