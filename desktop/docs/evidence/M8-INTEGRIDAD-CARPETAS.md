# M8 · Comprobación acotada de integridad

Comprobado el 2026-11-17, 04:36 Bogotá. Alcance: `VerifiedBinary`, `verification_file` y su uso por el bundle de la aplicación. Hipótesis investigada: renombrar una carpeta padre después de verificar el archivo y sustituir la ruta antes de ejecutarlo. No es un fallo demostrado.

Nueva prueba Windows con bytes ficticios que nunca se ejecutan, en carpeta nueva bajo fixtures. Con el handle verificado vivo, renombrar la carpeta del binario y la superior falla; la ruta conserva el SHA esperado. Al soltar el handle, ambos renombrados son posibles. Se comprueban los límites absolutos del fixture antes de los movimientos. La prueba existente cubre escritura, borrado y renombrado del propio archivo y rechazo de checksum.

Resultado: no se reprodujo la hipótesis en este equipo/volumen; no se cambió código productivo. No acredita otros sistemas de archivos, permisos adversarios, instalación, actualizador o revisión completa M8. Leídos flujo de rutas y referencias de revisión de archivos/cadena de suministro; no se declara análisis global ni ausencia de vulnerabilidades.

`tools/check.ps1` completo correcto: 176 Rust núcleo/motor, 34 UI y nueve herramientas, formato/Clippy/sintaxis. Sin `-Shell` nuevo: el anterior sigue con 175 Rust, 12 nativas y release/PE correctos. Sin dependencias ni datos reales.
