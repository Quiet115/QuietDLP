# M3 · Utilidades de enlaces y presentación

2026-11-18, 06:00 Bogotá. Comparación adicional por método con UrlUtils de Android 0.5.2; los 320 casos del inventario no enumeran todos los métodos de producto. M3 sigue abierto.

Se portaron extracción del primer enlace, reconocimiento de rutas de vídeo individual, host validado, indicio de dominio y abreviación. La extracción léxica conserva el primer token incluso malformado: requiere validación posterior antes de cualquier uso de red/proceso. La extracción múltiple conserva su validación y deduplicación previas. El indicio de dominio es solo presentación: no es una lista de sufijos públicos ni autoriza sesiones/cookies. Los IP permanecen completos. La abreviación respeta presupuesto UTF-16 sin cortar caracteres suplementarios y define presupuestos cero/uno.

Adaptaciones de seguridad: HTTP/HTTPS sin credenciales, límites reales de host y ruta/identificador no vacío para vídeo individual. La lectura Android mostró una comprobación de sufijo sin frontera que aceptaría un host parecido y una ruta corta vacía aceptada; es una observación por lectura, no una reproducción en Android ni un cambio de sus fuentes. Windows rechaza ambos casos en pruebas. No se conectan todavía estos métodos nuevos a pegado, sesiones o transporte.

Cuatro pruebas agrupadas primero fallaron por APIs ausentes y después pasaron. El control completo se registra en ESTADO.md e informe de esta ficha; url-utils-red.log y url-utils-check.log son evidencias locales ignoradas. No se probaron sitios externos, ventana ni dispositivos. Sin dependencias nuevas ni cambio al instalador anterior.
