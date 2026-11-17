# M5 · Calidad en Simple y Avanzado

Comprobado el 2026-11-17, 04:29 Bogotá. Simple presenta Alta/Media/Baja para vídeo y audio; Avanzado conserva resoluciones y las once opciones de audio agrupadas. Al pasar a Simple, la elección detallada se adapta al nivel equivalente que define `QualityLevel`: M4A para Alta, MP3 192 para Media y MP3 128 para Baja. No queda activa una elección oculta detrás de otro texto.

La validación del sondeo también distingue nivel de resolución explícita. Media conserva su objetivo de 720 aunque la lista sondeada solo tenga 480; no cambia a Alta por ausencia de 720 exactos. Una resolución explícita de Avanzado que sale del menú vuelve a Mejor disponible, tanto tras el sondeo como al editar el enlace. Los ajustes usan los vectores del núcleo de Android; textos EN/ES en recursos.

Dos pruebas de modelo nuevas con fallo inicial por API ausente y ejecución posterior correcta: grupos/tasas y adaptación por nivel; alturas del sondeo/menú sin selección oculta. `tools/check.ps1 -Shell`: 175 Rust núcleo/motor, 12 nativas, 34 UI y nueve herramientas; formato, Clippy, sintaxis, release y PE correctos. No recorrido visual, teclado, lector de pantalla ni nueva medición de rendimiento. No cierra M5.
