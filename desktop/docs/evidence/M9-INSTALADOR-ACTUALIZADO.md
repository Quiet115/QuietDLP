# M9 · Instalador actualizado, procedencia y ensayo

Control posterior de 07:03: el paquete vigente y la corrección de orden no determinista están en M9-ORDEN-DETERMINISTA.md. Este documento conserva la evidencia histórica de 00:30; su huella y su repetición no describen el paquete vigente.

Comprobado el 2026-11-18, 00:30 Bogotá. Se regeneró el instalador de ensayo incluyendo los avances actuales, sin instalarlo, ejecutar la aplicación, tocar el registro ni publicar. No es una candidata aceptada: M1–M9 siguen abiertos.

`build-windows.ps1` añade revisión Git, indicador de cambios sin guardar, target y versión del compilador al registro del artefacto. Si HEAD cambia durante el build se detiene sin producir un registro final nuevo. El indicador dirty solo describe las comprobaciones de inicio/final; no acredita un entorno aislado ni detecta una modificación transitoria que se deshiciera entre ambas. Se comprobó sintaxis PowerShell y se ejecutó el script completo después de guardar el cambio.

| Dato | Resultado |
| --- | --- |
| Revisión de código | a04b1bdc517ad92d008f7190855a5ab86552a4d1 |
| Cambios sin guardar al compilar | false |
| Target | x86_64-pc-windows-gnu |
| Rust | 1.100.0 (0ef1bc386 2026-11-09) |
| Instalador | QuietDLP_0.1.0_x64-setup.exe |
| Tamaño | 107.603.442 bytes, 102,62 MiB |
| SHA-256 | 7c95f708b178a8653c14f6e9208ae26241402debec4111da0c9b4e0115e31164 |
| Estado del registro | unsignedTestBuild=true; acceptanceComplete=false; published=false |

El script verificó cinco motores, regeneró los mismos avisos Windows y ejecutó la suite completa: 212 Rust ordinarias núcleo/motor, 19 nativas, 68 UI y 12 herramientas correctas, formato/Clippy/sintaxis/release/PE. Doce assets de producto. Permanece el aviso conocido de updater declarado aún sin integrar. Fuentes de evidencia ignoradas: installer-refresh.log y dist/build.json.

Se repitió el empaquetado con la misma revisión/herramientas y caché existente. Los dos instaladores tienen el mismo tamaño y SHA completo. Esto prueba la repetición de ese empaquetado, no un build desde entorno limpio o un nuevo enlace completo. Evidencia installer-repeat-current.json.

Incidencia del ensayo: makensis no arrancó en el contexto normal por error de carga de DLL 623; se repitió en el contexto autorizado que había funcionado, sin modificar Windows. El intento fallido dejó en el ejecutable de trabajo el marcador NSS de Tauri; la repetición advirtió que no encontraba el marcador original UNK. Comprobación solo en memoria: sustituir ese único marcador reproduce exactamente la huella del ejecutable de trabajo anterior; no se modificó el ejecutable manualmente. El instalador repetido sí es idéntico al primero. El significado NSS/UNK se contrastó con platform.rs de tauri-utils 2.10.2 local. El funcionamiento del actualizador instalado no se ha ejecutado.

`verify-installer-signature.mjs` verificó el artefacto real con el plugin oficial 2.14.1 y una clave nueva exclusivamente de prueba: firma válida aceptada; firma mala, contenido alterado, descarga cortada y sustitución de versión firmada rechazados. Una integración Rust explícita adicional pasó en 23,99 s. Runtime simulado, sin ventanas o instalación. No se leyó ni generó una clave de producción. Evidencia installer-signature-current.log.

`release-policy.mjs desktop-v0.1.0` cotejó bytes/hash y devolvió dryRun=true, published=false, readyForPublication=false y bloqueo de los nueve hitos; los argumentos propuestos conservan --latest=false. No se ejecutaron esos argumentos. Evidencia release-current-dry-run.json.

Pendiente: instalación/actualización/desinstalación aisladas con datos, arranque real y resto de QA bloqueada de ventana, reproducibilidad desde otro entorno, integración del actualizador, licencias de motores/bibliotecas nativas/WebView2 y todos los criterios aún abiertos de M1–M8. El instalador de las 19:24 del día 17 queda como evidencia histórica anterior, no como último paquete.
