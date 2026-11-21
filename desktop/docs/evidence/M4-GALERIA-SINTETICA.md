# M4 · Ensayo del motor de galerías

20 de noviembre de 2026. Verifiqué el SHA-256 de gallery-dl 1.32.20 y lo ejecuté en una carpeta aislada con la configuración predeterminada externa desactivada y sin pedir credenciales. El motor consultó una página de prueba a través de un servidor en 127.0.0.1. La página contenía tres imágenes generadas y una referencia repetida. El servidor solo atendió al dominio sintético del ensayo. [Opciones del motor](https://github.com/mikf/gallery-dl/blob/master/docs/options.md).

La consulta JSON enumeró las tres imágenes una sola vez y en el orden esperado. Recibió el HTML sin solicitar las imágenes. Una segunda ejecución con el rango 1–2 guardó el PNG y el JPEG en la carpeta aislada. Ambos conservan el SHA-256 de su fuente. El servidor no recibió ninguna petición por el WebP, y el archivo de control que ya existía quedó intacto.

El ensayo ejecutó el motor fijado directamente. La app aún debe validar los resultados de la consulta, conectar el proceso a la cola y registrar la publicación individual de los archivos. Quedan las fotos de perfil, las galerías remotas, las sesiones, la cancelación y la presentación desde una galería. Registros locales en spikes/work/m4-gallery-local-20261120.mjs y spikes/evidence/m4-gallery-local-20261120.json.
