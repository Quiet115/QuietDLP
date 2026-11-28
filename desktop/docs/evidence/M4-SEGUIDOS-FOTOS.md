# M4 · Seguir vídeos y fotos

28 de noviembre. Pedido de Sebas: una página seguida debe poder descargar vídeos y fotos.

- Elección al seguir: vídeos y fotos (predeterminada), solo vídeos o solo fotos. Los vídeos salen del programa de vídeo y las fotos del de galerías, así que nada se lista dos veces.
- Se guarda como Android: `engine` YTDLP con `media` BOTH para ambos; GALLERY para fotos. Las páginas anteriores no cambian.
- Si al seguir solo se puede leer un tipo, se sigue ese y la tarjeta lo dice. En una revisión, el tipo que falla se anuncia y el otro se conserva.
- Cada foto es un trabajo de foto con su propio recibo. Un archivo de nombre único cuyo enlace solo cambia de firma no vuelve a aparecer.

Comprobado: `tools/check.ps1` (485 pruebas de Rust, 36 ignoradas; 187 de JavaScript y herramientas), 62 pruebas nativas (2 ignoradas), Clippy, y la pantalla de Siguiendo en la ventana de desarrollo.

Sin comprobar: ninguna página real ni los motores reales en este recorrido; la revisión con fallo parcial no tiene prueba propia; no se compiló release.

Límites: los vídeos que solo lista el programa de galerías no se descargan en Windows; una foto pendiente cuyo enlace caduque falla al descargar (falta resolverla de nuevo); la elección no se cambia en una página ya seguida; la vista de galería tiene su límite de lectura.
