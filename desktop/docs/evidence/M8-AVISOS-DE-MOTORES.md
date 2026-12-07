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

La publicación v1.32.20 enlaza a Codeberg, donde están el ejecutable y sus sumas. Allí el tag apunta a `c3249c9f0d7bda3e097262389e0c1c4bb42d7181`. El tag de la copia de GitHub apunta a `26dfd4eea885577fef45e9b614538e5a7d24583a` y su receta difiere. Para la procedencia del ejecutable se usa Codeberg. [Publicación de Codeberg](https://codeberg.org/mikf/gallery-dl/releases/tag/v1.32.20) · [Publicación de GitHub](https://github.com/mikf/gallery-dl/releases/tag/v1.32.20) · [Ficha de PyPI](https://pypi.org/project/gallery-dl/1.32.20/).

Leí las cabeceras PE y la información de versión de siete DLL del contenedor, sin cargarlas. Las siete son AMD64 e incluyen CPython 3.14.8, OpenSSL 3.5.9, SQLite 3.50.4 y dos DLL de Visual C++ 14.51.36247.0. La DLL de libffi carece de ese campo. Se registraron las huellas y las importaciones declaradas. El cargador exterior también es AMD64. La prueba del arranque de la galería en Windows limpio y la revisión de avisos de estos binarios siguen pendientes.

Registro `spikes/evidence/m8-gallery-runtime-20261121.json`.

El 29 de noviembre cotejé esas DLL con el paquete oficial embebible x64 de Python 3.14.8. El ZIP tiene SHA-256 `a93abe456ab01bd96d7a085b3cdb6566b3063f4241360d114142fbdb07f0a310`. Coinciden los bytes de `python314.dll`, `libcrypto-3.dll`, `libssl-3.dll`, `libffi-8.dll`, `VCRUNTIME140.dll` y `VCRUNTIME140_1.dll`. Su inventario identifica OpenSSL 3.5.9 y libffi 3.4.4. [Paquete oficial](https://www.python.org/downloads/release/python-3148/) · [Inventario SPDX](https://www.python.org/ftp/python/3.14.8/python-3.14.8-embed-amd64.zip.spdx.json).

La receta incluye el `LICENSE.txt` exacto del ZIP de Python, que también contiene el aviso de libffi, y el texto oficial de OpenSSL 3.5.9. Las pruebas cotejan el SHA-256 de ambos. En la salida de compilación los dos textos conservan los bytes de origen. Quedan el cotejo en la instalación y revisar las condiciones de redistribución de Visual C++ aplicables a QuietDLP. [Licencia de OpenSSL 3.5.9](https://github.com/openssl/openssl/blob/openssl-3.5.9/LICENSE.txt) · [Condiciones de Visual C++](https://learn.microsoft.com/cpp/windows/redistributing-visual-cpp-files).

La DLL de SQLite declara la versión 3.50.4. Su SHA-256 difiere de los dos binarios oficiales cotejados, el del ZIP de Python y el x64 publicado por SQLite. Frente al ZIP de Python, los 2.454 bytes que difieren pertenecen a los registros de depuración, el certificado, la suma del encabezado o la marca de tiempo COFF. Coincide el resto del archivo y ambos contienen el identificador de fuentes publicado para SQLite 3.50.4. El cotejo acredita el contenido de SQLite frente al paquete de Python, con las diferencias de metadatos registradas. [Versión de SQLite](https://www.sqlite.org/releaselog/3_50_4.html) · [Formato PE](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format) · [Declaración de dominio público de SQLite](https://www.sqlite.org/copyright.html).

La receta de Windows de Python fija `sqlite-3.50.4.0`, `libffi-3.4.4` y `openssl-3.5.9` como dependencias de fuentes. El proyecto SQLite de esa receta compila `sqlite3.c` con sus propias opciones. Esas referencias acotan el cotejo de fuentes del paquete de Python. [Dependencias fijadas](https://raw.githubusercontent.com/python/cpython/v3.14.8/PCbuild/get_externals.bat) · [Proyecto SQLite en Python 3.14.8](https://raw.githubusercontent.com/python/cpython/v3.14.8/PCbuild/sqlite3.vcxproj) · [Fuentes SQLite de Python](https://github.com/python/cpython-source-deps/tree/sqlite-3.50.4.0) · [Fuentes libffi de Python](https://github.com/python/cpython-source-deps/tree/libffi-3.4.4).

Registros `spikes/evidence/m8-gallery-cpython-casefolded-20261129.json`, `spikes/evidence/m8-gallery-sqlite-pe-metadata-20261129.json` y `spikes/evidence/m8-final-resources-20261129.json`. Los cotejos de SHA-256 inicial y de secciones están en `spikes/evidence/m8-gallery-sqlite-origin-20261129.json` y `spikes/evidence/m8-gallery-sqlite-pe-comparison-20261129.json`.

## Paquetes Python cotejados en gallery-dl

El 29 de noviembre cotejé cada archivo embebido de la tabla con los paquetes publicados en PyPI antes del 14 de noviembre. Verifiqué el SHA-256 de cada wheel frente a PyPI y comparé en memoria los archivos individuales. Los cinco avisos de la tabla se copiaron de los wheels que coincidieron y la prueba de empaquetado coteja el contenido y el destino de cada texto.

| Paquete | Coincidencias exactas | Aviso en el instalador |
| --- | --- | --- |
| Brotli 1.2.1 | Una extensión nativa | [Aviso](../licenses/gallery-dl-1.32.20-Brotli-1.2.1.txt) · [Wheel](https://pypi.org/project/Brotli/1.2.1/#files) |
| certifi 2026.10.23 | `cacert.pem`, el conjunto de certificados | [Aviso](../licenses/gallery-dl-1.32.20-certifi-2026.10.23.txt) · [Wheel](https://pypi.org/project/certifi/2026.10.23/#files) |
| charset-normalizer 3.5.2 | Dos extensiones nativas | [Aviso](../licenses/gallery-dl-1.32.20-charset-normalizer-3.5.2.txt) · [Wheel](https://pypi.org/project/charset-normalizer/3.5.2/#files) |
| pycryptodomex 3.24.1 | 42 extensiones nativas de `Cryptodome` | [Aviso](../licenses/gallery-dl-1.32.20-pycryptodomex-3.24.1.txt) · [Wheel](https://pypi.org/project/pycryptodomex/3.24.1/#files) |
| PyYAML 6.0.3 | Una extensión nativa | [Aviso](../licenses/gallery-dl-1.32.20-PyYAML-6.0.3.txt) · [Wheel](https://pypi.org/project/PyYAML/6.0.3/#files) |

El cotejo cubre 46 extensiones y un archivo de datos. Los módulos Python del archivo interno y las bibliotecas enlazadas dentro de las extensiones requieren su propia comprobación. Registro `spikes/evidence/m8-gallery-wheels-20261129.json`.

La lista `requirements/windows` del commit exacto de Codeberg tiene 26 paquetes fijados por versión y SHA-256. Los cinco paquetes cotejados byte por byte aparecen con esas versiones. El índice del ejecutable confirma los módulos de los 16 paquetes de ejecución. El ejecutable contiene además el cargador de PyInstaller, cuya sección de código coincide con `Windows-64bit-intel/run.exe` del wheel 6.22.3 fijado. Para los módulos Python, el cotejo identifica las versiones a partir de la receta y confirma su presencia por módulo. [Dependencias de Windows](https://codeberg.org/mikf/gallery-dl/src/commit/c3249c9f0d7bda3e097262389e0c1c4bb42d7181/requirements/windows) · [PyInstaller 6.22.3](https://pypi.org/project/pyinstaller/6.22.3/#files).

Cotejé diez paquetes del listado con los SHA-256 de Codeberg y PyPI. El [aviso conjunto](../licenses/gallery-dl-1.32.20-python-notices.txt) incorpora los textos de Jinja2, PySocks, Truststore, yt-dlp-ejs, PyInstaller y el `NOTICE` de Requests. Indica qué textos ya están en los avisos del yt-dlp independiente. El texto de licencia de yt-dlp 2026.10.21 coincide por SHA-256 con el de 2026.10.26. Los registros `spikes/evidence/m8-gallery-windows-py-lock-20261129.json` y `spikes/evidence/m8-gallery-pyinstaller-bootloader-20261129.json` conservan las versiones, las huellas y la comparación.

## Archivos de fuentes de los motores

Leí los tarballs de gallery-dl y yt-dlp en memoria y verifiqué las huellas publicadas. El de gallery-dl contiene 350 módulos fuente del motor, licencia y metadatos de empaquetado. Su SHA-256 coincide en Codeberg y PyPI. La receta de PyInstaller está en el tag de Codeberg. El de yt-dlp contiene 1.044 módulos fuente, licencia, Makefile y hooks de PyInstaller. Estos archivos acreditan las fuentes que publican los proyectos. Queda consolidar un inventario separado de fuentes, dependencias y recetas que correspondan a cada ejecutable redistribuido. [Fuentes de gallery-dl](https://codeberg.org/mikf/gallery-dl/releases/download/v1.32.20/gallery_dl-1.32.20.tar.gz) · [Receta Windows de gallery-dl](https://codeberg.org/mikf/gallery-dl/src/tag/v1.32.20/scripts/pyinstaller.py) · [Fuentes de yt-dlp](https://github.com/yt-dlp/yt-dlp/releases/download/2026.10.26/yt-dlp.tar.gz).

La publicación de Gyan enlaza la revisión de FFmpeg `946fcce07b6dcd0331c8cc609192aeff5e1924f8`. Las descargas adjuntas de 9.0.2 son variantes binarias. El archivo Essentials verificado aporta la licencia, el inventario de versiones y los ejecutables. Quedan localizar la receta y los parches de esa compilación, así como las fuentes exactas de las bibliotecas estáticas. [Publicación de Gyan](https://github.com/GyanD/codexffmpeg/releases/tag/9.0.2) · [Revisión de FFmpeg](https://github.com/FFmpeg/FFmpeg/commit/946fcce07b6dcd0331c8cc609192aeff5e1924f8).

Registro `spikes/evidence/m8-engine-source-archives-20261129.json`.

30 de noviembre. Verifiqué la firma OpenPGP del tarball oficial de FFmpeg 9.0.2 con la huella publicada `FCF986EA15E6E293A5644F10B4322F04D67658D8` en un llavero temporal. El SHA-256 del tarball es `8c3850283eb25fa026482078a04051e0be17347b09ef81a0849bec15a96e002e`. La etiqueta `n9.0.2` resuelve al mismo commit que cita Gyan. El tarball contiene `configure`, `Makefile` y `COPYING.GPLv3`. La huella de ese último archivo coincide con la del aviso del paquete Essentials que incluye la receta de QuietDLP. Quedan la receta y los parches de Windows de Gyan, junto con las fuentes exactas de sus bibliotecas estáticas. Registro `spikes/evidence/m8-ffmpeg-signed-source-20261130.json`. [Fuentes firmadas](https://ffmpeg.org/releases/ffmpeg-9.0.2.tar.xz) · [Verificación de FFmpeg](https://ffmpeg.org/download.html#releases).

También cotejé los archivos de fuentes publicados de certifi 2026.10.23, Mutagen 1.48.1, PyInstaller 6.22.3, yt-dlp-ejs 0.8.0 y el yt-dlp 2026.10.21 embebido. Pasaron los cinco SHA-256 de PyPI. El tarball de PyInstaller incluye el código del cargador y el de EJS incluye JavaScript. El de certifi contiene el conjunto de certificados. Registro `spikes/evidence/m8-gallery-module-source-downloads-20261129.json`.

El FFmpeg fijado declara GnuTLS en sus opciones de compilación y contiene los identificadores `GnuTLS 3.8.13` y `gnutls-3.8.13`. El tarball oficial de GnuTLS 3.8.13 pasó sus dos firmas OpenPGP. Copié `COPYING.LESSERv2` a la receta de empaquetado y fijé su SHA-256 en la prueba de avisos. El mismo FFmpeg contiene el marcador de desarrollo `zlib-ng 2.3.90`, que no identifica un commit concreto. Quedan cotejar la configuración y los parches estáticos de Gyan. Registro `spikes/evidence/m8-gnutls-signed-source-20261130.json`. [GnuTLS 3.8.13](https://lists.gnutls.org/pipermail/gnutls-help/2026-April/004922.html) · [zlib-ng](https://github.com/zlib-ng/zlib-ng/blob/develop/zlib-ng.h.in).

5 de diciembre. Volví a cotejar el archivo Essentials 7z fijado. Su SHA-256 coincide con el publicado y su índice de 49 entradas incluye los binarios y su documentación. No contiene archivos de receta o parches. El binario local confirma GPL, versión 3, GnuTLS y habilitación de x264, x265, MP3, Opus, Vorbis y WebP. El proveedor ofrece un canal para consultas sobre sus compilaciones. Una alternativa para evaluar es compilar desde una revisión fijada del proyecto FFmpeg-Builds, que publica sus recetas por biblioteca, parches y perfiles. Cambiar de distribución exigiría comprobar de nuevo los formatos, el tamaño y el conjunto de fuentes y licencias de la salida que se vaya a publicar. [Activos de Essentials 9.0.2](https://github.com/GyanD/codexffmpeg/releases/expanded_assets/9.0.2) · [Proveedor](https://www.gyan.dev/ffmpeg/builds/#notes) · [Recetas de FFmpeg-Builds](https://github.com/FFmpeg-Builds/FFmpeg-Builds#how-to-make-a-build).

## Redistribución de Visual C++

30 de noviembre. Las DLL embebidas `vcruntime140.dll` y `vcruntime140_1.dll` tienen versión 14.51.36247.0, coinciden con las del paquete oficial de Python y Windows validó sus firmas Authenticode de Microsoft. Se leyeron en un directorio temporal que se retiró tras el cotejo. Registro `spikes/evidence/m8-gallery-msvc-authenticode-20261130.json`.

Microsoft distingue el acuerdo de instalación y uso del runtime de los permisos de redistribución del código de Visual Studio. Los términos de Community 2026 prevén que el desarrollador autorizado pueda permitir a sus distribuidores incluir el código con la aplicación, sujeto a las condiciones de distribución. La lista REDIST describe los archivos que pueden distribuirse bajo esos términos. Queda confirmar qué permiso ampara la distribución de estas DLL concretas a través del ejecutable de gallery-dl que empaqueta QuietDLP. [Términos del runtime](https://visualstudio.microsoft.com/license-terms/vs2026-ga-visualcpp-v14-redist-runtime/) · [Términos de Community 2026](https://visualstudio.microsoft.com/license-terms/vs2026-ga-community/) · [Lista REDIST](https://learn.microsoft.com/en-us/visualstudio/releases/2026/redistribution).
