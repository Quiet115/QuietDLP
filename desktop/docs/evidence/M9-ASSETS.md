# M9 · Recursos de interfaz empaquetados

Comprobado el 2026-11-17, 03:37 Bogotá. La configuración incorpora `app/ui` de forma recursiva. Antes de corregirlo, una prueba del contexto real generado por Tauri encontró nueve recursos: los siete del producto y dos módulos de pruebas Node. Es una inclusión de archivos de desarrollo confirmada, no una vulnerabilidad explotada.

Las pruebas se movieron a `app/tests/ui`; se actualizaron sus importaciones y el directorio que recorre `tools/check.ps1`. No se añadió staging, dependencias ni un paso manual de compilación. `src/assets.rs` inspecciona el proveedor de recursos generado y exige la lista exacta de los siete archivos del producto, con sus rutas de CSS/JS intactas. No crea Builder, ventanas, perfil ni WebViews.

Regresión ejecutada antes del cambio: fallo por `/tests/conversion.test.mjs` y `/tests/model.test.mjs` incluidos. Después, `tools/check.ps1 -Shell` correcto: 171 Rust núcleo/motor, nueve nativas (incluida esta comprobación), 25 UI, siete herramientas, formato, Clippy, sintaxis JS, compilación release e inspección PE x64/GUI/manifiesto único/timestamp cero. El instalador anterior no se reconstruyó en esta ficha; las pruebas visuales e instalación siguen pendientes. No cierra M9.
