# QuietDLP para Windows

Aplicación instalable de escritorio para Windows x64, construida con Rust, Tauri 2 y una interfaz local dentro de WebView2. Licencia GPL-3.0. El producto Windows tiene su propio versionado, independiente del APK Android.

La versión 0.1.0 está en desarrollo. Con un paquete anterior se probaron la instalación por usuario, una descarga desde la ventana y la retirada conservando datos. El instalador de ensayo más reciente ocupa 104,10 MiB. Se verificaron sus archivos internos y su firma de ensayo. Queda ejecutar el ciclo con ese paquete. [Estado comprobado](ESTADO.md) · [Matriz de funciones](replica/features.csv).

## Funciones conectadas

Mantén al día Ajustes → Funciones cuando cambie una función visible. Cada entrada muestra un título y una descripción breve en inglés y español. [Estándar común de Ajustes](docs/M6-ESTANDAR-COMUN.md).

- Oculta entradas terminadas del historial y vuelve a verlas con «Mostrar entradas ocultas». La app sigue avisando si intentas descargar de nuevo un archivo guardado.
- SponsorBlock está desactivado por defecto. En Avanzado puedes quitar segmentos de vídeo o audio admitidos, o marcarlos como capítulos en vídeo. El motor consulta un servicio externo. La ventana verificó un capítulo de créditos de ese servicio. Los cortes se probaron con una fuente local.

- Vídeo y audio, tres niveles en Simple y once presets de audio en Avanzado. Calidad predeterminada, última calidad opcional y reglas por dominio.
- Cola e historial persistentes; detalles de cada trabajo con pausa, cancelación o reanudación según su estado. El historial permite buscar por título, grupo, host, tipo, formato o resolución.
- Desde los detalles de una descarga terminada, puedes abrir un archivo multimedia local verificado, copiar su ruta o seleccionarlo en el Explorador.
- Desde Historial puedes enviar un archivo registrado a la Papelera. Para volver a usarlo en QuietDLP, restáuralo desde la Papelera de Windows y elige «Comprobar restauración» en Detalles. QuietDLP verifica la identidad y la huella del archivo. Si otro programa con acceso a la carpeta cambia la ruta durante el traslado, QuietDLP puede marcar el resultado para revisión manual.
- Elige Fotos como tipo de contenido para buscar fotos en Simple o Avanzado. La galería muestra hasta 1.000 archivos y propone las primeras 100 fotos cuando encuentra más. Cada descarga admite hasta 32 MiB.
- Varios enlaces y selección de listas con un máximo de 1.000 elementos. La cola resume el estado del grupo. Desde Detalles puedes pausarlo, reanudar sus tareas pausadas o cancelar las que siguen pendientes.
- Recorte por tiempos, nombres personalizados, etiquetas musicales y portada. Guarda los subtítulos dentro de MP4/MKV o en archivos SRT junto al vídeo. En Avanzado, conserva los capítulos dentro del vídeo o guárdalos en una carpeta de vídeos separados. Si el enlace ofrece menos de dos capítulos, se guarda el vídeo completo. El recorte usa su propio intervalo. La división y los subtítulos se eligen por separado.
- Conversión de un archivo elegido mediante el selector de Windows, conservando el original. Tras cerrar la aplicación hace falta seleccionarlo otra vez para reanudar una conversión.
- Preferencias, búsqueda de ajustes, seis paletas incluidas y un editor para crear o editar paletas propias. QuietDLP se abre en inglés la primera vez y permite cambiar a español.
- Perfil portable en JSON de hasta 8 MB, con historial y páginas seguidas opcionales. Importa solo los ajustes o el perfil completo. Para aplicar el perfil completo, vuelve a abrir QuietDLP. El historial importado sirve de referencia. La primera revisión de cada página importada se inicia a mano.
- Las páginas seguidas permiten buscar novedades de vídeo, de fotos o de ambos tipos. Cuando el motor identifica una foto de forma estable, QuietDLP busca su enlace vigente antes de descargarla. Si la foto ya no aparece en la página, Historial muestra el aviso. Las fotos sin identidad estable se descargan a petición.
- La versión 0.1 permite revisar e importar un `cookies.txt` en un almacén cifrado con DPAPI de Windows. Las sesiones quedan en el almacén. El motor trabaja sin esas credenciales mientras no pueda limitar su uso al anfitrión exacto.
- gallery-dl se incluye con una versión fija en 0.1. Las nuevas versiones llegarán con una actualización de QuietDLP, tras comprobar la firma del manifiesto y la suma del binario.
- Espera de conexión y política de red medida, con reintentos de errores de conexión. Las conversiones locales pueden continuar durante esa espera.
- Límite de transferencia por descarga nueva, guardado en KiB/s y desactivado por defecto. Cada trabajo conserva su valor al reanudar; no es un límite global de la cola ni una garantía para todos los transportes.
- Proxy HTTP/HTTPS opcional para inspeccionar enlaces/listas y aceptar descargas o grupos nuevos, sin credenciales en la dirección. Vacío conserva la configuración de red del motor; no modifica Windows.
- Reportes de fallo y sugerencias con revisión de cuatro datos de diagnóstico. Puedes copiarlos, copiar el enlace o abrir el borrador en GitHub desde la app.

