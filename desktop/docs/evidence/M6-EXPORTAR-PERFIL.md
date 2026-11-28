# M6 · Perfil de ajustes

## Restauración de las colecciones · 21 de noviembre de 2026

En el diálogo de importación se puede aplicar solo los ajustes o programar la restauración del perfil completo. La segunda opción aplica los ajustes y añade el historial y las páginas seguidas al volver a abrir QuietDLP. Los registros añadidos al historial sirven de referencia. Conservan el estado, el medio y las opciones compatibles, sin rutas, permisos de archivo, grupos de trabajo ni reanudación. Cada página importada espera su primera revisión manual. Esa revisión toma las publicaciones existentes como punto de partida y solicita consentimiento si la dirección es local. Las páginas y los trabajos que ya existían conservan sus datos.

Una prueba nativa bloqueó el guardado de las páginas seguidas después de guardar el historial. Volvió a abrir ambos almacenes, retiró el bloqueo y comprobó que el reintento completaba la restauración sin duplicados. Conservó la preferencia local de prueba y la página que ya existía. Verificó que un trabajo importado carecía de salida local y que el otro rechazaba reanudar y cancelar. Pasaron seis pruebas nativas de perfil y 45 de interfaz en el conjunto dirigido. Registro `spikes/evidence/m6-restore-targeted-retry-20261121.log`.

La primera prueba con ventana cargó los dos registros restaurados, el idioma español, la paleta clara y la página seguida desde un diario sintético. Al abrir Siguiendo apareció un error de conexión. El planificador había adelantado la primera revisión aunque la descarga automática estaba desactivada. La prueba de regresión observó una consulta antes de la corrección y ninguna después. También comprobó que un fallo manual mantiene la página en espera y que la primera respuesta válida toma las publicaciones existentes como punto de partida. La revisión siguiente añadió únicamente la publicación nueva. Registros `spikes/evidence/m6-follow-restore-background-red-20261121.log` y `spikes/evidence/m6-restore-safe-check-20261121.log`.

En una carpeta de datos nueva abrí el perfil con el selector de archivos de Windows, en inglés y con Obsidian. La vista previa mostró dos filas de historial, una página y ningún registro omitido. Elegí la restauración completa con Tab y Enter. Antes de cerrar, el idioma seguía en inglés y los registros esperaban en el diario. Al reabrir quedaron aplicados el español, Paper y el límite de cinco tareas. Historial mostró las dos entradas y Siguiendo mostró la página sin revisar. Al pedir la revisión local apareció el aviso de consentimiento. Escape conservó la página sin revisión, sin novedades y con la descarga automática desactivada.

Marqué ambas casillas y guardé `QuietDLP-settings.json` con el selector. El archivo contiene las dos entradas y una página, sin rutas a medios guardados ni novedades. El perfil de entrada mantuvo su SHA-256. Pasaron 604 pruebas ordinarias, formato, Clippy, compilación y validación del ejecutable `8735e480…b86e97e2`. Queda repetir el recorrido desde el instalador de la candidata. Evidencia `spikes/evidence/m6-profile-before-reopen-20261121.json`, `spikes/evidence/m6-picker-roundtrip-20261121.json` y `spikes/evidence/m6-restore-safe-pe-20261121.json`.

Repetí la importación desde el ejecutable extraído del paquete M9 en un perfil vacío. La vista previa en inglés mostró dos entradas de historial y una página seguida. Elegí restaurar el perfil completo. Al reabrir, la app usó español, Paper y un límite de cinco tareas. Historial mostró una entrada terminada y una fallida, las dos sin salidas locales. Siguiendo mostró la página sin revisar. El diario quedó consumido y el archivo de origen mantuvo su huella. Queda probar el mismo recorrido después de instalar el paquete en un Windows limpio. Registro `spikes/evidence/m6-profile-from-m9-20261121.json`. [Paquete](M9-RECONSTRUCCION-20261119.md).

## Historial y seguidos opcionales · 21 de noviembre de 2026

El panel ofrece dos casillas desmarcadas por defecto. Si se elige Historial, QuietDLP escribe los registros terminados, fallidos o cancelados sin rutas locales, referencias de archivo, diagnósticos ni direcciones internas de cada foto. Si se eligen las páginas seguidas, el perfil conserva el enlace, el título y las preferencias de seguimiento. Se excluyen las novedades, los enlaces vistos y el contador. El formato JSON sigue siendo el 1, con límite de 8 MB y de 3.000 registros de historial válidos.

