# M8 · Avisos de los motores que se incluyen en el instalador

2026-11-19. Se añadieron cinco avisos a los recursos de la receta NSIS. El aviso de FFmpeg se extrajo en memoria del archivo de la versión fijada, después de verificar el SHA-256 de ese archivo, y coincidió byte por byte con la copia local previa. Los dos avisos de yt-dlp se obtuvieron de la API oficial de GitHub en la etiqueta fijada. Para gallery-dl y QuickJS se reutilizaron los avisos oficiales guardados durante la verificación inicial de los motores. La prueba de empaquetado verifica en cada caso el nombre de archivo y su huella.

| Componente | Avisos incluidos en la receta | Fuente |
| --- | --- | --- |
| FFmpeg y FFprobe 9.0.2 essentials | `ffmpeg-9.0.2-essentials-LICENSE.txt` | [Archivo de la versión](https://github.com/GyanD/codexffmpeg/releases/tag/9.0.2) |
| gallery-dl 1.32.20 | `gallery-dl-1.32.20-LICENSE.txt` | [Aviso fijado](https://codeberg.org/mikf/gallery-dl/src/tag/v1.32.20/LICENSE) |
| QuickJS-NG 0.18.0 | `quickjs-ng-0.18.0-MIT.txt` | [Aviso fijado](https://github.com/quickjs-ng/quickjs/blob/v0.18.0/LICENSE) |
| yt-dlp 2026.10.26 | `yt-dlp-2026.10.26-Unlicense.txt` y `yt-dlp-2026.10.26-THIRD-PARTY-LICENSES.txt` | [Aviso de origen](https://github.com/yt-dlp/yt-dlp/blob/2026.10.26/LICENSE), [aviso de terceros](https://github.com/yt-dlp/yt-dlp/blob/2026.10.26/THIRD_PARTY_LICENSES.txt) |

El proveedor distingue la licencia Unlicense del código de yt-dlp y la GPLv3+ del ejecutable agrupado. Queda por establecer la oferta o el acceso al código fuente correspondiente de los binarios que lo requieran y cotejar las bibliotecas incluidas y sus avisos. También queda verificar los recursos dentro del nuevo instalador. M8 y M9 siguen abiertos. [Sección de licencias de la versión fijada](https://github.com/yt-dlp/yt-dlp/blob/2026.10.26/README.md#licensing).