Las evidencias indican cuáles se probaron en la ventana y cuáles con pruebas automatizadas. Los ensayos con motores reales y medios generados cubren audio, recorte, portadas, nombres, subtítulos, capítulos, conversiones, grupos y listas. [Evidencias](docs/evidence).

## Uso previsto

En Cola se pega un enlace, se elige Vídeo o Audio y su calidad, y se pulsa Descargar. Inspeccionar consulta los datos disponibles del enlace para opciones como recorte o idiomas de subtítulos. Las opciones adicionales aparecen en Avanzado. El destino actual usa la carpeta Vídeos de Windows y una subcarpeta QuietDLP.

Varios enlaces permite pegar una dirección completa por línea o inspeccionar una lista. La selección de una lista se pasa primero al formulario del grupo para revisar los enlaces, nombre y calidad. Ctrl permite seleccionar varios elementos y Mayús un intervalo; también existen Seleccionar todos y Limpiar selección. Cuando la lista supera el límite, se avisa de que los elementos restantes quedan fuera de esa selección.

Detalles muestra las opciones y acciones del trabajo. Pausar conserva sus parciales. Cancelar no borra archivos ajenos ni sustituye un archivo final existente. La publicación registra hash e identidad; una colisión de nombre añade un sufijo como ` (2)`.

En Avanzado, «Convertir un archivo» también crea una presentación MP4 a partir de fotos y un archivo de música local. Puedes ordenar las fotos antes de enviarlas a la cola. La aplicación conserva los originales.

Comentarios muestra el diagnóstico y el enlace antes de copiar. Sin acceso al portapapeles, el texto visible permite copia manual. La edición y envío del reporte se hacen fuera de la app por decisión del usuario.

## Pendientes relevantes

Quedan la prueba de seguimiento con una fuente que ofrezca vídeos y fotos, el audio original de una publicación pública para presentaciones, las claves de sitios, la instalación de actualizaciones y la restauración de un perfil completo desde una instalación limpia. El envío desde el teléfono por una red local sigue pendiente.

El receptor de enlaces del teléfono está en pruebas y se activa desde Ajustes. QuietDLP comprueba el destino al recibir el enlace y justo antes de ejecutar el motor, y las descargas por teléfono salen por una compuerta local que comprueba cada conexión y redirección. No es un aislamiento de red: un componente externo que ignorase el proxy no pasaría por ella. Los trabajos enviados desde el teléfono quedan bloqueados si hay un proxy configurado en el PC. [Pruebas del receptor](docs/evidence/M7-ENLACE-TEL-WINDOWS.md).

