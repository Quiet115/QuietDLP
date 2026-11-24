# M3/M5 · Opciones de audio

Comprobado el 2026-11-17, 04:12 Bogotá. Fuentes leídas: `AudioOptions.kt`, sus ocho casos, `QualityLevelTest` y `DownloadModeTest`. El núcleo ya contenía once formatos/tasas, pero el formulario solo elegía formato y fijaba MP3 a 192.

Rust ahora expone los grupos ordenados mediante snapshot, sin argumentos del motor. El formulario muestra las once elecciones con sus tasas explícitas, grupo de calidad y explicación EN/ES. M4A sigue siendo la selección inicial; los argumentos conservan la pista M4A si está disponible. Una selección MP3 320/192/128 u Opus 192/128/64 conserva su tasa al construir `Quality`, sin sustituirla por la de otro ajuste. El control de altura de vídeo no aparece al elegir audio. Entrada propia en Funciones.

Vector sintético `audio-options.json` con las once opciones y los textos ingleses de Android; textos visibles en recursos de ambos idiomas. Dos pruebas Rust nuevas comprueban grupos sin huecos, orden por tasa, identificadores únicos, búsqueda y flags. Una prueba UI comprueba grupos, etiquetas/hints, unicidad, traducciones y tasa exacta al preparar cada elección. Los fallbacks de audio/migración y etiquetas de Quality se mantienen en `selection_test` y `names_test`. No se trasladaron hints ingleses a un modelo de UI sin traducción.

Pruebas iniciales fallaron por API ausente y pasaron tras añadirla. `tools/check.ps1 -Shell`: 174 Rust núcleo/motor, 12 nativas, 32 UI y nueve herramientas, formato/Clippy/sintaxis/release/PE correctos. La aserción adicional de unicidad de etiquetas pasó después en la prueba de modelo. No se abrió ventana ni se ejecutaron todavía estas once descargas con motores reales. La distinción completa de controles Simple/Avanzado sigue pendiente; no cierra M3/M5.

## Selector en Windows

El 24 de noviembre, en la compilación `fa9ea60c…c7e3f`, la ventana abrió un enlace con el formato Opus a 128 kb/s que traía el perfil de prueba. En Avanzado, el selector presentó los once formatos y tasas. Con el teclado elegí ALAC. Al cambiar la calidad predeterminada a «Preguntar cada vez», el enlace abierto conservó ALAC. En Simple, el selector ofreció Alta, Media y Baja y pude elegir Baja.

Al reabrir con un enlace diferente, Simple mostró la calidad Alta de vídeo y la indicación de revisar la calidad antes de descargar. Elegí Media con el teclado. En otra copia con 720p guardado, Avanzado abrió a 720p y me permitió elegir 1080p. Otro enlace recuperó 720p. Los ajustes se conservaron y la carpeta de salidas quedó vacía. Los once códecs ya se comprobaron por separado con los motores fijados. Registros `spikes/evidence/m5-quality-native-window-20261124.json` y `spikes/evidence/m5-quality-native-video-20261124.json`. [Audio con motores reales](M4-AUDIO-REAL.md).
