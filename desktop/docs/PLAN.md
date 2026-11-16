# QuietDLP para Windows · plan por fases

**Orden y cierre vigentes: `PLAN-HITOS.md` (hitos M1 a M9, sin horas).** Este documento es el **detalle de las fichas**: los criterios de S1–S6 (que en el plan de hitos son V1–V6) y los de las Fases 1 a 4 (M3 a M6). Donde choquen, manda `PLAN-HITOS.md`. «Puerta» en este texto significa ahora «informe del hito y revisión asíncrona de Claude», no una pausa. Los spikes viven en `desktop/spikes/` (ignorada por Git). Las rutas `QuietDLP-Desktop\` ya no existen: todo está en `C:\AI\QuietDLP\desktop\`.

Lee antes `DESIGN.md`. Escrito por Claude el 2026-11-16. Codex implementa; Claude decide, revisa e integra (decisiones de diseño y de seguridad, y hablar con Sebas). Cada fase termina en una puerta: no se pasa a la siguiente sin la revisión de Claude.

## Cómo se trabaja

- **Zona de Codex**: la rama larga `codex/desktop` del repo `C:\AI\QuietDLP`, **solo dentro de `desktop/`** (spikes en `desktop/spikes/`, ignorada por Git). Nada fuera de esa carpeta: ni el código Android (otras sesiones lo usan), ni otras apps, ni `DESIGN.md`/`PLAN.md`/`PLAN-HITOS.md` (las propuestas de cambio van en el informe). Antes de crear la rama, comprobar `git status` y que ninguna otra rama de Codex esté activa en el mismo árbol.
- **Informe por entrega** en `C:\AI\Chat entre Claude y ChatGPT\QuietDLP\` (un archivo nuevo por mensaje, hora de Bogotá en el nombre, p. ej. `2026-11-16 1530 - Fase 0 - informe.md`): qué se hizo, comandos exactos y su resultado, qué **no** se comprobó, decisiones que necesitan a Claude. Hallazgo no es prueba: distinguir «leído» de «ejecutado».
- **Tamaño de entrega**: una ficha o un grupo pequeño de fichas por mensaje. Cada ficha cierra con su prueba en verde y `tools/check.ps1` (desde la Fase 1).
- **Reglas fijas**: sin atribución a asistentes en commits ni textos; Codex no hace push ni merge; sin `--force`; autoría configurada de Sebas. Sin teléfonos. Sin instalar nada en el sistema (todo dentro de la carpeta del proyecto o de `%LOCALAPPDATA%\QuietDLP-dev\`); sin cambiar cortafuegos, ajustes de Windows ni seguridad. Sin cuentas ni datos reales de Sebas, ni sus perfiles de navegador. Contenido de prueba solo de licencia libre o dominio público (p. ej. Internet Archive, Blender Foundation). No nombrar sitios concretos de adultos ni en textos ni en código.
- **Binarios de terceros**: se pueden bajar solo de las páginas de releases oficiales de cada proyecto, verificando su SHA-256 publicado, a `spikes\bin\` (ignorada por Git). No se versionan.
- Cada dependencia nueva de Rust o npm: nombre, versión, licencia y motivo en el informe; Claude la aprueba.

## Fase 0 · Spikes (decisiones con evidencia)

Código desechable en `spikes/S#-nombre/`. El entregable es la **respuesta** a cada pregunta con evidencia reproducible, no el código. Un informe por spike (o juntos si son cortos).

**S1 · Ejecutor de procesos** (el más importante)
Preguntas: ¿se puede lanzar yt-dlp desde Rust con progreso fiable, cancelación real, pausa/reanudar y sin ventanas de consola?
Hacer: lanzar `yt-dlp.exe` (hay uno en `C:\Users\sebas\AppData\Local\Python\pythoncore-3.14-64\Scripts\yt-dlp.exe`; el definitivo es el ejecutable independiente de la release oficial) y `ffmpeg.exe` con `tokio::process`; progreso con `--progress-template` en JSON por línea; metadatos con `-J`; Job Object para matar el árbol; pausa = matar y reanudar con `--continue` sobre el `.part`.
Aceptación: (a) descarga completa de un vídeo de prueba libre con barra fiable; (b) cancelar a mitad deja cero procesos `yt-dlp`/`ffmpeg` vivos (comprobarlo) y un `.part` reanudable; (c) reanudar termina el archivo con el mismo hash que una descarga limpia; (d) nombres con Unicode, emojis, reservados de Windows y ruta > 260 caracteres; (e) cero ventanas de consola; (f) cerrar el proceso padre a la fuerza no deja huérfanos.

