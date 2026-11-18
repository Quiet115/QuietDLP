# M4 · Cambiar opciones sin perder descubrimientos

Ficha del 2026-11-18. FollowStore incorpora set_automatic y set_interval como cambios independientes dentro de la misma transacción atómica ya utilizada por los descubrimientos. Actualizan solo su campo; mantienen pendientes, vistos, contador de descargas, fecha de revisión y configuración restante. El intervalo reutiliza los límites portables: 0,026 días pasa a 0,03, cero a 0,02, 5.000 a 3.650 y NaN a un día. No se borra el contador para representar «Nuevo»: es numeración acumulada, como en Android.

Las API ausentes fallaron primero en las pruebas dirigidas; después pasaron. Una prueba adicional fuerza un fallo real al impedir el backup: ni memoria ni bytes ni notificación avanzan. Repetir los valores actuales no escribe ni notifica, y un ID inexistente devuelve NotFound. Dos cambios concurrentes, uno por campo, sobreviven juntos al reinicio sin sustituirse.

Integración con el planificador existente, sin nueva lógica de temporización:

- Activar automático despierta el controlador y admite el pendiente aunque la próxima revisión no venza; conserva la fecha, incrementa contador/vistos una vez y reabre igual.
- Acortar de 3.650 días a uno una página revisada hace dos días la vuelve vencida y la revisa sin reiniciar. Al ser manual mantiene su descubrimiento pendiente y no crea trabajo.
- Se observan estado persistido y cola, no contadores transitorios de un canal watch que puede agrupar informes.

Se amplía además la prueba pública de cierre: interrumpir shutdown_checked con pausas todavía sin confirmar conserva la marca pendiente; un nuevo intento las guarda, reabre los mismos trabajos y permite reanudar/cancelar después. Es una regresión del contrato existente, sin cambio adicional del cierre en esta ficha.

Pruebas dirigidas: 13 de almacén, 11 de planificador y seis de cierre correctas. Logs ignorados m4-follow-automatic-red/green.log, m4-follow-interval-red/green.log, m4-follow-options-and-stop-drop.log, m4-follow-auto-wake.log y m4-follow-options-scheduler.log. tools/check.ps1 -Shell completo correcto: 303 Rust ordinarias, 25 nativas, 78 UI, 16 herramientas, formato/Clippy/sintaxis/release/manifiesto/PE timestamp cero. Log m4-follow-options-check.log.

Estas operaciones son del motor; todavía no hay comandos ni controles de seguimiento en pantalla. No es una prueba remota, ni una prueba de cuentas, ni cierra M4. M3 sigue siendo el único hito cerrado. Siguiente ficha: conservar ventana y ofrecer reintento si falla el guardado al salir. Sin nuevas dependencias, dispositivos, datos reales, instalación, firma real, push ni publicación.
