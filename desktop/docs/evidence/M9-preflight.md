# M9 · comprobaciones previas de instalador

## Snapshot nuevo, 2026-11-17 19:24 Bogotá

Instalador con cinco motores, entrada de protocolo restringida y avisos Rust/procedencias/GPL: 107467423 bytes, SHA e7dcb78c017c999a5684ce67ddcdcbf360f8681affbbdd7fb15b1a5a23b69510. Construcción completa correcta: 180 Rust núcleo/motor, 14 nativas, 35 UI, 12 herramientas; release/PE. Firma del archivo con clave nueva de prueba y plugin oficial repetida 19:23: buena aceptada, firma/bytes/longitud/versión alterados rechazados, sin instalar. Ensayo verifica archivo real, nueve hitos pendientes, latest=false. Receta compilada incluye avisos y hooks HKCU; no registro, extracción, instalación ni ventana reales. Reproducibilidad de 02:43 se conserva como evidencia histórica de aquel snapshot; no se atribuye al nuevo. Detalle M1-PROTOCOLO-INSTALADOR.md.

Actualizado el 2026-11-17, 02:47 Bogotá. Ningún hito cerrado.

## Última reconstrucción, 02:43

Dos construcciones con un segundo enlace forzado de la misma fuente dieron exactamente los mismos bytes de aplicación e instalador. Se cambió solo la fecha de modificación de main.rs para forzar Cargo; se restauró después. El registro del segundo build confirma compilación release (30,70 s), no solo reutilización de la salida anterior.

- Aplicación SHA-256 en ambas: `c836d52c15089df8e192b00d3ff411f3020380484deb3a8e3f04c05e034005b6`.
- Instalador SHA-256 en ambas: `94ea41bf99ac993004fb3e5fd5029b57fe16fdb1ead4de15fcf992d2f9bfac10`, 107368667 bytes (102,39 MiB).
- La aserción inicial sobre el PE real falló: timestamp 1794899006 frente a 0. El enlace GNU de esta aplicación incorpora ahora `--no-insert-timestamp`, según el [manual de GNU ld](https://www.sourceware.org/binutils/docs/ld/Options.html). La inspección obligatoria de la aplicación exige timestamp cero además de arquitectura, subsistema y manifiesto.
- NSIS incluye un hook de compilación mínimo con `SetDateSave off`, de acuerdo con el [manual NSIS](https://nsis.sourceforge.io/Docs/Chapter4.html#4.8.2.7) y la [extensión mediante hooks de Tauri](https://v2.tauri.app/distribute/windows-installer/#extending-the-installer). El paquete deja de almacenar fechas de modificación del equipo de construcción para sus archivos; los archivos instalados reciben la fecha de instalación. Los datos del usuario no son entradas del paquete.
- Ambos scripts completos pasaron: 164 Rust núcleo/motor, 8 nativas, 25 UI y 7 herramientas; release/manifiesto. Reproducibilidad medida en la misma carpeta/equipo/herramientas y caché, con el ajuste pendiente de commit durante la comparación. No prueba dos entornos limpios ni otra cadena de herramientas.
- Firma de prueba del instalador nuevo repetida 02:45: acepta firma válida y rechaza firma, bytes, longitud y versión alterados. Ensayo de publicación volvió a verificar el archivo nuevo y mantuvo todos los hitos pendientes. Sin ejecutar el instalador ni abrir ventana. Evidencia ignorada `reproducibility.json`, `installer-signature.json`, `release-dry-run.json`.

## Construcción anterior, 02:31

- `build-windows.ps1` generó un instalador NSIS 0.1.0 con los cinco motores verificados: 107378564 bytes (102,40 MiB), SHA-256 `43934f7eaf7ec145c8523e65ae607699488e83cd5edc61116a2e824db0d9773d`. `dist/build.json` y el binario son artefactos ignorados. Este registro identifica esta construcción, no una futura reconstrucción bajo el mismo nombre.
- La receta NSIS generada incluye yt-dlp, ffmpeg, ffprobe, gallery-dl, qjs y WebView2Loader.dll; modo currentUser y carga x64. El ejecutable principal importa ese loader y el archivo está junto al binario. Se inspeccionaron entradas/receta; no se extrajo ni instaló el contenido comprimido. La revisión de avisos/licencias continúa abierta.
- Primer arranque del compilador NSIS falló con error Windows 623 bajo la restricción del entorno. Comprobar `/VERSION` fuera de esa restricción, mediante aprobación automática, dio 3.13; repetir el script autorizado generó el artefacto. No se cambió Windows ni se ejecutó el instalador.
- `tools/artifact.mjs`: vuelve a leer el archivo real en el único destino generado, valida tamaño, forma PE, huella y estabilidad durante lectura; rechaza nombres/versiones/rutas ajenos. Lectura por bloques de 64 KiB. Es comprobación de integridad contra el registro, no prueba de autenticidad de un registro arbitrario. Tres pruebas primero rojas por módulo ausente y luego verdes; incluyen bytes alterados, longitud errónea y archivo no reconocible.
- `tools/release-policy.mjs desktop-v0.1.0` ejecutado en modo ensayo: verificó ese archivo; published=false, readyForPublication=false y M1–M9 pendientes. Argumentos solo propuestos, ruta concreta y `--latest=false`. No crea etiquetas ni llama a GitHub.
- `tools/verify-installer-signature.mjs`, 02:25: firmó exactamente ese instalador y versión 0.1.0 con una clave nueva de prueba, generada en una carpeta única ignorada. El actualizador oficial 2.14.1 con runtime simulado aceptó la firma buena y rechazó firma inválida, bytes modificados, descarga incompleta y manifiesto con versión sustituida. Verificó hash del archivo aceptado; nunca llamó a instalar. Firma de actualizador de prueba; firma de código de Windows y claves reales corresponden a Sebas. Evidencia ignorada `spikes/evidence/installer-signature.json`.
- `tools/check.ps1 -Shell`: 164 pruebas Rust núcleo/motor, 8 nativas, 25 UI, 7 de herramientas; formato/Clippy/sintaxis, release y manifiesto correctos. La prueba anterior de firma añade un ensayo ignorado ejecutado aparte.

Pendientes M9: repetir reproducibilidad desde entornos limpios, instalar/actualizar/desinstalar de forma aislada y lista final tras cerrar M1–M8. No se elude la autorización pendiente para abrir la app. El artefacto sigue siendo de desarrollo, sin instalación ni publicación.
