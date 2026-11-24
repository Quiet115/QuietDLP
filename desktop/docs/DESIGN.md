# QuietDLP para Windows · diseño

Escrito por Claude el 2026-11-16. **El alcance es el producto completo que aquí se describe; el orden y los criterios de cierre están en `PLAN-HITOS.md`.** Decisiones vigentes salvo que Sebas diga otra cosa. Lo que Codex descubra y contradiga una decisión se anota en el informe y lo resuelve Claude; no se cambia en silencio.

Producto: instalador de Windows (x64) de QuietDLP. Mismo propósito que la app Android (descargar vídeo, audio y fotos con yt-dlp y gallery-dl, sin cuentas, anuncios ni telemetría), con la comodidad de escritorio. Licencia GPL-3.0. Referencia funcional: `C:\AI\QuietDLP` (Kotlin, 0.5.2). Es la especificación viva: donde este documento calle, manda lo que hace la app Android.

## 1. Decisiones

| # | Decisión | Por qué |
|---|---|---|
| D1 | **Tauri 2 + núcleo en Rust.** Interfaz HTML/CSS/JS sin framework y sin dependencias pesadas, dentro de WebView2 | `AGENTS.md` prioriza Rust y permite interfaz HTML con una línea de motivo. WebView2 da el árbol de accesibilidad de Chromium (lector de pantalla, alto contraste) sin trabajo extra, y las pantallas ricas de QuietDLP (recorte con fotogramas, listas, paletas) salen más rápido que en una GUI nativa. QuietCloud ya tiene esta pila funcionando en esta máquina |
| D2 | **Los motores son programas aparte**, no bibliotecas: `yt-dlp.exe`, `ffmpeg.exe`/`ffprobe.exe`, `gallery-dl.exe` y un motor de JavaScript (decidido en S3) | Así se actualizan sin recompilar la app, igual que en Android, y la GPL de cada uno queda limpia (se ejecutan, no se enlazan) |
| D3 | **Mismo repositorio** que Android (`Quiet115/QuietDLP`, `C:\AI\QuietDLP`), en la carpeta `desktop/`, con su propio `desktop/CLAUDE.md`. Decisión de Sebas, 2026-11-16 (yo había propuesto repo aparte) | Una sola página para el usuario y un solo `LICENSE`. Cuidado con las releases: la app Android lee `releases/latest` y solo acepta una release con un `.apk`. Las releases de Windows llevan etiqueta `desktop-vX.Y.Z` y se publican **siempre** con `--latest=false`; las de Android siguen con `vX.Y.Z` y `--latest`. Un error aquí solo oculta una actualización de Android hasta la siguiente, pero el script de publicación debe comprobarlo |
| D4 | **Inglés por defecto y español opcional** con selector en Ajustes, igual que en Android (confirmado por Sebas, 2026-11-16) | MedQuiet es la excepción (solo español) |
| D5 | Una sola versión en x64. Instalador NSIS por usuario (sin administrador), con WebView2 incluido o descargado según S2 | Windows 10 21H2 o posterior y Windows 11. ARM64 y portable quedan fuera de la 0.1 |
| D6 | Cadena de herramientas Rust: la misma que QuietCloud (estable, Windows GNU + WinLibs) salvo que un spike muestre un bloqueo. Reutilizar las versiones ya fijadas en su `Cargo.lock` y `package.json` | Evita descargas y diferencias de compilación |
| D7 | Versionado 0.MINOR.PATCH propio; la primera publicada es la 0.1.0. Independiente de la versión Android | Regla de versiones de Sebas |

Descartado: egui (accesibilidad con lector de pantalla débil), Slint, C# WinUI y Python/Tkinter (no es Rust y no hay motivo que lo justifique aquí), empaquetar Python con yt-dlp como paquete (más peso y más lento de actualizar que el ejecutable independiente).

## 2. Estructura del proyecto