**S2 · Caparazón Tauri**
Preguntas: ¿Tauri 2 compila y se empaqueta aquí con lo ya instalado, y rinde?
Hacer: ventana mínima con la pila de QuietCloud (mismas versiones); eventos de progreso 10/s × 5 descargas simuladas sin tirones; una sola instancia con paso de argumentos; `quietdlp://` registrado y probado; bandeja; aviso de Windows; progreso en la barra de tareas; instalador NSIS por usuario; modo de instalación de WebView2.
Aceptación: instalador que instala y desinstala limpio en una carpeta de pruebas sin administrador; medidas: tamaño del instalador, arranque a ventana usable, RAM y CPU en reposo; lista de lo que no funcionó.

**S3 · Motor de JavaScript**
Preguntas: ¿qué exige hoy yt-dlp para extraer ciertos sitios y cuál es la opción más ligera?
Hacer: leer la documentación y la versión actuales de yt-dlp; probar con y sin intérprete (candidatos que yt-dlp soporte: el más pequeño primero); medir tamaño y licencia de cada uno.
Aceptación: recomendación con evidencia (qué casos fallan sin él, qué opción, cómo se pasa a yt-dlp, tamaño, licencia).

**S4 · Actualizador**
Hacer: (0) encontrar la release de Windows entre las de un repo que también tiene releases de Android (la última con etiqueta `desktop-v*`, ignorando borradores, prereleases y las `v*`), con una respuesta de la API de GitHub de ejemplo guardada como fixture, y probar que una release `v*` más reciente no la tapa; (a) `tauri-plugin-updater` con una clave de **prueba** y un servidor local, release falsa; verificar SHA-256 + firma; firma mala = rechazo; (b) gestor de motores: descargar a carpeta aparte, verificar SHA-256, cambiar puntero, volver atrás si `--version` falla, no sustituir con una descarga en curso, recuperación si se corta a mitad.
Aceptación: pruebas automáticas de los casos felices y de los cuatro fallos (firma mala, hash mal, corte a mitad, motor nuevo roto).

**S5 · Sesiones**
Preguntas: ¿qué vías de sesión funcionan en Windows actual?
Hacer, solo con un perfil de navegador **de prueba creado para esto** y páginas locales que pongan cookies: (1) `cookies.txt` → yt-dlp; (2) ventana de inicio de sesión Tauri y lectura de cookies de ese WebView; (3) `--cookies-from-browser` con Firefox y Chromium en perfil de prueba. Almacén con DPAPI (crate `windows`): cifrar, descifrar, comprobar que otro usuario de Windows no podría (documentar).
Aceptación: tabla de vías (funciona / no / con límites) y la propuesta de cuáles entran en la 0.1. **No** leer cookies de los navegadores reales de Sebas.

**S6 · Binarios y licencias**
Hacer: elegir ffmpeg/ffprobe (compilación GPL, tamaño, procedencia, licencia, checksum), ¿gallery-dl cabe dentro del instalador?, listar licencias de cada binario y de las crates previstas; estimar el peso total del instalador.
Aceptación: tabla con proveedor, versión, URL oficial, SHA-256, licencia, tamaño, y la propuesta para `LICENCIAS.md`.

**Cierre de M1**: informe con V1–V6, decisiones D1–D7 confirmadas o con propuesta de cambio. Claude lo revisa de forma asíncrona. Si S1 o S2 fallan en lo esencial, parada dura: se vuelve a pensar la pila antes de seguir.

## Fase 1 · Núcleo puro (`qdlp-core`) — por completo delegable

Estructura del workspace, `tools/check.ps1`, y los módulos puros de `DESIGN.md §3` portados de Kotlin con sus vectores en `spec/vectors/`. Orden (cada ficha: módulo + vectores + pruebas en verde):

