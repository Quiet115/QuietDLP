# M6 · Perfil de ajustes

## Exportar

2026-11-19. En Ajustes → Perfil de ajustes puedes guardar tus preferencias en un JSON. Buscar «perfil», «profile», «exportar» o «export» lleva al mismo apartado en Simple y Avanzado, en español e inglés.

La app toma una copia de los ajustes validados al abrir el selector de Windows. Exporta solo los campos admitidos por el formato portable 1. Sincroniza un archivo temporal en la carpeta elegida antes de moverlo al destino. Si ya hay un archivo con ese nombre, lo conserva y pide otro. Cancelar el selector descarta la exportación.

La prueba de almacenamiento reabrió el JSON y cotejó el idioma, el límite de descargas simultáneas y el ajuste de actualizaciones. Verificó que el identificador sintético del sitio y la carpeta local quedaban fuera. Un segundo guardado y la elección de una extensión inválida preservaron los dos archivos existentes. La prueba de búsqueda falló antes de añadir el apartado al registro y pasó después.

La copia aislada en español guardó `test-data/local-consent-gui-20261119/profile-export-proof-20261119.json` y anunció «Perfil de ajustes guardado». El archivo usa el formato 1, identifica Windows y contiene 25 claves admitidas. Cotejé el idioma y la comprobación automática del motor con los datos de prueba. Su SHA-256 es `c2a9e64b5a8d81449aeb8719ff8279c0952e71f71e78425433d359767c2f675e`.

Pasaron 541 pruebas, formato, Clippy, compilación release e inspección PE. Corregí después la etiqueta duplicada en el buscador. Comprobé la etiqueta en Windows y cancelé un segundo guardado. La carpeta de ensayo conservó los dos JSON que ya tenía.

## Importar ajustes

«Importar ajustes» acepta JSON de hasta 8 MB. La vista previa cuenta los cambios por sección y calcula los valores predeterminados para los ajustes que faltan. Si el archivo tiene historial o páginas seguidas, el diálogo cuenta esas entradas. La restauración conjunta sigue pendiente.

Las pruebas con almacenes aislados comprobaron que la vista previa deja el disco intacto y que la app aplica el contenido revisado aunque luego se sustituya el archivo. Cancelar descarta los cambios y un ajuste modificado durante la revisión obliga a abrir el perfil otra vez. Un fallo de escritura conserva los ajustes anteriores. También probé el archivo dañado, el UTF-8 inválido, la versión futura, el archivo ausente y el límite de tamaño. La búsqueda y los recuentos del diálogo pasaron en ambos idiomas.

Pasaron 546 pruebas automatizadas, formato y Clippy. Windows denegó a Cargo la sustitución de `target/release/quietdlp-desktop.exe` mientras seguía abierta la copia anterior. La compilación inicial pasó la inspección PE desde su carpeta de compilación. Log `spikes/evidence/m6-settings-profile-import-final.log`.

Tras cerrar esa copia, `tools/check.ps1 -Shell` dejó el nuevo ejecutable en su ruta habitual. Pasaron 547 pruebas, formato, Clippy y la inspección PE. El ejecutable del recorrido tiene SHA-256 `4fec3532c1bb553f62cc026018ea229ee794552dad7937711c6ff8022b436bc4`. Log `spikes/evidence/m5-m6-follow-up-20261119.log`.

En el ensayo Windows aislado, el diálogo en español mostró un cambio en Cola y red, una entrada histórica y dos omitidas. Cancelé con Enter y el archivo de ajustes conservó el SHA-256 anterior. Volví a abrir el perfil y confirmé con Tab y Enter. La ventana anunció «Ajustes importados» y guardó el límite de cinco descargas simultáneas, antes tres. El respaldo conservó los ajustes previos. Cotejé el idioma, los dos interruptores de actualización y la ausencia de un almacén nuevo de historial o seguidos. La restauración conjunta queda pendiente.

El diálogo de prueba mostró «1 entradas». Cambié ambos idiomas para mostrar los recuentos entre paréntesis, con los mismos tres valores. Pasaron las 113 pruebas de interfaz con el texto nuevo. El recorrido en ventana usó el texto anterior.

## Perfil de Android con paletas que Windows aún no muestra

Un perfil sintético con el valor `wallpaper` y una paleta personal reproducía el error `profile_import_invalid`. La importación reconoce esas selecciones y usa la paleta predeterminada de QuietDLP. Conserva la definición de la paleta personal en los ajustes portables. Si sustituye una selección, avisa en la vista previa.

La regresión confirmó la sustitución de dos selecciones, la conservación de la paleta clara compatible y el guardado del idioma y el límite de descargas. El caso de un límite inválido sigue rechazado. Pasaron 548 pruebas, formato, Clippy, compilación e inspección PE. Queda repetir el perfil Android sintético en la ventana. Logs `spikes/evidence/m6-android-palette-red-20261119.log` y `spikes/evidence/m6-android-palette-check-20261119.log`.

## Paletas personales en Windows · 2026-11-20

QuietDLP muestra las paletas personales importadas en los selectores de Apariencia. El núcleo comprueba que un mismo color de texto alcance contraste de 4,5 a 1 tanto en el fondo como en la superficie. Si hace falta, ajusta el acento hacia el color del texto para los enlaces y el foco. Las definiciones originales se conservan en el perfil. Si una selección no puede mostrarse o pertenece al modo incorrecto, la vista previa avisa y la app usa la paleta predeterminada de ese modo.

En la ventana aislada en español, importé tres paletas sintéticas. QuietDLP aplicó Día de prueba y sustituyó la selección oscura incompatible por Obsidian. En Apariencia elegí Noche de prueba para el modo oscuro y activé el seguimiento del tema de Windows. La ventana aplicó esa paleta y la mantuvo al reabrir. Exporté las tres definiciones y cotejé los identificadores elegidos y los bytes del archivo original.

En una segunda carpeta de datos limpia, la revisión apareció en inglés. Confirmé la importación de la exportación anterior. Se restauraron el español, las dos paletas del sistema y la selección manual. El archivo importado conservó su SHA-256. La segunda copia cerró con código cero, sin crear historial ni seguidos.

La prueba que cargaba las paletas personales falló antes del cambio. Pasaron 380 pruebas de núcleo y motor, 47 nativas, 126 de interfaz y 21 de herramientas. Compilación e inspección PE correctas. SHA-256 del release `91046b3ebfddde5996af5659e04f070a24e73d43f8e40d80bfbdaf58ec46393e`. Registros `spikes/evidence/m6-personal-palettes-red-20261120.log`, `spikes/evidence/m6-personal-palettes-full-20261120.log`, `spikes/evidence/m6-personal-palettes-window-20261120.json` y `spikes/evidence/m6-personal-palettes-roundtrip-20261120.json`. Quedan el editor de paletas, la prueba desde un instalador limpio y la restauración de historial y seguidos.
