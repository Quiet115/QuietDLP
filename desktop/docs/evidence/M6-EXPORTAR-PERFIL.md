# M6 · Perfil de ajustes

## Exportar

2026-11-19. En Ajustes → Perfil de ajustes puedes guardar tus preferencias en un JSON. Buscar «perfil», «profile», «exportar» o «export» lleva al mismo apartado en Simple y Avanzado, en español e inglés.

La app toma una copia de los ajustes validados al abrir el selector de Windows. Exporta solo los campos admitidos por el formato portable 1. Sincroniza un archivo temporal en la carpeta elegida antes de moverlo al destino. Si ya hay un archivo con ese nombre, lo conserva y pide otro. Cancelar el selector descarta la exportación.

La prueba de almacenamiento reabrió el JSON y cotejó el idioma, el límite de descargas simultáneas y el ajuste de actualizaciones. Verificó que el identificador sintético del sitio y la carpeta local quedaban fuera. Un segundo guardado y la elección de una extensión inválida preservaron los dos archivos existentes. La prueba de búsqueda falló antes de añadir el apartado al registro y pasó después.

La copia aislada en español guardó `test-data/local-consent-gui-20261119/profile-export-proof-20261119.json` y anunció «Perfil de ajustes guardado». El archivo usa el formato 1, identifica Windows y contiene 25 claves admitidas. Cotejé el idioma y la comprobación automática del motor con los datos de prueba. Su SHA-256 es `c2a9e64b5a8d81449aeb8719ff8279c0952e71f71e78425433d359767c2f675e`.

Pasaron 541 pruebas, formato, Clippy, compilación release e inspección PE. Corregí después la etiqueta duplicada en el buscador y pasaron las pruebas de interfaz. Quedan la comprobación de esa etiqueta en Windows y la cancelación desde el selector real.

## Importar ajustes

«Importar ajustes» acepta JSON de hasta 8 MB. La vista previa cuenta los cambios por sección y calcula los valores predeterminados para los ajustes que faltan. Si el archivo tiene historial o páginas seguidas, el diálogo cuenta esas entradas. La restauración conjunta sigue pendiente.

Las pruebas con almacenes aislados comprobaron que la vista previa deja el disco intacto y que la app aplica el contenido revisado aunque luego se sustituya el archivo. Cancelar descarta los cambios y un ajuste modificado durante la revisión obliga a abrir el perfil otra vez. Un fallo de escritura conserva los ajustes anteriores. También probé el archivo dañado, el UTF-8 inválido, la versión futura, el archivo ausente y el límite de tamaño. La búsqueda y los recuentos del diálogo pasaron en ambos idiomas.

Pasaron 546 pruebas automatizadas, formato y Clippy. El binario compilado pasó la inspección PE como x64 con manifiesto `asInvoker` y rutas largas. Windows denegó a Cargo la sustitución de `target/release/quietdlp-desktop.exe` mientras seguía abierta la copia anterior. El ejecutable de compilación tiene 21828608 bytes y SHA-256 `55c53725ba92b7ca795b11134ac30da59c5d817b658f2911c90859305feef092`. Queda probar la importación en la ventana de Windows. Log `spikes/evidence/m6-settings-profile-import-final.log`.
