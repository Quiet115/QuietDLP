# M4/M6 · Datos que impiden iniciar

Comprobado el 2026-11-17, 03:54 Bogotá. Lectura previa: los errores de carga de ajustes o cola se propagaban desde setup hasta el `expect` del Builder. No se abrió la ventana para reproducir ese cierre.

La aplicación ahora mantiene uno de dos estados: servicios disponibles o error de arranque con clave fija. Un fallo no instala servicios por defecto: los diez comandos de procesamiento/ajustes exigen el estado disponible antes de acceder a motores o archivos. Snapshot devuelve solo la clave de error en ese caso; salir no intenta acceder a una cola inexistente. La interfaz presenta explicación EN/ES y selector de idioma solo en memoria, sin controles operativos ni escritura automática. No hay reset, borrado ni importación automática.

Tres pruebas nativas agrupadas ejercitan inicialización nueva, recuperación de backup válido, ajustes y backup dañados, ajustes futuros y cola futura con backup viejo. Comparan los bytes conservados y comprueban que no hay cola utilizable en el estado bloqueado. Las primeras ejecuciones fallaron por API ausente; tras introducir la inicialización protegida pasaron. Una prueba UI comprueba las claves admitidas y que contenido desconocido nunca se use como texto. No se ejecutaron IPC ni la ventana en esta ficha.

`tools/check.ps1 -Shell` completo correcto: 172 Rust núcleo/motor, 12 nativas, 27 UI y siete herramientas; formato, Clippy, sintaxis, release y PE x64/GUI/manifiesto único/timestamp cero. Quedan por verificar el aspecto y accesibilidad del error real y ampliar la recuperación de datos del producto. No cierra ningún hito; el instalador previo no incluye esta ficha.
