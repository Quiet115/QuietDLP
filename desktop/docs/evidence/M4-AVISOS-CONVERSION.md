# M4 · Avisos de conversión según el original

Comprobado el 2026-11-17, 03:41 Bogotá. Al contrastar `ConvertTargetsTest`, se detectó que el controlador de Windows solo usaba las características del destino: no avisaba de recodificación con pérdida y ofrecía el aviso genérico sin pérdida incluso para un original FLAC.

Regresión de UI ejecutada primero: dos fallos por aviso ausente/inadecuado. Ahora Rust decide el aviso usando el códec devuelto por el sondeo local; el contenedor o la extensión no sustituyen esa información. La UI traduce un enum limitado. Se mantiene la advertencia de lentitud para recodificar vídeo y el límite de GIF. Once vectores compartidos cubren AAC/Vorbis, FLAC/ALAC/PCM, códec desconocido o ausente y destinos de vídeo.

`tools/check.ps1 -Shell` correcto: 172 Rust núcleo/motor, nueve nativas, 26 UI y siete herramientas; formato, Clippy, sintaxis, release y PE correctos. Sin dependencias ni ejecución del selector/ventana. Los casos usan metadatos sintéticos; el recorrido visual queda pendiente. No cierra M4/M5.
