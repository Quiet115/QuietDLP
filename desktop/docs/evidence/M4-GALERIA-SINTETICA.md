# M4 · Ensayo del motor de galerías

20 de noviembre de 2026. Verifiqué el SHA-256 de gallery-dl 1.32.20 y lo ejecuté en una carpeta aislada con la configuración predeterminada externa desactivada y sin pedir credenciales. El motor consultó una página de prueba a través de un servidor en 127.0.0.1. La página contenía tres imágenes generadas y una referencia repetida. El servidor solo atendió al dominio sintético del ensayo. [Opciones del motor](https://github.com/mikf/gallery-dl/blob/master/docs/options.md).

La consulta JSON enumeró las tres imágenes una sola vez y en el orden esperado. Recibió el HTML sin solicitar las imágenes. Una segunda ejecución con el rango 1–2 guardó el PNG y el JPEG en la carpeta aislada. Ambos conservan el SHA-256 de su fuente. El servidor no recibió ninguna petición por el WebP, y el archivo de control que ya existía quedó intacto.

El ensayo ejecutó el motor fijado directamente. La app aún debe validar los resultados de la consulta, conectar el proceso a la cola y registrar la publicación individual de los archivos. Quedan las fotos de perfil, las galerías remotas, las sesiones, la cancelación y la presentación desde una galería. Registros locales en spikes/work/m4-gallery-local-20261120.mjs y spikes/evidence/m4-gallery-local-20261120.json.

## Vista previa desde QuietDLP

En Avanzado, «Buscar fotos en este enlace» consulta el enlace actual con el binario incluido. Usa el ejecutor de procesos y el límite de tiempo de la inspección. La consulta conserva el orden del motor, descarta las repeticiones y los resultados que no sean fotos, examina hasta 100 entradas y da aviso si alcanzó el límite. La interfaz recibe el recuento y hasta cinco nombres para revisar. Las direcciones de cada foto quedan fuera de la respuesta a la ventana. La consulta no conecta sesiones ni claves.

La prueba roja comprobó que faltaba el analizador. Las dos pruebas de análisis verificaron datos dañados, repetidos, archivos de audio, direcciones con credenciales, nombres de presentación y el límite, incluso cuando las primeras 100 entradas no contienen fotos. La prueba explícita abrió el ejecutable fijado, ejecutó la vista previa sobre una URL de imagen en bucle invertido y obtuvo una entrada. El socket de la prueba no recibió conexión y la carpeta temporal no dejó limpieza pendiente. Registro local m4-gallery-preview-real-20261120.log.

En la ventana de Windows, abrí Avanzado y usé un enlace sintético de bucle invertido. Escape canceló el aviso y dejó el resultado vacío. Al repetir y permitir la consulta, apareció «1 foto encontrada» y el nombre synthetic.png. Al editar el enlace desapareció la vista previa anterior. No se creó archivo de cola ni se descargó ningún archivo. Los ajustes conservaron su SHA-256 y QuietDLP cerró con código cero.

Pasaron 594 pruebas ordinarias, la prueba explícita con el motor real, formato, Clippy, compilación y la inspección PE. SHA-256 del ejecutable eea092343671ac12d17ef6c182550f42bf67d1e7cd1cbb61e3ffd03a4ec948a4. Registros m4-gallery-preview-check-20261120.log, m4-gallery-preview-ui-20261120.json y m4-gallery-preview-pe-20261120.json. Queda descargar desde la selección y publicar cada archivo desde la cola. La vista previa no valida los bytes de las fotos anunciadas.