La app separa las carpetas de datos y de trabajo. Retira una copia privada registrada cuando verifica la identidad de ambos archivos y confirma que su SHA-256 coincide. Si la verificación o la retirada falla, conserva la copia y muestra un aviso. [Pruebas de limpieza](docs/evidence/M4-LIMPIEZA-COPIAS-PRIVADAS.md).

Se probaron varios recorridos con teclado y el zoom de la aplicación al 200 %. En Historial se comprobaron el recuento de 5.000 entradas, el desplazamiento hasta el final y la apertura de Detalles. Quedan el recorrido completo con teclado y Narrator, la escala de Windows y el ciclo completo del instalador. El diseño apunta a Windows 10 21H2 o posterior y Windows 11. Queda comprobar la descarga de WebView2 en un equipo donde falte. [Prueba de historial](docs/evidence/M7-LECTURA-HISTORIAL-GRANDE.md).

## Comprobación y compilación

Desde esta carpeta, con la cadena estable Windows GNU/WinLibs, Node y las dependencias fijadas disponibles:

```powershell
& .\tools\check.ps1
& .\tools\check.ps1 -Shell
```

La segunda orden añade pruebas del adaptador nativo, compilación release y examen del ejecutable PE. Las pruebas de controlador usan nodos sintéticos, no una ventana. Los ensayos largos ignorados por defecto y sus ejecuciones explícitas se documentan en [ESTADO.md](ESTADO.md).

El instalador se prepara con:

```powershell
& .\build-windows.ps1 -TauriCli '<ruta al archivo tauri.js del CLI oficial de Tauri>'
```

La ruta es un parámetro: el CLI no está instalado por este script. La verificación actual utiliza el CLI 2.12.4, los paquetes fijados en Cargo.lock y Rust 1.100.0 Windows GNU. `tools/Tooling.ps1` localiza la cadena disponible y `tools/bootstrap-quality.ps1` prepara componentes de calidad dentro del proyecto cuando se ejecuta explícitamente.

Los cinco motores deben estar preparados en las ubicaciones de fixtures de [spec/engines.json](spec/engines.json). `prepare-engines.ps1` comprueba sus SHA-256 antes de copiarlos como recursos y rechaza reemplazar un recurso con contenido distinto. No descarga binarios por su cuenta. Los fixtures, binarios, claves de ensayo y paquetes generados se mantienen fuera de Git. No hay dependencias de frontend que instalar.

La receta del instalador también requiere GnuPG. Usa la clave pública y la firma del manifiesto fijadas en `spec/gallery-dl-signature.json`. Verifica el ejecutable incluido en un llavero temporal y puede ejecutarse sin conexión.

El registro `dist/build.json` identifica versión, plataforma, revisión, cambios pendientes, compilador, tamaño y SHA-256 del instalador. El paquete más reciente se generó en la carpeta de verificación, con su propio registro. Se comprobó su contenido por extracción y se verificó con una clave de ensayo. Queda probar el ciclo completo en un entorno limpio. [Ensayo de empaquetado](docs/evidence/M9-RECONSTRUCCION-20261119.md).

Al desinstalar la copia de prueba conservando datos, Windows retiró los archivos de la aplicación, el acceso de Inicio y el protocolo `quietdlp://`. Los datos y la clave de preferencias `HKCU\Software\quietdlp\QuietDLP` quedaron guardados para conservar las preferencias del usuario. [Prueba de desinstalación](docs/evidence/M2-INSTALACION-REAL.md).

Más detalle: [compilación y manifiesto](docs/BUILD.md), [destinos de red y privacidad](docs/RED.md), [licencias](LICENCIAS.md), [avisos de Rust Windows](AVISOS-RUST-WINDOWS.md) y [criterios por hito](docs/PLAN-HITOS.md).

## Incidencia Android pendiente

La instalación de QuietDLP 0.5.2 que falló en un Redmi se sigue aparte. La [guía de datos para recoger](docs/ANDROID-INSTALACION-REDMI.md) contiene una plantilla; la causa no está confirmada. No se ha modificado el APK o el teléfono como parte del trabajo Windows.
