# M9 · Reconstrucción del instalador de prueba

2026-11-19, Bogotá. `build-windows.ps1` verificó cinco motores y los 274 archivos de dependencias Rust del grafo Windows. Luego pasó `tools/check.ps1 -Shell` con 370 pruebas Rust ordinarias, 38 nativas, 110 de interfaz y 21 de herramientas. Pasaron formato, Clippy, compilación de release e inspección PE. Tauri CLI 2.12.4 y NSIS 3.13 generaron y volvieron a compilar la receta estabilizada mediante su flujo normal. Se reutilizaron herramientas y cachés existentes. El registro marcó `sourceDirty: true` por la edición preexistente de `docs/DESIGN.md` que está fuera de este encargo.

| Dato verificado | Resultado |
| --- | --- |
| Revisión de código | `eb72d378fd6262e49d125f90b8649ca59d8c9e08` |
| Instalador | `QuietDLP_0.1.0_x64-setup.exe` |
| Tamaño | 108956011 bytes, 103,91 MiB |
| SHA-256 | `ede583e5a108b3f9f8387728be8276a7925c0588065a105034eedb0f0b69edc9` |
| SHA-256 de la receta final | `0a7b755e026bd9f3b81dd6beaffb0868eb7b8c6e56482962b54f5ad7abe7284b` |

Se cotejaron tamaño y SHA-256 del instalador con su registro. La receta que se compiló contiene nueve entradas de licencias, incluidos los avisos nuevos de WebView2 y de los motores. Incluye su retirada del directorio de instalación y carece de la opción de borrar datos y de órdenes de borrado en AppData. La retirada conservando datos queda por probar sobre una instalación real. El paquete fijo de M2 conservó su SHA-256 anterior y su copia instalada sigue pendiente del ensayo manual.

El ensayo de publicación verificó los bytes del instalador y mantuvo `published: false`, `readyForPublication: false` y `--latest=false`. El paquete sigue siendo de prueba. Quedan la reproducción desde un entorno limpio, la extracción o instalación para comprobar recursos, la actualización desde una instalación anterior, el ciclo de desinstalación, la revisión de licencias y los demás criterios de M9.

El plugin oficial de actualización 2.14.1 probó este mismo instalador con una clave generada para el ensayo y un servidor de bucle invertido. Una integración explícita pasó en 27,87 segundos. Aceptó el artefacto válido y rechazó firma inválida, bytes alterados, transferencia truncada y versión sustituida. El ensayo mantuvo el instalador sin ejecutar. Logs `spikes/evidence/m9-rebuild-signature-20261119.log` y `spikes/evidence/installer-signature.json`.

Evidencias locales `spikes/evidence/m9-rebuild-20261119-1550.log` y `spikes/evidence/m9-rebuild-20261119-1550-proof.json`.

2026-11-20. Repetí el ensayo sobre el mismo paquete. Coinciden los 108.956.011 bytes y el SHA-256. Pasaron diez pruebas de integridad, etiqueta y conservación de datos en la receta de retirada. El caso de ensayo usa nueve criterios sin marcar para comprobar el bloqueo. El estado del proyecto registra M3 cerrado. El resultado volvió a indicar `published: false`, `readyForPublication: false` y `--latest=false`. Log `spikes/evidence/m9-dry-run-20261120.json`. Quedan el ciclo real y la comprobación desde un entorno limpio.

Repetí la planificación con el estado real de los hitos. Los ocho abiertos siguen bloqueando la publicación y M3 queda fuera de esa lista. El verificador volvió a cotejar el mismo instalador con su registro de la revisión `eb72d37`. El ejecutable de prueba de M5 se compiló por separado. Registro `spikes/evidence/m9-current-milestones-20261120.json`.
