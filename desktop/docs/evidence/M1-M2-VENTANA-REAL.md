# M1/M2 · Primera verificación de la ventana real

Comprobado el 2026-11-18, 14:45 Bogotá. Sebas autorizó expresamente volver a abrir QuietDLP en esta conversación. La autorización anterior había caducado; ya no hay una autorización de apertura pendiente. Esto no acredita instalación ni concede permiso para cuentas, perfiles reales, firma, publicación o datos de producción.

## Ejecutado

- Apertura del ejecutable release real mediante Computer Use, con --data-dir en test-data/gui-authorized-20261118-a. Lanzador desechable de Rust en spikes/S2-gui-authorized-20261118 solo añade esa ruta; no cambia el ejecutable de producto ni las rutas de producción. Startup crea su marcador e identidad de instancia; WebView usa su propio perfil. Dos errores de continuidad del controlador se resolvieron al reiniciar su sesión. El lanzador no tiene ventana y la herramienta avisa de ello; se seleccionó después la ventana real devuelta por list_windows.
- Ventana real 1120 de ancho configurado, captura de 1122 con marco. Árbol de accesibilidad con campo de enlace, selectores etiquetados, navegación, botones y barra de progreso. Se comprobó visualmente el recorrido Tab enlace → calidad → tipo → leer detalles → descargar y Enter para admitir el trabajo. Esto no equivale a Narrator ni al recorrido completo de todas las pantallas.
- Vídeo propio generado con los motores fijados: testsrc2 y tono, H.264/AAC, 30 s, 320×180, 2561895 bytes. SHA-256 299b61f0448f467a286341412c8aac9ed31ae0101b15b7fa05892b1fcacb43b2. Servidor solo 127.0.0.1 con rangos y transferencia lenta para observar progreso, sin sitios externos ni cuentas.
- El primer servidor dentro del entorno restringido no era accesible: conexión EACCES desde cliente restringido y timeout desde host. La app mostró reintentos, y Pausa desde Detalles dejó el mismo id persistido en pausa. No se considera fallo demostrado del producto: el fixture estaba en un entorno de red distinto. Se repitió el servidor en el contexto host autorizado; HEAD dio 200 y tamaño correcto antes de repetir.
- Segunda descarga desde la ventana: progreso real observado 83,664 % y anuncio 75 %, final Terminada 100 %, archivo en outputs aislado y fila visible en Historial. SHA completo del archivo y registro coincide con la fuente, mismo tamaño e identidad NTFS de 128 bits registrada. No se publicó en Vídeos reales del usuario.
- Diálogo de detalles: Pausa y Escape comprobados. La actualización de estado/árbol de accesibilidad puede llegar después de la acción, y se volvió a observar antes de reutilizar controles. Los elementos cambiados durante progreso no se accionaron con índices obsoletos.
- Ajustes → Idioma: selección de Español con teclado y guardado real en settings.json. Alt+F4 cierra la app; reapertura de la misma carpeta conserva español, id/estado en pausa y fila completada. El archivo final conserva su SHA y el Historial vuelve a mostrar 1 de 1 tareas y Terminada 100 %. La reapertura también incorpora solo el ajuste CSS de M5 descrito en M5-ESPACIADO-BARRA.
- Muestra de reposo del proceso Rust: 2,026 s, delta CPU 0,0 s, working set 36372480 bytes y memoria privada 6205440. No incluye hijos WebView2, no demuestra el presupuesto total ni sustituye una medición larga.
- Ventana de pruebas cerrada al terminar este recorrido; se detuvieron exactamente los dos servidores propios identificados por sus comandos del fixture. Se conservan datos/evidencias para reproducir, sin borrar descargas ni carpetas.

Evidencias locales ignoradas: spikes/evidence/gui-real-flow.json, gui-local-media.json, gui-local-media-host.json, gui-core-idle.json y gui-authorized-20261118-stderr.log. La fuente desechable del fixture permanece bajo spikes/S2-gui-authorized-20261118.

## Sigue pendiente

M1 y M2 permanecen abiertos. No se ejecutó instalación/desinstalación ni registro de protocolo, actualización por instalador, arranque cronometrado a ventana usable, memoria total con WebView2, E1 de cierre forzado/reanudación sobre esta ventana, sesiones de prueba S5 completas, ni el resto de verificaciones de riesgo/licencias. El permiso de apertura sí está recibido y utilizado; no debe seguir figurando como bloqueo global de GUI.

Tampoco se acreditan Narrator, alto contraste ni escala de Windows 200 %. El intento de arrastrar el borde no cambió el tamaño observado; tamaño mínimo queda sin comprobar. Alt+Espacio abrió un lanzador externo del sistema: no se introdujo ni ejecutó nada en él; se volvió a activar QuietDLP y se abandonó esa vía de redimensionar. Ningún ajuste de Windows cambiado.

Observación para M5: el texto de estado en algunas filas parece quedar recortado verticalmente en la captura real, tanto en cola como historial. Queda por contrastar la caja/line-height y reproducir antes de corregir; no se declara pasada la revisión completa de filas. La captura que envió Sebas de etiquetas/selectores sí corresponde a un defecto de espaciado corregido y comprobado por separado.
