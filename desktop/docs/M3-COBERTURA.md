# M3 · Correspondencia de casos Android y Windows

Registro parcial del 2026-11-18, 01:36 Bogotá. No cierra M3 ni acredita paridad de interfaz/motores.

`spec/android-case-map.json` enumera las 45 clases de prueba Kotlin y sus 320 funciones, incluidas anotaciones completas y nombres entre backticks. Cada archivo conserva el SHA-256 de los bytes de la referencia Android. Cada caso revisado lleva una decisión y referencias concretas a pruebas Windows; el resto queda explícitamente pendiente. No se equipara una función de prueba Rust con una función Kotlin: una prueba agrupada puede cubrir varios casos, pero hay que contrastar sus aserciones.

Estado de esta tanda: 47 casos portados, 42 adaptados, siete no aplicables y 224 pendientes de revisar. Cero huecos abiertos registrados en los casos ya revisados no significa que los pendientes carezcan de huecos. Se revisaron AudioOptions, DownloadMode, QualityLevel, FileNameTemplate, FolderName, ConcurrencyGate, FreeSpace, CoverOptions, MusicNaming, SponsorBlock, FfmpegOutput, TrimRange, MediaProbe, ProfilePhoto y SiteKeys. Los siete no aplicables pertenecen a orientación/disposición y permisos del teléfono; la disposición y las integraciones Windows siguen teniendo sus propias puertas en M5/M7.

Adaptaciones relevantes: Option sustituye null; los permisos de concurrencia usan RAII y no permiten doble liberación; el motor implementa la espera sobre try_acquire; Windows cuenta UTF-16 para nombres y limita simultaneidad a ocho; distingue espacio desconocido; los argumentos son vectores planos. Los casos puros de rutas de perfil, claves sintéticas y SponsorBlock no prueban descargas de galería, cuentas o solicitudes reales de ese servicio.

La comparación detectó que faltaba el diagnóstico portátil de espacio restante. Se reprodujo en rojo por función ausente, se añadió con el negativo acotado a cero y pasó. El texto inglés es dato de compatibilidad del núcleo; la interfaz sigue usando recursos EN/ES. También se portaron todos los literales de FolderName/MediaProbe y el error de enlazador, y se reforzaron valores exactos de nivel/calidad, ids de modos únicos/ida-vuelta, orden de metadatos musicales y gramática de opciones de portada. Las pruebas nuevas de funciones ya implementadas se ejecutaron sin afirmar que hubieran reproducido un fallo de producto.

Comprobaciones ejecutadas: tools/check.ps1 -Shell con 221 Rust ordinarias, 19 nativas, 71 UI y 12 herramientas, más release/PE. Después de ampliar únicamente pruebas/vectores: check base completo con 222 Rust ordinarias, 71 UI y 12 herramientas, formato/Clippy/sintaxis correctos; no se repitió la compilación nativa sin cambios de producto. Evidencias ignoradas m3-first-audit.log, m3-audit-check.log y m3-audit-extended-check.log.

`node tools/audit-android-cases.mjs` comprueba inventario, hashes y existencia de referencias y devuelve complete=false. `--require-complete` devolvió código 1, como corresponde a una matriz incompleta. Ese verificador no ejecuta pruebas, no interpreta su significado y no sustituye esta revisión manual ni la suite. Las modificaciones futuras de archivos Kotlin invalidan sus hashes y requieren volver a contrastar los casos afectados.

## Segunda tanda · 05:23 Bogotá

Los 320 casos ya tienen revisión registrada: 94 portados, 210 adaptados, ocho no aplicables y ocho huecos explícitos. Ninguno queda sin clasificar. Esto completa el contraste documental, no las funciones pendientes ni el cierre de M3–M9. La matriz incluye pruebas de UI/actualización que también pertenecen a M5/M6/M8.

Los ocho huecos son los cuatro casos de SettingsIndexTest (nombre global/perfil en registro y visibilidad de controles) y cuatro de AppUpdaterTest (parseo de candidato/activos Windows, repositorio permitido, origen local explícito y preferencia por paquete final). No se llenaron con entradas de búsqueda ficticias ni se dio por probado el parser por haber probado firmas aparte. El comparador Windows rechaza versiones beta deliberadamente y el selector excluye etiquetas Android, borradores y prereleases; esa diferencia de canal está registrada.

