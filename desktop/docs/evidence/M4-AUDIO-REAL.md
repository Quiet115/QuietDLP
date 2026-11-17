# M4 · Once opciones de audio con motores reales

Comprobado el 2026-11-17, 04:23 Bogotá. Clip AV sintético de cuatro segundos generado con los motores verificados. Servidor exclusivamente `127.0.0.1`; once trabajos por la cola, límite tres. Helper exige carpeta nueva bajo fixtures y verifica/retiene los cinco binarios del manifiesto. No usa ventanas, cuentas ni contenido externo.

La primera ejecución restringida falló al conectar al servidor local. La ejecución aprobada completó once trabajos, pero la comprobación de códec falló: ALAC había producido AAC. MP3 128/192/320 dio exactamente 128000/192000/320000 bit/s. La prueba detectó el contenido, no se basó en `.m4a`.

El [postprocesador de la versión fijada](https://github.com/yt-dlp/yt-dlp/blob/2026.10.26/yt_dlp/postprocessor/ffmpeg.py) sustituye las opciones específicas del códec al aplicar calidad; ALAC lleva allí una opción adicional. Esto explica el AAC observado. Se fuerza únicamente el codificador ALAC de ExtractAudio mediante un argumento fijo, usando el [mecanismo documentado de opciones del postprocesador](https://github.com/yt-dlp/yt-dlp/blob/2026.10.26/README.md#post-processing-options). No se modificó el binario ni Android.

Regresión de argumentos primero roja, luego verde; repetición real correcta a las 04:19: los once códecs esperados (incluido ALAC), once archivos distintos, duración con tolerancia 0,3 s, SHA/identidad y reapertura del historial correctos. AAC original y M4A conservan además todos los hashes SHA-256 de paquetes de audio, comprobado después con ffprobe sobre esos mismos resultados. Opus conserva la solicitud 64/128/192; no se afirma una tasa fija medida para su salida variable. Original SHA `2f8b04e03da64517414ad7d4a2b29afdc68a566887366d607c98bf8ec2486461`, sin cambios.

`tools/check.ps1 -Shell`: 175 Rust núcleo/motor, 12 nativas, 32 UI y nueve herramientas correctas; formato, Clippy de todos los targets, sintaxis, release y PE correctos. Evidencias ignoradas `audio-queue.json` y `alac-regression.json`. Sin recorrido visual ni cierre M4/M7.

Hallazgo adicional de lectura y disco: cada descarga completada conserva todavía su copia en `state/work`. Los temporales internos del proceso tienen registro propio, pero no hay aún contrato de propiedad/limpieza del directorio duradero del trabajo. Esta ficha no los borra ni afirma limpieza completa. Hace falta registrar la propiedad de trabajos nuevos antes de ejecutar, conservar pausados/diarios pendientes y retirar solo copias registradas después del commit final; no adoptar directorios anteriores sin registro.