La prueba del adaptador nativo guardó y volvió a leer las cuatro combinaciones, desde solo ajustes hasta ambas colecciones. Comprobó que la transferencia en pausa, las direcciones internas y los enlaces de seguimiento pendientes o vistos quedaban fuera. Ante un nombre existente, el archivo quedó intacto. Los datos de cola y seguimiento tampoco cambiaron. La prueba del códec reprodujo la ausencia del serializador antes de implementar el cambio y pasó después.

En la ventana aislada en español se comprobaron las casillas, sus etiquetas, la apertura del selector nativo y la cancelación. La automatización no logró introducir la ruta en ese selector. La escritura y reapertura del archivo quedaron comprobadas por la prueba nativa. Registros locales `m6-portable-records-core-20261121.log`, `m6-portable-records-native-20261121.log` y `m6-portable-records-check-20261121.log`.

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

## Colisión con un temporal de exportación

24 de noviembre. La exportación probó otro nombre de preparación al encontrar un temporal preexistente. El ensayo leyó el perfil nuevo y cotejó el contenido del archivo que ya estaba en la carpeta. El nombre final sigue protegido contra sobrescrituras. Registro `spikes/evidence/m4-store-staging-collision-green-20261124.log`.

## Dominios en las reglas importadas

El 24 de noviembre reproduje que un perfil con una regla escrita como URL podía volver a exportar su ruta y consulta. Windows ahora conserva únicamente el dominio canónico al preparar el perfil, cargar los ajustes o actualizarlos. La prueba importó dos reglas sintéticas, verificó la resolución y el formato y volvió a exportar sin la ruta ni la consulta de ensayo. Pasaron las 15 pruebas de perfiles y reglas por sitio. Queda el ciclo de aceptación de perfil en una instalación limpia.

Con el ejecutable `fa9ea60c…c7e3f`, abrí un JSON sintético con el selector nativo y confirmé el cambio de Sitios en la vista previa. Exporté el perfil a otro JSON mediante el selector de guardado. El archivo de ajustes y la exportación conservaron el dominio y 720p, y omitieron la ruta y la consulta. El original conservó su SHA-256. La ventana cerró con código cero. Pasaron 526 pruebas de Rust, 178 de JavaScript, formato, Clippy e inspección PE. Registros `spikes/evidence/m6-profile-domains-window-20261124.json` y `spikes/evidence/quietdlp-profile-rule-domain-final-20261124.log`.

## Perfil con paleta y regla tras acotar los ajustes de ventana

24 de noviembre. Una prueba nativa escribió y leyó un perfil sintético con paleta propia y una regla. La revisión lo aplicó a un almacén que ya tenía un campo local de ensayo. La respuesta conservó la paleta seleccionada, los datos para editarla y el dominio de la regla. El campo local permaneció en disco y quedó fuera de la respuesta. La exportación produjo los mismos bytes que el perfil de entrada.

En la repetición visual, el selector de Windows se abrió, pero la herramienta de control no pudo escribir la ruta. Cancelé el selector y cerré la copia de ensayo. Queda repetir en ventana el perfil combinado con esta compilación. Registros `spikes/evidence/m6-projected-profile-native-20261124.log` y `spikes/evidence/m6-projected-profile-window-20261124.log`.

## Aviso sobre novedades pendientes

26 de noviembre. El perfil conserva el formato 1. La exportación indica cuántas novedades pendientes quedan en el equipo cuando se incluyen las páginas seguidas. La vista previa de importación indica cuántas descarta. Las novedades nunca se escriben en el perfil exportado y la revisión inicial de una página restaurada establece la referencia de los elementos ya vistos. El código de Android y su prueba `exportedFollowedPagesRoundTripWithoutPendingItemsOrErrors` confirman la omisión al exportar. Claude confirmó esta decisión después del cotejo.

La regresión del aviso de importación falló antes del cambio. Las seis pruebas de perfil de la aplicación pasaron tras evitar que dos casos paralelos compartieran la carpeta de datos. El ensayo de exportación incluye las cuatro combinaciones de historial y seguidos. Pasó también la interfaz simulada en ambos idiomas. Registros `spikes/evidence/m6-follow-profile-preview-red-20261126.log`, `spikes/evidence/m6-follow-profile-core-20261126.log` y `spikes/evidence/m6-follow-profile-native-20261126.log`. Queda el recorrido de la ventana instalada.