Se encontró otra función pura ausente: el indicador de actualización de motor. Su prueba roja por función ausente se corrigió; usa claves estables y admite el marcador inglés de historial Android. No conecta la actualización real ni botones inexistentes. Los dos formateadores de huella también se portaron tras rojo por interfaces ausentes, con bytes/texto sintéticos públicos: no leen certificados ni verifican firmas. Se completaron aserciones de storyboard, presentación, búsqueda, historial, grupos, seguimiento y reglas sin afirmar que su ausencia de cobertura fuera un fallo ejecutado de producto. Un acceso de prueba al campo mime necesitó corregir su ruta tipada antes de ejecutar la tanda final.

tools/check.ps1 -Shell final: 225 Rust ordinarias de núcleo/motor, 19 nativas, 71 UI, 12 herramientas; formato/Clippy/sintaxis/release x64/manifiesto correctos. Evidencias ignoradas m3-media-audit.log, m3-errors-audit.log, m3-history-identity-audit.log, m3-final-coverage-targeted.log y m3-case-map-check.log. El verificador estructural mantiene complete=false y --require-complete sigue devolviendo 1 por los ocho huecos.

Lectura de integración a continuar en M4: el modelo HistoryGroups tiene política de espera para archivos anteriores del grupo, pero run_download publica directamente y no usa esa política. La matriz distingue el modelo comprobado de esa integración todavía ausente. Hace falta una regresión de cola con dos trabajadores antes de corregirla; no se presenta como un fallo de ejecución ya reproducido.

La reanudación puntual de las 05:05 llegó mientras había cambios locales del trabajo en curso; se comprobaron y se retomó la ficha. Esa programación de un solo uso se eliminó tras consumirse. No se creó otra. Sin ventana, instalador ejecutado, datos personales, dispositivos, firma real, push ni publicación; instalador de ensayo anterior.

## Integración posterior de grupos · 05:34 Bogotá

El hallazgo de publicación pasó de lectura a regresión roja y corrección en la cola. Seis pruebas de procesos cubren orden de miembros activos, parada, fallo, reintento y archivos independientes; ensayo real de tres medios repetido. Ver evidence/M4-ORDEN-GRUPOS.md. La clasificación de casos puros se mantiene y sus referencias de integración se amplían; los ocho huecos de ajustes/actualización siguen abiertos.

## Parser de candidatas · 05:51 Bogotá

Los cuatro casos de AppUpdater pendientes tienen ahora adaptación Windows ejecutada: release estable → latest.json con hash/tamaño → candidato x64 de origen/versiones acotados. Ver evidence/M3-M6-CANDIDATO-ACTUALIZACION.md. Estado de la matriz: 94 portados, 214 adaptados, ocho no aplicables y cuatro huecos, todos de SettingsIndex. No se confunde el parser puro con la actualización integrada o la verificación criptográfica del instalador.

La matriz enumera pruebas existentes, no todos los métodos del código Android. La lectura adicional de UrlUtils detectó ayudantes todavía sin contraparte explícita (extracción del primer enlace, presentación/host y clasificación de enlace individual). Se revisarán y portarán antes de declarar completo el módulo. M3 sigue abierto; una clasificación de 320 casos por sí sola no es cierre.

## Nombre global avanzado · 06:11 Bogotá

Preferencia name_template y control real de Descargas conectados, con guardado, vista previa y cuatro plantillas; pantalla/búsqueda comparten visibilidad contextual y títulos EN/ES. Dos casos de SettingsIndex pasan a adaptados: pestaña que contiene el control y aparición exclusiva en Avanzado. Matriz actual: 94 portados, 216 adaptados, ocho no aplicables y dos huecos (tarjeta de perfil y búsqueda de su título). -Shell 242 Rust ordinarias/19 nativas/74 UI/12 herramientas/release/PE correcto, más tres trabajos reales con dos preferencias globales y una explícita. evidence/M5-M6-NOMBRE-PREDETERMINADO.md. Los métodos adicionales de UrlUtils también se portaron después de la nota anterior; evidence/M3-URLS-Y-PRESENTACION.md. Sin cierre por contar casos.

## Cierre del núcleo puro · 2026-11-18, 12:18 Bogotá

M3 cerrado tras contraste adicional de métodos y vectores JSON: ver M3-CIERRE.md. Sus 290 casos incluyen 92 portados, 197 adaptados y uno no aplicable; el resto del corpus abarca interfaz/actualización/Android. El global permanece en 94/216/8/2: los dos huecos son de UI de perfil (M6). tools/check.ps1 -Shell completo correcto: 255 Rust ordinarias, 20 nativas, 78 UI, 16 herramientas, release/PE. No acredita funciones integradas todavía pendientes ni aprobación de Claude.
