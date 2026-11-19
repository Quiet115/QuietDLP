# QuietDLP para Windows

Aplicación instalable de escritorio para Windows x64, construida con Rust, Tauri 2 y una interfaz local dentro de WebView2. Licencia GPL-3.0. El producto Windows tiene su propio versionado, independiente del APK Android.

La versión 0.1.0 está en construcción. Hay un instalador de ensayo de unos 103 MiB; la instalación, el recorrido de ventana y la aceptación de los nueve hitos siguen pendientes. El [estado comprobado](ESTADO.md) distingue implementación, pruebas ejecutadas y límites. La [matriz de funciones](replica/features.csv) conserva como parciales los flujos incompletos.

## Funciones conectadas

- Ocultar entradas terminadas del historial y recuperarlas con Mostrar entradas ocultas. Conserva los archivos guardados y los avisos de duplicados; no libera espacio en disco.

- En Avanzado, SponsorBlock opcional y desactivado por defecto: quitar segmentos de vídeo/audio admitidos o marcarlos como capítulos en vídeo, con ocho categorías. Consulta un servicio externo y no se combina con recortes. Probado con API simulada y motores reales, sin consultar contenido externo.

- Vídeo y audio, tres niveles en Simple y once presets de audio en Avanzado. Calidad predeterminada, última calidad opcional y reglas por dominio.
- Cola e historial persistentes; detalles de cada trabajo con pausa, cancelación o reanudación según su estado. El historial permite buscar por título, grupo, host, tipo, formato o resolución.
- Varios enlaces y selección de listas con un máximo explícito de 1.000 elementos. El grupo completo se guarda antes de iniciar sus descargas; cada archivo se publica al terminar, sin sobrescribir los existentes.
- Recorte por tiempos, nombres personalizados, etiquetas musicales y portada. Subtítulos disponibles dentro de MP4/MKV y capítulos dentro del vídeo. Subtítulos y capítulos quedan desactivados al recortar porque usan los tiempos del vídeo completo.
- Conversión de un archivo elegido mediante el selector de Windows, conservando el original. Tras cerrar la aplicación hace falta seleccionarlo otra vez para reanudar una conversión.
- Preferencias, búsqueda de ajustes, seis paletas y recursos EN/ES. El inglés es el idioma inicial.
- Perfil de ajustes portable en JSON de hasta 8 MB. La importación muestra una vista previa y requiere confirmación. El historial y las páginas seguidas quedan pendientes de conexión al perfil.
- Espera de conexión y política de red medida, con reintentos de errores de conexión. Las conversiones locales pueden continuar durante esa espera.
- Límite de transferencia por descarga nueva, guardado en KiB/s y desactivado por defecto. Cada trabajo conserva su valor al reanudar; no es un límite global de la cola ni una garantía para todos los transportes.
- Proxy HTTP/HTTPS opcional para inspeccionar enlaces/listas y aceptar descargas o grupos nuevos, sin credenciales en la dirección. Vacío conserva la configuración de red del motor; no modifica Windows.
- Preparación de reportes de fallo/sugerencias con revisión y copia explícita de cuatro datos de diagnóstico. La app no envía el reporte ni abre el enlace automáticamente.

Estos flujos tienen pruebas de núcleo, motor, servicios o controlador según se detalla en [las evidencias](docs/evidence). Su compilación no sustituye el recorrido real de la interfaz. Hay ensayos con motores reales y medios generados para audio, recorte, portadas, nombres, subtítulos, capítulos, conversiones, grupos y listas.

## Uso previsto

En Cola se pega un enlace, se elige Vídeo o Audio y su calidad, y se pulsa Descargar. Inspeccionar consulta los datos disponibles del enlace para opciones como recorte o idiomas de subtítulos. Las opciones adicionales aparecen en Avanzado. El destino actual usa la carpeta Vídeos de Windows y una subcarpeta QuietDLP.

Varios enlaces permite pegar una dirección completa por línea o inspeccionar una lista. La selección de una lista se pasa primero al formulario del grupo para revisar los enlaces, nombre y calidad. Ctrl permite seleccionar varios elementos y Mayús un intervalo; también existen Seleccionar todos y Limpiar selección. Cuando la lista supera el límite, se avisa de que los elementos restantes quedan fuera de esa selección.

Detalles muestra las opciones y acciones del trabajo. Pausar conserva sus parciales. Cancelar no borra archivos ajenos ni sustituye un archivo final existente. La publicación registra hash e identidad; una colisión de nombre añade un sufijo como ` (2)`.

Comentarios muestra el diagnóstico y el enlace antes de copiar. Sin acceso al portapapeles, el texto visible permite copia manual. La edición y envío del reporte se hacen fuera de la app por decisión del usuario.

## Pendientes relevantes

Faltan, entre otros, galería/fotos de perfil, presentaciones, seguidos, sesiones y claves de sitios integradas, subtítulos separados, división por capítulos, controles colectivos, editor de paletas, perfiles completos, actualizaciones y algunas integraciones de Windows. SponsorBlock aún requiere recorrido visual, pruebas del servicio real y combinaciones de formatos. Abrir/revelar/enviar a la Papelera desde el historial sigue pendiente.

La recuperación segura y limpieza de copias de trabajo duraderas y la separación final de carpetas de datos/temporales necesitan completar su contrato de propiedad/migración. La versión actual puede conservar copias de trabajo después de terminar; no se deben borrar carpetas desconocidas para intentar liberarlas. Ver [la revisión de rutas](docs/evidence/M4-RUTAS-PENDIENTES.md).

También siguen pendientes las pruebas reales de teclado, Narrator, escala del 200 %, 5.000 filas en la ventana, instalación, actualización y desinstalación. El diseño apunta a Windows 10 21H2 o posterior y Windows 11; no se ha completado la matriz de esos sistemas. La configuración del instalador prevé descargar WebView2 si falta; ese recorrido requiere conexión y aún no se ha probado.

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

El registro `dist/build.json` identifica versión, target, revisión, cambios pendientes, compilador, tamaño y SHA del instalador. El [último ensayo de empaquetado](docs/evidence/M9-INSTALADOR-ACTUALIZADO.md) incluye comparación de dos paquetes y firma exclusivamente de prueba. No acredita instalación, actualización real o un build desde otro entorno.

Más detalle: [compilación y manifiesto](docs/BUILD.md), [destinos de red y privacidad](docs/RED.md), [licencias](LICENCIAS.md), [avisos de Rust Windows](AVISOS-RUST-WINDOWS.md) y [criterios por hito](docs/PLAN-HITOS.md).

## Incidencia Android pendiente

La instalación de QuietDLP 0.5.2 que falló en un Redmi se sigue aparte. La [guía de datos para recoger](docs/ANDROID-INSTALACION-REDMI.md) contiene una plantilla; la causa no está confirmada. No se ha modificado el APK o el teléfono como parte del trabajo Windows.