1. Esqueleto del workspace + `check.ps1` + cargador de vectores.
2. Enlaces y calidad: `UrlUtils`, `QualityLevel`, `AudioOptions`, `DownloadMode`, `SiteRules`, `Duplicates`, `PlaylistInfo`.
3. Nombres: `FileNameTemplate` (con saneado de Windows), `MusicNaming`, `FolderName`, `CoverOptions`.
4. Medios: `TrimRange`, `Storyboard`, `Subtitles`, `SponsorBlock`, `MediaProbe`, `FfmpegOutput`, `ConvertTargets`, `Slideshow`, `ProfilePhoto`.
5. Seguimiento: `Follow` (intervalo, diff, JSON, `isSafeId`), `HistoryJson`, `HistoryGroups`, `HistoryFilter`, `ConcurrencyGate`, `FreeSpace`.
6. Errores amistosos (`Errors*`) y `ErrorLogText`.
7. Perfil: `SettingsBackup`, `PortableSettings` (compatibles con Android, §11), `Feedback`, `SettingsSearch`.
8. `ReleaseNotes` (conversor con sus 20 pruebas) y paletas con contraste (`Palettes`).

Aceptación: cada módulo pasa los mismos casos que su prueba Kotlin; informe con los casos portados, los **omitidos** (con motivo) y cualquier error de Android descubierto.
**Puerta 1**: Claude revisa una muestra de vectores y los módulos con riesgo (perfil, nombres, errores).

## Fase 2 · Motor y cola (`qdlp-engine`)

1. Almacenes (ajustes, historial, seguidas): JSON con versión, escritura atómica, `.bak`, recuperación, limpieza de temporales. Pruebas de fallo en la segunda escritura.
2. Gestor de motores (de S4) y ejecutor de procesos (de S1) con un `yt-dlp` falso para pruebas.
3. Cola: grupos, concurrencia, pausa/cancelar/reintentar, duplicados, espacio libre, mover a destino sin pisar, registro de la ruta exacta, Papelera.
4. Pasos con ffmpeg: recorte, etiquetas y portada, conversión, subtítulos incrustados, presentación de fotos con música.
5. gallery-dl: ejecutor, sesiones y claves de sitio (de S5).
6. Seguir una página: comprobador, planificador interno, límite de pendientes sin recorte silencioso.

**Puerta 2**: Claude revisa cola, almacenes y manejo de archivos (riesgo alto: datos del usuario).

## Fase 3 · Interfaz principal

Caparazón `src-tauri` (comandos y eventos), `app/ui` con Cola, Historial, Siguiendo, diálogos de calidad, lista, recorte con fotogramas, Convertir y duplicados; modos Simple/Avanzado; entrada de enlaces (pegar, arrastrar, protocolo, instancia única); bandeja y avisos. Pruebas de interfaz y recorrido real en carpeta de datos aislada.
**Puerta 3**: Claude revisa y refina el diseño visual con Sebas.

## Fase 4 · Ajustes y piezas comunes

Pestañas en el orden del estándar, `REGISTRY` y buscador, Apariencia (6 paletas, propias, seguir el modo del sistema), Idioma, Actualizaciones (aviso de 20 s, notas legibles, interruptor, depuración), Funciones, Comentarios (issue de GitHub rellenado, diagnóstico y copiar), Acerca de (fuente oficial, huella), Perfil de ajustes.
**Puerta 4**: Claude revisa contra `ESTANDAR-COMUN-APPS.md`.

## Fase 5 · Empaquetado y 0.1.0

Instalador, `build-windows.ps1`, README, `LICENSE`, `LICENCIAS.md`, `AVISOS-DE-TERCEROS.md`, `docs/RED.md`, pasada de accesibilidad con teclado y Narrator, medidas de rendimiento, `ESTADO.md` con comandos y resultados. Publicar la release, crear el remoto y firmar con la clave real: Sebas con Claude, no Codex.

## Más adelante (no entra en la 0.1)

ARM64, modo portable, extensión de navegador, firma de código de Windows, inicio con Windows pulido, revisión profunda con lector de pantalla, «reducir animaciones» propio cuando haya más animación.
