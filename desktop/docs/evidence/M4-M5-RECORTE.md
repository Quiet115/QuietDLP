# M3/M4/M5 · Recorte conectado

Comprobado el 2026-11-17, 19:01 Bogotá. `TrimRange` conserva el parser compatible con Android y añade validación de tiempos de formulario, longitud y argumentos fijos. Intervalo completo es una ausencia explícita de recorte; inicio negativo, orden inválido, fin fuera de la duración declarada y tiempo mal formado producen error. `spec/vectors/trim.json` cubre los siete casos Kotlin (incluido overflow); tres pruebas agrupadas nuevas y la prueba anterior del módulo los ejercitan.

La cola persiste `trim` opcional; filas anteriores sin ese campo siguen siendo válidas. Valida de nuevo antes de ejecutar, usa `--download-sections` y fuerza fotogramas en los cortes; nombre incluye intervalo sin dos puntos. Prueba con motor sintético comprueba rechazo previo al alta, argumentos, persistencia y reapertura. IPC admite tiempos y duración declarada, nunca argumentos del motor. La duración declarada acota el formulario; no es una autorización de acceso a archivos ni una segunda verificación del contenido remoto.

En Avanzado, tras leer los datos del enlace actual y conocer la duración, aparecen inicio/final y una explicación del coste de recodificar. Simple desactiva recorte. Editar el enlace invalida selección/datos; el detalle del trabajo muestra el intervalo. Textos y entrada de Funciones EN/ES. Prueba UI de selección explícita/metadatos vigentes y detalle con intervalo; no se abrió la ventana.

Ensayo real aprobado con clip AV generado de ocho segundos, servidor solo local y cinco motores verificados: vídeo H.264/AAC y MP3 del segundo 2 al 5, ambos de 3 s; nombres, huellas/identidades, persistencia y reapertura correctos. Original intacto SHA `d8d537df3712a7f301543300125a513310ca1cecadf5dbc24b64a52726476869`. Primer ensayo falló por servidor de prueba sin respuestas de rangos: diagnóstico directo confirmó fallo de búsqueda/lectura; al soportar 206/Content-Range pasó con seis peticiones de rangos. No hubo corrección del motor para ese fallo. Evidencia ignorada `trim-queue.json`.

`tools/check.ps1 -Shell` completo: 180 Rust núcleo/motor, 12 nativas, 35 UI y nueve herramientas; formato, Clippy, sintaxis, release y PE correctos. Sin nueva dependencia, Android, cuentas, publicación o instalación. Siguen pendientes previsualización con fotogramas, verificación visual/teclado/lector y limpieza de copias duraderas ya señalada. No cierra M3/M4/M5.

## Fotogramas del inicio y el final

22 de noviembre. Avanzado ofrece la vista previa cuando la inspección de un vídeo anuncia fotogramas. Admite los mismos tiempos que el recorte. Al pulsar el botón, el proceso nativo resuelve los dos instantes en la cuadrícula de la fuente. La ventana recibe imágenes PNG y tiempos para las etiquetas. Los enlaces de las cuadrículas quedan en memoria del proceso nativo.

La prueba del modelo comprobó la celda inicial, la última celda disponible y el rechazo de intervalos fuera de orden o duración. El ensayo con FFmpeg fijado recortó dos celdas de una cuadrícula generada. Comprobé el color rojo en la primera celda y azul en la segunda, su PNG y la retirada del temporal. Registro `spikes/evidence/m4-trim-frames-real-20261122.log`.

La prueba nativa confirmó que el resultado de inspección solo concede un identificador temporal. La siguiente inspección lo sustituye y el enlace de la cuadrícula nunca aparece en el resultado de la ventana. La batería general pasó 657 comprobaciones y Clippy. La primera tanda detectó que la prueba del motor ficticio usaba el mismo presupuesto de 150 ms para un cierre normal y para provocar un tiempo agotado. La repetición conservó ese presupuesto en el caso de espera y dio cinco segundos a los demás resultados. Registro `spikes/evidence/quietdlp-m4-m5-session-20261122.log`.

Quedan una prueba de la descarga de cuadrículas desde una fuente HTTPS compatible, la revisión visual en Windows y el ensayo en la candidata.

En el primer intento en Windows, la inspección falló antes de iniciar el motor. El proceso buscaba `photos_enabled` por índice en los ajustes. La clave es opcional y la copia aislada usaba los valores por defecto. Ajusté la lectura para respetar un `false` explícito de datos antiguos y habilitar las fotos si falta la clave. Pasaron las nueve pruebas de ajustes, con casos para valores ausentes, válidos y nulos.

En el ejecutable corregido, la fuente pública agotó el presupuesto de inspección y la ventana mostró el aviso recuperable. La repetición con el vídeo sintético y los mismos ajustes llegó a la fuente local después del aviso de dirección local. El servidor registró un GET y la ventana mostró el título «original». Ambas copias cerraron con código 0. La prueba local comprobó la inspección y dejó la cola vacía. Sigue pendiente mostrar los fotogramas con una fuente compatible. SHA-256 del ejecutable `60b97ca80b607ca25bb6da4400e41840249490629186c223fd0529e196f445cf`.

### Foco mientras se cargan los fotogramas

24 de noviembre. La interfaz perdía el foco al esperar la vista previa y lo movía a los fotogramas aun si la persona había pasado a Calidad. Una respuesta tardía también volvía a mostrar imágenes después de desactivar el recorte. El botón conserva el foco mientras espera. Si sigue enfocado al llegar la respuesta, el foco pasa a los dos fotogramas. Si se movió a otro control, la respuesta respeta ese cambio. Desactivar el recorte descarta la vista previa.

La interfaz renderizada con IPC simulado pasó en 1.392 × 982 y 696 × 490 con colores forzados. Dos activaciones durante la espera hicieron una sola petición. Se comprobaron los textos del inicio y del final y el descarte al desactivar el recorte. Quedan el recorrido con una cuadrícula HTTPS compatible en la aplicación instalada y la prueba con Narrator. Registros `spikes/evidence/m5-trim-preview-focus-red-20261124.log` y `spikes/evidence/m5-trim-preview-focus-green-20261124.log`.

### Recorte completo en Windows

24 de noviembre. Una URL directa permitió inspeccionar el título, aunque el motor no informó duración. La ventana mantuvo deshabilitado el recorte. Una página sintética con duración declarada de ocho segundos habilitó el control. En la ventana elegí los segundos 2 y 5. Detalles mostró «Intervalo elegido: 2–5 segundos» y FFprobe confirmó un MP4 H.264/AAC de 3,000 s. La huella del original se conservó y el resultado coincidió con su registro. La página se sirvió solo en bucle invertido. Queda el recorrido de la cuadrícula HTTPS. Registro `spikes/evidence/m4-trim-native-window-20261124.json`.

27 de noviembre. La ventana de Windows mostró dos PNG sintéticos de 192 × 108 píxeles generados con FFmpeg. El puente de ensayo solo sustituyó las respuestas de lectura del enlace y de fotogramas. En el primer recorrido se cortaron las etiquetas. Se acotó el tamaño de las imágenes y se ajustó el desplazamiento del panel al devolver el foco. La repetición con `9fa9b2cf…5586d` mostró completas las etiquetas «Inicio cerca de 0:00» y «Final cerca de 0:07», enfocó la vista previa y cerró con código cero. El ensayo no generó descargas. Queda la cuadrícula HTTPS de M4. Registro `spikes/evidence/m5-windows-frames-visible-20261127.log` y captura `spikes/evidence/m5-windows-generated-frames-20261127.png`.