Todo esto vive dentro de `C:\AI\QuietDLP\desktop\` (mismo repo que Android). Los spikes (V1–V6 de `PLAN-HITOS.md`) van en `desktop/spikes/`, carpeta desechable ignorada por Git.

```
desktop/
  Cargo.toml                 workspace
  core/qdlp-core/            lógica pura: sin red, sin disco, sin Tauri. Todo probado
  core/qdlp-engine/          procesos, disco, cola, motores, almacenes (tokio)
  app/src-tauri/             caparazón Tauri: comandos, eventos, bandeja, actualizador, instalador
  app/ui/                    index.html, css/, js/ (views/, strings-en.js, strings-es.js), tests/
  spec/vectors/*.json        vectores de prueba sacados de las pruebas Kotlin
  tools/check.ps1            una orden: formato, clippy, pruebas, interfaz
  tools/build-windows.ps1
  docs/                      DESIGN, PLAN, informes de spikes, LICENCIAS, AVISOS-DE-TERCEROS
```

Reglas de capas:
- `qdlp-core` no importa nada de E/S. Cada función de `data/*.kt` de Android pasa aquí con las mismas pruebas (§6).
- `qdlp-engine` no conoce Tauri. Expone una API en Rust con eventos por canal (`mpsc`/`broadcast`).
- `src-tauri` solo traduce: comandos `#[tauri::command]` y eventos hacia la interfaz. Sin lógica de negocio.
- La interfaz **nunca** lanza procesos ni toca el disco por su cuenta. Todo pasa por comandos de Rust. Capacidades de Tauri mínimas: ningún plugin `shell` ni `fs` expuesto a la página.

## 3. De la app Android a Windows (mapa de módulos)

Acción: **portar** (reescribir en Rust con las mismas pruebas), **adaptar** (misma idea, otro mecanismo), **nuevo**, **N/A**.

| Android | Acción | En Windows |
|---|---|---|
| `data/*` puros: `UrlUtils`, `QualityLevel`, `AudioOptions`, `FileNameTemplate`, `TrimRange`, `MusicNaming`, `Subtitles`, `SponsorBlock`, `SiteRules`, `SiteKeys`, `Duplicates`, `Follow` (intervalo, diff, JSON), `HistoryJson`, `HistoryGroups`, `HistoryFilter`, `ConcurrencyGate`, `PlaylistInfo`, `MediaProbe`, `FfmpegOutput`, `Storyboard`, `ConvertTargets`, `CoverOptions`, `ErrorLogText`, `Feedback`, `ReleaseNotes`, `SettingsBackup`, `PortableSettings`, `SettingsSearch`, `FreeSpace`, `Models`, `Slideshow`, `ProfilePhoto`, `DownloadMode` | Portar | `qdlp-core` |
| `ui/Palettes.kt`, `ui/Theme.kt` | Portar la lógica (colores, contraste, pares claro/oscuro) | `qdlp-core::palettes` + CSS con variables |
| `download/Errors*` (mensajes amistosos) | Portar | `qdlp-core::errors` |
| `download/DownloadService`, `DownloadRepository`, `DownloadIndex` | Adaptar | Cola y ejecutor en `qdlp-engine` (hasta N descargas, reintento, grupos) |
| `download/Engine` | Adaptar | Gestor de motores (§5) |
| `download/GalleryDl`, `Ffmpeg`, `FrameFetch` | Adaptar | Ejecutores de procesos |
| `download/MediaSaver`, `MediaFiles`, `MediaKinds` | Adaptar | Mover a la carpeta final sin pisar nada (§7) |
| `download/CookieStore`, `LoginActivity`, `SiteKeys` | Adaptar | Sesiones (§8, spike S5) |
| `download/FollowChecker`, `FollowStore`, `FollowJob` | Adaptar | Comprobador y planificador dentro de la app, no Android WorkManager (§9) |
| `download/Connectivity` (solo Wi-Fi) | Adaptar | «No descargar con conexión de uso medido» |
| `update/AppUpdater`, `AppIdentity` | Adaptar | Actualizador de la app (§10) |
| `ShareReceiverActivity`, `Sharing` | Nuevo | Pegar, arrastrar, portapapeles, `quietdlp://` y argumentos de línea de comandos (§9) |
| `PermissionList`, `PermissionsUi`, `AppOrientation`, `RingtonesUi` | N/A | Windows no tiene permisos en tiempo de ejecución, ni rotación, ni QuietRingtones |
| `ui/*`, `MainScreen`, `SettingsScreen`, resto de pantallas | Reescribir | `app/ui` (§4) |
| `values/strings.xml`, `values-es` | Portar | `strings-en.js`, `strings-es.js` (mismas claves entre sí; prueba de paridad) |

Funciones de la lista «Funciones» de Android y su destino (la pestaña Funciones de Windows se escribe desde el código real, no copiada):

| Función Android | Windows |
|---|---|
| Compartir y listo | Pegar enlace, arrastrar enlace o texto a la ventana, aviso opcional de enlace copiado, `quietdlp://`, `QuietDLP.exe <url>` |
| Sin marcas de agua, fotos y galerías | Igual |
| Calidad, predeterminada o preguntar, reglas por sitio | Igual |
| Álbum propio | Carpetas `Videos\QuietDLP`, `Music\QuietDLP`, `Pictures\QuietDLP` (carpetas conocidas de Windows); configurables; «Mostrar en la carpeta» |
| Listas y varios enlaces → grupo; hasta 5 a la vez | Igual; el máximo configurable (1–8) |
| Solo Wi-Fi | «No descargar con conexión de uso medido» |
| Subtítulos, recorte con fotogramas, música con etiquetas y portada, Convertir | Igual |
| Avanzado: SponsorBlock, capítulos, plantillas de nombre | Igual |
| Seguir una página | Igual, y mejor: en Windows puede comprobar con la app en la bandeja (§9) |
| Claves de sitio | Almacén protegido con DPAPI (§8) |
| Ajustes en pestañas, buscador, Funciones, Comentarios | Igual (§4) |
| Perfil de ajustes | Mismo archivo, formato compatible (§11) |
| Enviar a QuietRingtones | N/A |
| Modo Simple y Avanzado, paletas | Igual |
| Historial con compartir/borrar, duplicados, reintento | Historial con abrir, mostrar en carpeta, copiar archivo, mover a la papelera; duplicados y reintento igual |
| Actualización automática de yt-dlp, gallery-dl y la app | Igual (§5, §10) |
| Sesiones y `cookies.txt` | Igual (§8) |

Extras de escritorio, todos opcionales y apagados por defecto salvo lo indicado: icono en la bandeja y cerrar a la bandeja con descargas activas; avisos de Windows al terminar; progreso en el botón de la barra de tareas; impedir que el equipo se suspenda mientras se descarga (activado); límite de velocidad; proxy; iniciar con Windows (apagado, siempre con consentimiento explícito).

## 4. Interfaz

Una ventana principal, tamaño mínimo 800×560, escala 100–200 %. Teclado completo y orden de foco lógico.

```
┌ QuietDLP ───────────────────────────────────────── Simple|Avanzado  ⚙ ┐
│ [ Pega un enlace o arrástralo aquí ................ ] [Calidad ▾] [Descargar] │
├───────────────┬──────────────────────────────────────────────────────┤
│ Cola          │  Grupo «Lista …»  3 de 12      ▓▓▓░░░  1,2 MB/s   ⏸ ✕ │
│ Historial     │    ▸ Vídeo 1   ▓▓▓▓▓▓░░  62 %                          │
│ Siguiendo     │    ▸ Vídeo 2   en cola                                 │
│               │                                                       │
└───────────────┴──────────────────────────────────────────────────────┘
```

- Pantallas: Cola, Historial, Siguiendo (páginas seguidas), Ajustes. Diálogos: elegir calidad y opciones, elegir de una lista, recorte con fotogramas, Convertir, aviso de enlace ya descargado.
- Modo Simple: pegar, calidad, descargar. Avanzado: añade subtítulos, recorte, plantilla de nombre, SponsorBlock, capítulos. Mismo reparto que en Android.
- **Ajustes en pestañas** en el orden del estándar: Descargas (la más usada, primero), después las propias que haga falta (Sitios, Cola, Avanzado, Sesiones), y siempre al final **Apariencia, Idioma, Actualizaciones, Funciones, Comentarios, Acerca de**. Sin pestaña Permisos (en Windows no aplica). Títulos de grupo en cada pestaña. Registro único de ajustes (`REGISTRY`, como QuietCloud) de donde salen pantalla y buscador.
- Apariencia: las 6 paletas Quiet con los mismos ids (Midnight, Obsidian, Sunset, Neon, Paper, Sky), hasta 12 propias con editor, «Seguir el modo del sistema» (Obsidian oscuro / Paper claro por defecto), contraste de texto ≥ 7:1 con pruebas. Sin «Wallpaper». Respetar `forced-colors` (alto contraste de Windows) y `prefers-reduced-motion`.
- Estándar común (`C:\AI\ESTANDAR-COMUN-APPS.md` §6, 7, 9, 11, 12, 13): aviso de actualización flotante de 20 s con anillo, notas de versión sin Markdown crudo, buscador de ajustes, perfil de ajustes, interruptor de avisos, seguir el modo del sistema. Textos exactos y comportamiento: ahí.
- Todo texto visible sale de `strings-en.js` / `strings-es.js` (misma lista de claves, prueba de paridad, incluidos errores, avisos de Windows y `aria-label`). Textos cortos y llanos, sin tono de IA, sin nombrar sitios concretos (regla de Sebas).
- Diseño visual: seguir `C:\AI\QuietDLP\docs\design-system.md` y las 6 paletas de `ui/Palettes.kt`. Claude refina el aspecto después de la Fase 3.
- Rendimiento: lista de historial y de cola virtualizadas (miles de filas sin pintarlas todas), eventos de progreso agrupados (máx. ~10 por segundo por descarga), sin desenfoques ni sombras animadas.
- Accesibilidad: roles y etiquetas, progreso anunciado con región viva pero **sin** anunciar cada tick (por hito: 25/50/75/100 % y al fallar o terminar), foco gestionado al abrir y cerrar diálogos, objetivos ≥ 32 px. Prueba con teclado y con Narrator antes de la 0.1; revisión profunda con lector de pantalla queda aplazada por decisión de Sebas.

## 5. Motores

Carpeta de motores: `%LOCALAPPDATA%\QuietDLP\engine\<nombre>\<versión>\`, con un puntero `current` actualizado al final.

- **Incluidos en el instalador**: `yt-dlp.exe`, `ffmpeg.exe`, `ffprobe.exe` y el motor de JavaScript elegido (gallery-dl también si el peso lo permite; si no, se descarga la primera vez con la barra de progreso). La app funciona sin conexión desde el primer arranque salvo para descargar.
- **ffmpeg y ffprobe**: compilación GPL de un proveedor conocido (decidir en S6 con licencia y tamaño). Se actualizan solo con la app, no por su cuenta.
- **yt-dlp y gallery-dl** se actualizan solos (opción, activada por defecto, como en Android): comprobación al arrancar y cada 24 h desde las releases oficiales de GitHub. La descarga se verifica con el SHA-256 publicado por el proyecto antes de usarla (`SHA2-256SUMS` en yt-dlp; para gallery-dl, lo que publique su release). Se instala en una carpeta aparte y el puntero cambia al final; se conserva la versión anterior para volver atrás si la nueva no arranca (`--version` falla). Nunca se sustituye un motor mientras una descarga lo usa: se espera a que la cola esté inactiva.
- **JavaScript para YouTube**: yt-dlp necesita hoy un intérprete de JS para algunos sitios. S3 verifica qué exige la versión actual, elige el más ligero que soporte, y documenta tamaño y licencia.
- Ejecución de procesos: argumentos como lista, **nunca** una cadena para `cmd`. El enlace va después de `--`. Sin ventana de consola (`CREATE_NO_WINDOW`). Salida en UTF-8. Cada descarga en un Job Object de Windows para matar de verdad yt-dlp y sus hijos (ffmpeg) al cancelar o cerrar. Pausa = cancelar conservando el `.part`; reanudar = volver a lanzar con `--continue`.
- Rutas de Windows: nombres reservados (`CON`, `NUL`, `COM1`…), puntos y espacios finales, caracteres prohibidos, rutas de más de 260 caracteres (activar rutas largas con manifiesto), Unicode y emojis. La plantilla de nombre se sanea en `qdlp-core` con pruebas.

## 6. Pruebas y vectores

- `qdlp-core`: cada módulo portado trae los casos de su prueba Kotlin (`app/src/test/java/...`). Los casos se extraen a `spec/vectors/<modulo>.json` (entrada, salida esperada) y un test de Rust los recorre. Mismos casos = misma conducta. Si el port revela un error de la versión Android, se anota en el informe (Claude decide si se corrige allí) y se añade el caso.
- `qdlp-engine`: se prueba con un `yt-dlp` falso (un ejecutable de prueba que emite líneas de progreso, errores y cortes preparados) para no depender de la red. Pruebas con descargas reales solo en spikes y en un script aparte, con contenido de licencia libre.
- Interfaz: pruebas de Node sin navegador como `QuietCloud/app/ui/tests/ui.test.mjs` (paridad de textos, registro de ajustes, buscador, conversión de notas) y recorrido de la app real en una carpeta de datos aislada (`--data-dir` / variable de entorno de prueba).
- `tools/check.ps1` es la orden única: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`, pruebas de interfaz. Los resultados y el comando se anotan en `ESTADO.md`; un hallazgo no equivale a una prueba en ejecución.
- Antes de cualquier trabajo con archivos, historial, perfiles o actualizaciones, leer `C:\AI\manual-estrategia\fallos-recurrentes.md` y probar los casos que apliquen: escritura atómica (archivo temporal y renombrado), nunca sobrescribir una ruta existente, límites que se dicen al usuario, «desconocido» como caso propio, operaciones reanudables, identidad por huella completa, limpieza de temporales al arrancar.

## 7. Datos y archivos

- Ajustes, historial y páginas seguidas: `%APPDATA%\QuietDLP\` (JSON con `version`, escritura atómica, copia `.bak` y recuperación al arrancar si el principal está dañado, con aviso al usuario). Motores, caché de miniaturas, registros y temporales: `%LOCALAPPDATA%\QuietDLP\`. Temporales de descarga en una subcarpeta propia, limpiada al arrancar. **Decisión 2026-11-18:** la ruta de producción no usa `app_data_dir()` de Tauri (resuelve con el identificador); se resuelven explícitamente `%APPDATA%\QuietDLP\` (estado, sesiones, diarios) y `%LOCALAPPDATA%\QuietDLP\` (motores, caché, registros, trabajo y parciales, perfil de WebView2 en `webview\`). Antes de publicar la 0.1.0 no hay migración desde ubicaciones de desarrollo (no se leen ni se borran). Desde la primera publicación, cualquier cambio de ruta exige migración recuperable.
- Claves de ajustes iguales a las de Android cuando el ajuste existe en ambas (`quick_kind`, `audio_format`, `name_template`, `palette`, `language`…) para que el perfil viaje.
- Descargas: se baja a una carpeta temporal propia y se **mueve** al destino al terminar, sin pisar nunca un archivo existente (si el nombre existe, se añade ` (2)`). Se registra la ruta exacta; borrar desde el historial va a la Papelera y solo toca rutas registradas por la app.
- Espacio libre comprobado antes de empezar. «Desconocido» no es «suficiente».
- Borrar todos los datos de la app: acción explícita en Ajustes, con confirmación, que no toca las descargas del usuario.

## 8. Sesiones y secretos

- Sin cuentas propias, sin telemetría, sin anuncios. Salidas de red documentadas en `docs/RED.md`: GitHub (app, yt-dlp, gallery-dl), los sitios que el usuario descarga y las miniaturas de esos sitios. Nada más.
- Cookies y claves de sitio solo en el almacén de la app, cifradas con **DPAPI** del usuario de Windows (primitiva del sistema; sin criptografía propia), cada cookie con su dominio original. No entran en el perfil de ajustes ni en el diagnóstico.
- Tres vías de sesión, la 1 y la 2 obligatorias: (1) importar `cookies.txt`; (2) ventana de inicio de sesión de la app (WebView aparte) que guarda solo las cookies del sitio; (3) leer cookies de un navegador (`--cookies-from-browser`) solo si S5 demuestra que funciona en Windows actual (Chrome y Edge recientes cifran de forma que puede impedirlo). La contraseña se escribe en la web, nunca la ve la app.
- La página no carga nada remoto: CSP estricta, sin scripts ni estilos externos. Las miniaturas las descarga Rust (tamaño y tipo limitados) y las sirve desde la caché local.
- Solo se aceptan enlaces `http(s)`. Rechazar enlaces locales o `file:`. Ningún `--exec` ni opciones de yt-dlp arbitrarias desde la interfaz.

## 9. Escritorio: entrada de enlaces, bandeja y «seguir una página»

- **Entradas**: pegar en el campo (Ctrl+V en cualquier punto de la ventana añade), arrastrar enlace o texto, `quietdlp://add?url=…`, `QuietDLP.exe <url>`. Una sola instancia: una segunda ejecución pasa el enlace a la primera. Aviso opcional al copiar un enlace compatible (compara en local; solo guarda un hash del último, como en Android).
- **Bandeja**: opcional. Con descargas o páginas seguidas activas, cerrar la ventana puede minimizar a la bandeja (pregunta la primera vez). «Salir» siempre cierra de verdad y espera a que los ficheros queden bien (parar procesos, vaciar escrituras).
- **Seguir una página**: el comprobador corre dentro de la app mientras esté abierta o en la bandeja, con el intervalo de cada página (mismo modelo que Android: `FollowInterval`, `FollowDiff`, pendientes, contador, «Nuevo»). Windows no restringe el segundo plano como Android, así que descarga lo nuevo sin abrir la ventana. «Iniciar con Windows» (apagado por defecto) permite que siga tras reiniciar. Límite de pendientes: si hay más de 500, se avisa y no se descarta en silencio (cierra el hueco ya conocido de Android).

## 10. Actualización de la app

- Release en GitHub, etiqueta `desktop-vX.Y.Z`, **nunca marcada como Latest** (D3): `QuietDLP-Setup-X.Y.Z-x64.exe`, su `.sha256`, su firma y el `latest.json` del actualizador. Como `releases/latest` apunta a Android, la app de Windows busca su release con la API de GitHub (la más reciente con etiqueta `desktop-v*`, sin borradores ni prereleases) y de ahí toma `latest.json`; S4 lo prueba.
- Firma con **minisign/Ed25519** (el `tauri-plugin-updater`, ya usado en QuietCloud; sin criptografía propia). La app verifica SHA-256 y firma antes de lanzar el instalador. La clave privada la guarda Sebas; Codex y Claude nunca la leen, imprimen ni generan la real: solo se usa una clave de prueba en spikes y pruebas.
- Sin certificado de firma de código de Windows (coste), SmartScreen avisará. El README lo explica y da la huella de la clave y el SHA-256 de cada instalador. «Acerca de → Fuente oficial» muestra la huella.
- La interfaz de actualización es la del estándar (aviso de 20 s, pestaña Actualizaciones con notas legibles, interruptor de avisos, interruptor de depuración que fuerza «hay actualización»). El plugin se usa como mecanismo; la interfaz es nuestra.

## 11. Perfil de ajustes compatible con Android

Mismo formato: JSON `{"app":"QuietDLP","format":1,"settings":{…},"history":[…],"follows":[…]}` con `platform:"windows"` añadido. Se importan las claves comunes y se ignoran las que no aplican (`orientation`, `battery_hint_off`, `folder_name`…). Se exporta lo de Windows: las claves comunes con los mismos nombres y las propias de escritorio con prefijo `win_`. Android ignora claves desconocidas (`SettingsBackup.decode` recorre solo `KEYS`), así que un perfil de Windows no rompe la app del teléfono y al revés. Las reglas son las de Android: límite de 8 MB que se avisa, archivo dañado rechazado, versión futura rechazada, nada de secretos ni rutas, filas de historial no válidas omitidas con su recuento, ids de páginas seguidas nuevos al importar (`FollowJson.isSafeId`), vista previa y confirmación antes de aplicar.

## 12. Distribución y licencias

- Código GPL-3.0 con `LICENSE`, `LICENCIAS.md` (decisión de cada dependencia) y `AVISOS-DE-TERCEROS.md` (generado). Cada dependencia nueva = línea nueva, con licencia permisiva o compatible con GPL-3.0. ffmpeg en compilación GPL con enlace al código fuente y a la procedencia exacta del binario.
- Publicar una release, firmar con la clave real e instalar fuera de la carpeta de pruebas: solo con permiso específico de Sebas. El remoto ya existe (el de Android). Los issues de Comentarios usan el mismo repo con la etiqueta `windows` (más `bug` o `enhancement`).
- `desktop/` tiene su propio `LICENCIAS.md` y `AVISOS-DE-TERCEROS.md`; el `THIRD_PARTY_NOTICES.md` de la raíz sigue siendo el de Android y no se toca desde aquí.
- Presupuesto orientativo (se mide en S2 y S6, no se promete): arranque a ventana usable < 1,5 s; reposo ≈ 0 % de CPU; instalador < 150 MB; memoria en reposo < 200 MB con WebView2.

## 13. Límites conocidos

yt-dlp y gallery-dl dependen de que los sitios no cambien; actualizar suele arreglarlo. Contenido privado o restringido puede seguir sin poder bajarse con sesión. Sin SmartScreen limpio hasta que haya firma de código. Solo x64 en la 0.1.
