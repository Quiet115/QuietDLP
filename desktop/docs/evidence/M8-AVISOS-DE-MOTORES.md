# M8 · Avisos de los motores que se incluyen en el instalador

2026-11-19. Se añadieron cinco avisos a los recursos de la receta NSIS. El aviso de FFmpeg se extrajo en memoria del archivo de la versión fijada, después de verificar el SHA-256 de ese archivo, y coincidió byte por byte con la copia local previa. Los dos avisos de yt-dlp se obtuvieron de la API oficial de GitHub en la etiqueta fijada. Para gallery-dl y QuickJS se reutilizaron los avisos oficiales guardados durante la verificación inicial de los motores. La prueba de empaquetado verifica en cada caso el nombre de archivo y su huella.

| Componente | Avisos incluidos en la receta | Fuente |
| --- | --- | --- |
| FFmpeg y FFprobe 9.0.2 essentials | `ffmpeg-9.0.2-essentials-LICENSE.txt` | [Archivo de la versión](https://github.com/GyanD/codexffmpeg/releases/tag/9.0.2) |
| gallery-dl 1.32.20 | `gallery-dl-1.32.20-LICENSE.txt` | [Aviso fijado](https://codeberg.org/mikf/gallery-dl/src/tag/v1.32.20/LICENSE) |
| QuickJS-NG 0.18.0 | `quickjs-ng-0.18.0-MIT.txt` | [Aviso fijado](https://github.com/quickjs-ng/quickjs/blob/v0.18.0/LICENSE) |
| yt-dlp 2026.10.26 | `yt-dlp-2026.10.26-Unlicense.txt` y `yt-dlp-2026.10.26-THIRD-PARTY-LICENSES.txt` | [Aviso de origen](https://github.com/yt-dlp/yt-dlp/blob/2026.10.26/LICENSE), [aviso de terceros](https://github.com/yt-dlp/yt-dlp/blob/2026.10.26/THIRD_PARTY_LICENSES.txt) |

El proveedor distingue la licencia Unlicense del código de yt-dlp y la GPLv3+ del ejecutable agrupado. Queda por establecer la oferta o el acceso al código fuente correspondiente de los binarios que lo requieran y cotejar las bibliotecas incluidas y sus avisos. También queda verificar los recursos dentro del nuevo instalador. M8 y M9 siguen abiertos. [Sección de licencias de la versión fijada](https://github.com/yt-dlp/yt-dlp/blob/2026.10.26/README.md#licensing).

## Bibliotecas y avisos encontrados dentro de los binarios · 21 de noviembre

Cotejé los cuatro ejecutables con `spec/engines.json` antes de inspeccionarlos. FFmpeg y FFprobe declaran los mismos 58 indicadores de compilación, incluidos GPL, versión 3 y bibliotecas estáticas. La ficha del paquete de Gyan identifica la revisión de FFmpeg como `946fcce07b`. El inventario deja pendientes las revisiones exactas de las bibliotecas estáticas y cómo ofrecer sus fuentes con la distribución. [Paquete fijado](https://github.com/GyanD/codexffmpeg/releases/tag/9.0.2) · [Revisión de FFmpeg](https://github.com/FFmpeg/FFmpeg/commit/946fcce07b).

El índice PyInstaller de yt-dlp tiene 154 entradas. Su `THIRD_PARTY_LICENSES.txt` coincide íntegramente con el aviso que incorpora la receta de QuietDLP al normalizar los finales de línea. El binario también identifica las versiones de Python, OpenSSL y diez bibliotecas opcionales. El aviso ya contiene las secciones para estas bibliotecas y para Meriyah y Astring, incluidas con los guiones EJS. [Versión de yt-dlp](https://github.com/yt-dlp/yt-dlp/releases/tag/2026.10.26) · [EJS 0.8.0](https://github.com/yt-dlp/ejs/blob/0.8.0/LICENSE).

El índice exterior de gallery-dl tiene 106 entradas. Incluye Python, OpenSSL, PyCryptodome, Brotli, SQLite, certificados de certifi, el archivo interno `PYZ.pyz` y los avisos de MarkupSafe 3.0.4 y websockets 16.1.1. Los dos guiones EJS tienen los mismos SHA-256 que los incluidos en yt-dlp. Quedan completar la procedencia y los avisos de gallery-dl. [Formato de archivo PyInstaller](https://pyinstaller.org/en/stable/advanced-topics.html#inspecting-archives).

Extraje los textos de MarkupSafe y websockets del ejecutable verificado y los añadí a la receta. Una regresión mostró que faltaban antes de agregarlos y ahora coteja el destino y el SHA-256 de cada uno. Quedan la reconstrucción de la candidata y el cotejo de los archivos instalados.

La lectura del índice `PYZ.pyz` contó 1.934 módulos en gallery-dl y 1.574 en yt-dlp. El informe agrupa por paquete para que se puedan revisar los avisos. En gallery-dl aparecen, entre otros, Jinja2, MarkupSafe, PySocks, Truststore y PyYAML. El índice acredita la presencia del módulo. La versión exacta y el aviso de cada paquete requieren una fuente adicional cuando el ejecutable carece de esa metadata. Registro `spikes/evidence/m8-engine-module-inventory-20261121.json`. [Formato del índice](https://raw.githubusercontent.com/pyinstaller/pyinstaller/develop/PyInstaller/loader/pyimod01_archive.py).

Registros `spikes/evidence/m8-native-engine-build-inventory-20261121.json`, `spikes/evidence/m8-pyinstaller-components-20261121.json` y `spikes/evidence/m8-packaged-notice-hashes-20261121.json`.

La candidata reconstruida contiene los dos avisos extraídos de gallery-dl. El cotejo desde el instalador confirmó 1.503 bytes para MarkupSafe y 1.538 para websockets, con los SHA-256 de la prueba de empaquetado. Quedan cotejarlos después de instalar y resolver la procedencia y los avisos de las demás bibliotecas. [Reconstrucción y cotejo](M9-RECONSTRUCCION-20261119.md).

## Versiones declaradas por el paquete de FFmpeg

Extraje en memoria el README del paquete Essentials 9.0.2 ya cotejado. Su SHA-256 es `0342de6bb39dd421cbec2c00d89ad274b640d75ad3f2cab09ffd647ce2d8f949`. El proveedor identifica 37 versiones o revisiones, entre ellas x264 `v0.165.3223`, x265 `4.3-45-g116b875` y libwebp `v1.6.0-249-g1f34635`. FFmpeg reportó GCC 16.2.0 Rev3 de MSYS2. El archivo también enumera bibliotecas auxiliares sin versión en esa tabla, entre ellas GnuTLS, GMP, libxml2 y zlib. Quedan comprobar las fuentes, los parches y las versiones que faltan. [Paquete oficial](https://github.com/GyanD/codexffmpeg/releases/tag/9.0.2) · [Descripción de compilaciones de Gyan](https://www.gyan.dev/ffmpeg/builds/#changelog).

Registro `spikes/evidence/m8-ffmpeg-archive-versions-20261121.json`.

Codifiqué un fotograma sintético con cada códec para cotejar las revisiones. El flujo H.264 declara x264 r3223, `0480cb0`. El diagnóstico de HEVC declara `116b875`, que pude abrir en el repositorio de x265. También localicé la revisión `1f34635` de libwebp que indica el README. Queda cotejar los archivos de fuentes y los parches de compilación. [Proyecto x264](https://images.videolan.org/developers/x264.html) · [Revisión de x265](https://github.com/Multicorewareinc/x265/commit/116b875) · [Revisión de libwebp](https://github.com/webmproject/libwebp/commit/1f34635).

Registro `spikes/evidence/m8-ffmpeg-encoder-revisions-20261121.json`.

## Bibliotecas nativas de gallery-dl

El tag oficial v1.32.20 apunta al commit `26dfd4e`. El registro de PyPI distingue dependencias principales y opcionales. El inventario de la copia de Windows compara los componentes realmente presentes en el contenedor. [Tag del proveedor](https://github.com/mikf/gallery-dl/releases/tag/v1.32.20) · [Ficha de la versión en PyPI](https://pypi.org/project/gallery-dl/1.32.20/).

Leí las cabeceras PE y la información de versión de siete DLL del contenedor, sin cargarlas. Las siete son AMD64 e incluyen CPython 3.14.8, OpenSSL 3.5.9, SQLite 3.50.4 y dos DLL de Visual C++ 14.51.36247.0. La DLL de libffi carece de ese campo. Se registraron las huellas y las importaciones declaradas. El cargador exterior también es AMD64. La prueba del arranque de la galería en Windows limpio y la revisión de avisos de estos binarios siguen pendientes.

Registro `spikes/evidence/m8-gallery-runtime-20261121.json`.
