# PIPELINE · QuietDLP para Windows

Creado: 2026-11-16 · Última actualización: 2026-11-18, 22:21 Bogotá (Codex)

Plantilla de `app-pipeline`. Codex mantiene este archivo (casillas, fechas, decisiones, huecos, pendientes). Detalle de hitos: `docs/PLAN-HITOS.md`. Instrucciones de trabajo: `docs/ENCARGO-CODEX.md`.

Control M2 22:21: Sebas confirmó instalación; paquete fijo c3d6a98 instalado correctamente en test-data/installed-m2-20261118, sin autoabrir ni acceso de escritorio. Ejecutable/motores/cargador/licencias/SHA y registro propio verificados. Copia instalada con perfil sintético descarga un vídeo local al mismo ID tras corregir contexto del servidor; Done/100 %, fuente idéntica, diez trabajos/ocho vídeos y tres almacenes intactos. App/servidor cerrados. docs/evidence/M2-INSTALACION-REAL.md. Falta solo desinstalación con datos conservados: confirmación concreta ya pedida según política Windows; M2 abierto, M3 único cerrado (1 de 9).

Control M5 22:09: corregido recorte vertical de estados, habilitado zoom de teclado y acotadas barras/navegación en poca altura; botones laterales conservan altura. 105 UI/33 nativas/sintaxis correctas; CSS final recompilado/PE/lint sin hallazgos y GUI ES 100→200→100 comprobados. Tab desplaza navegación y búsqueda, Detalles legible, filtro 1/7 y limpieza 7/7; nueve trabajos/siete vídeos/SHA y tres almacenes intactos, app cerrada. docs/evidence/M5-TEXTO-Y-ZOOM.md. No acredita escala Windows, ancho mínimo, Narrator, 5.000 filas ni M5 completo. Instalador fijo M2 c3d6a98 anterior a esta ficha intacto, pendiente de confirmación concreta de instalar. M3 único cerrado (1 de 9).

Control M2/M9 21:49: instalador actual c3d6a98 limpio, 107.884.138 bytes/SHA 4bcce51d...25261ba, repetición estable idéntica y copia fija para ensayo. -Shell 324 Rust/33 nativas/105 UI/16 herramientas correcto; empaquetado inicial falló con Windows 623. Retomado en PC con herramienta oficial verificada; restauración desde compilador corrigió tres bytes de metadato tras fallo, repetición sin aviso ni diferencias. Preflight sin instalación/protocolo/accesos/autoinicio propios existentes, WebView2 disponible. docs/evidence/M2-INSTALADOR-PREPARADO.md. Confirmación concreta de instalar pedida a Sebas por política de acción Windows; uso general del PC autorizado. M2 abierto solo por instalación/desinstalación, E1 ya comprobado; M3 único cerrado (1 de 9).

Control M2 21:39: E1 real completado en release e9c49cf/9bda608a: cierre forzado del padre aislado durante descarga, cero de diez procesos capturados supervivientes, parcial 1.766.644 bytes, reapertura del mismo ID en pausa y aviso visible, reanudación HTTP 206 desde ese byte, Done/SHA idéntico. Nueve trabajos/siete salidas; seis vídeos previos y bytes de ajustes/seguimiento/sesiones intactos; app/servidor detenidos. Sin cambio de producto; -Shell anterior del mismo release 324 Rust/33 nativas/105 UI/16 herramientas correcto. docs/evidence/M2-E1-CIERRE-FORZADO.md y docs/M2-CIERRE-PENDIENTES.md. M2 abierto: resta instalar/desinstalar paquete de prueba actual. Prioridad M2; evidencia también cubre criterios concretos M1/V1/M4/M7. M3 único cerrado (1 de 9).

Control M4 21:35: Nuevo en fila/Detalles, navegación por páginas con novedades y marcado global de aceptadas, incluidas páginas retiradas; guardado atómico, fallo/no-op y consultas agrupadas por eventos. -Shell 324 Rust/33 nativas/105 UI/16 herramientas/release/PE correctos. Corregido arnés Tokio de carrera de retirada: una admisión ganadora forzada y 23 carreras; se conserva primer fallo. GUI ES: una entrada Done con Nuevo, marcado global lo retira sin cambiar 498 pendientes/contador cinco; ocho trabajos, seis vídeos/SHA y sesiones intactos. docs/evidence/M4-NUEVO-HISTORIAL.md. M3 único cerrado (1 de 9), M4 abierto. Orden acordado: siguiente M2 E1 forzado real, luego instalación/desinstalación; agrupar evidencia por criterio de M1/M2/M4/M7, sin declarar hitos completos.

Control M4 21:16: retirada confirmada guarda un ID reservado, impide reutilizar recibos antiguos y se excluye con entregas; revisión activa cancelada sin detener otras páginas. -Shell 323 Rust/33 nativas/101 UI/16 herramientas/release/PE correctos. GUI ES: aviso íntegro de 499 pendientes, Cancelar enfocado/Enter devuelve foco y conserva tres almacenes; retirada efectiva solo en pruebas de motor/controlador. docs/evidence/M4-RETIRADA-SEGUIDOS.md. Inferencia: conservar marcas de trabajos aceptados hasta acción explícita, evitando escritura parcial entre dos almacenes (diferencia documentada frente a Android). Siguiente: Nuevo en historial/acción global. M3 único cerrado, M4 principal; sin dependencias nuevas.

Control M4 21:05: Nuevo persistido para admisiones seguidas, unión de URLs sin duplicar confirmaciones pendientes y marcado explícito por página en un guardado. -Shell 318 Rust/33 nativas/100 UI/16 herramientas; tras anuncio visible, 100 UI/sintaxis/release/PE repetidos. GUI ES con fallo de backup conserva bytes/marca y muestra error visible; restauración/reintento/reapertura mantienen 499 pendientes, cero sin marcar, contador cuatro, siete filas y cinco vídeos/SHA. docs/evidence/M4-NUEVO-SEGUIDOS.md. M3 único cerrado, M4 principal. Faltan marca por fila/navegación, retirada segura y resto del motor. Reanudación única de 20:31:58 consumida, no se duplica.

Control M4 16:20: automático/intervalo se modifican por campo y notifican solo tras commit; no-op, fallo de disco y concurrencia conservan datos. Planificador despierta por cambios, sin reinicio; cierre interrumpido reintenta pausas no confirmadas. -Shell 303 Rust/25 nativas/78 UI/16 herramientas/release/PE correcto. docs/evidence/M4-OPCIONES-SEGUIDOS.md. Motor sin IPC/UI de seguimiento todavía; M3 único cerrado (1 de 9), M4 principal. Siguiente ficha: impedir salida silenciosa si falla el guardado y ofrecer reintento. Permiso de PC vigente; aviso de continuación ya programado para 20:31:58 Bogotá en este chat.

Control M4 16:36: cierre nativo conserva ventana hasta guardar; fallo expuesto con reintento EN/ES, sin duplicar solicitudes. Prueba primero roja de closed tras error y recuperación/reapertura; -Shell 303 Rust/25 nativas/81 UI/16 herramientas/release/PE correcto, repetido por ajuste de foco. GUI real en ES con clic y EN con Enter, vídeo generado en loopback, backup temporal bloqueado/restaurado: principal intacto durante fallos, mismo ID pausado al salir/reabrir, vídeo Done/SHA conservado, cero procesos y servidor detenido. docs/evidence/M4-SALIDA-CON-REINTENTO.md. M3 único cerrado, M4 principal; siguiente: almacén DPAPI con datos sintéticos, sin acceder a sesiones reales. Instalador anterior sin reconstruir.

Control M4 16:50: almacén de cookies importadas con DPAPI/AtomicStore, validación estricta, límites sin recorte, recuperación y formato futuro preservado; parser no interpreta booleanos inválidos como false. Inicio nativo bloquea datos ilegibles/futuros y snapshot solo contiene metadata. Seis pruebas del almacén y una nativa, primero rojas las API/validación/conexión ausentes; -Shell 309 Rust/26 nativas/81 UI/16 herramientas/release/PE correcto. docs/evidence/M4-ALMACEN-SESIONES.md. Sin importación UI ni uso por motores; siguiente ficha: selector, vista previa y confirmación, solo datos sintéticos en QA. M3 único cerrado, M4 principal; TLS/layout/limpieza siguen aplazados.

## Brief (Fase 1)
- Idea / referencias: versión de escritorio de QuietDLP. La app Android (`C:\AI\QuietDLP`, 0.5.2) es la especificación funcional y la «app de referencia»; no hay otra. Competidores ya analizados en `C:\AI\QuietDLP\replica\downloaders\fixes.md` (no hace falta repetir la fase 3).
- Plataforma: Windows 10 21H2 o posterior y Windows 11, solo x64. Mismo repositorio que Android (`desktop/`).
- Mejoras buscadas: (1) sin anuncios, sin cuentas ni telemetría; (2) cola y grupos fiables con reanudación; (3) «seguir una página» que funciona en segundo plano de verdad; (4) interfaz accesible y rápida; (5) perfil de ajustes compartible con Android.
- Modos: Simple (pegar, calidad, descargar) / Avanzado (subtítulos, recorte, plantillas de nombre, SponsorBlock, capítulos, reglas por sitio).
- Idiomas: inglés por defecto y español opcional, igual que Android.
- Distribución: gratis y código abierto, GPL-3.0, GitHub Releases (etiqueta `desktop-vX.Y.Z`, siempre `--latest=false`).
- Recursos de marca existentes: la marca QuietDLP y su icono (Android). Se conservan.
- Ruta del sistema de diseño: `C:\AI\QuietDLP\docs\design-system.md` y paletas de `ui/Palettes.kt`.
- Requisitos base: `C:\AI\REQUISITOS-BASE-APPS.md` y `C:\AI\ESTANDAR-COMUN-APPS.md`. No aplican: pestaña Permisos y primer arranque de permisos (Windows no los tiene), paleta «Wallpaper», orientación de pantalla, «Enviar a QuietRingtones», exclusión de batería, `allowBackup`.
- Objetivo de paridad de funciones obligatorias: 100 % del alcance (lo parcial, con nota).
- Pila (D1–D7 de `docs/DESIGN.md`): Tauri 2 + Rust, interfaz HTML sin framework, motores como programas aparte.

## Progreso

Control M4 20:10: pendientes paginados (100) y selección explícita (hasta 1.000), validada contra el almacén, en orden de fuente; resto intacto, reintento idempotente. -Shell 316 Rust/33 nativas/98 UI/16 herramientas correcto; ajustes finales de foco/aviso pasaron 99 UI/sintaxis/release/PE. GUI ES: seleccionar una de 501, paginar y volver por teclado sin guardar; confirmar crea solo un Done a 1080p/SHA idéntico, deja 500 pendientes, contador tres y resto de archivos intactos. Cierre sin reescribir almacenes; servidor/instancia cerrados. docs/evidence/M4-SELECCION-PENDIENTES.md. M3 único cerrado (1 de 9), M4 principal; siguiente Nuevo de descargas seguidas, retirada segura y resto del motor.

Control M4 19:52: calidad de página seguida editable por preset y confirmación, conserva resto de estado y trabajos ya admitidos; fallo/no-op/reapertura/entrega y foco probados. -Shell 314 Rust/33 nativas/93 UI/16 herramientas/release/PE correctos. GUI ES: 1080p no se guarda al elegir, Tab+Enter confirma y foco vuelve al selector; 501 pendientes/contador/intervalo conservados, cola y sesiones sin cambios. docs/evidence/M4-CALIDAD-SEGUIDOS.md. M3 único cerrado (1 de 9), M4 principal. Siguiente: revisión paginada y selección de pendientes; siguen retirada/Nuevo/Gallery y resto de M4.

Control M4 19:42: seguimiento conectado a alta con referencia inicial, listado resumido, revisión, automático/intervalo y entrega a cola. -Shell 312 Rust/33 nativas/92 UI/16 herramientas/release/PE correctos. GUI real ES: dos entradas iniciales no descargadas, tercera manual y cuarta automática terminan Done/SHA, revisión repetida sin duplicados e intervalo 0,5 persistido. Caso 505 entradas deja 501 pendientes con aviso visible; cierre/reapertura conserva 501, contador, bytes de almacenes y archivos. Ajuste de posición de lectura repetido en release a87ca429...f95fbe; app/servidor cerrados. docs/evidence/M4-CONTROLES-SEGUIMIENTO.md. M3 único cerrado (1 de 9), M4 principal; faltan calidad editable/retirada/selección/Nuevo, Gallery y otras fichas.

Control M4 19:15: importación de cookies.txt desde selector nativo, vista previa de recuento/dominios y confirmación de reemplazo; token de un uso, cancelar/reemplazar/abandonar revocan, fallo conserva revisión para reintentar. -Shell 310 Rust/30 nativas/87 UI/16 herramientas/release/PE correcto, repetido tras foco visible. GUI real EN por teclado: preview sin escritura, Enter cancela, Tab+Enter confirma; ES y reapertura recuperan colección sintética, fuente/historial/vídeo intactos y principal cifrado sin valores en claro. docs/evidence/M4-IMPORTACION-SESIONES.md. M3 único cerrado (1 de 9), M4 principal; motor aún no consume sesiones. Siguiente ficha: operaciones y controles de seguimiento. Permiso de PC vigente y reanudación única de 20:31:58 conservada.

Control M4 16:09: cierre consolida solo Pause al detener todos los trabajadores; conserva guardados inmediatos de diarios/cancelaciones/admisiones y expone fallo/reintento. -Shell 296 Rust/25 nativas/78 UI/16 herramientas/release/PE correctos. Prueba de 1.001 con reapertura duradera, 1,21 s observado en suite (antes 106–165 s), sin promesa de tiempo de GUI. docs/evidence/M4-CIERRE-COLA-EN-TANDA.md. Sigue pendiente aviso/reintento al salir en pantalla y el resto de M4; siguiente operaciones de seguimiento/carreras. M3 único cerrado; permiso y reanudación de 20:31:58 vigentes.

Control M4 15:58: regresión de disco al cambiar solo el aviso de red reproducida/corregida; tarea ya admitida conserva Queued y bytes, después descarga/reabre correctamente. Seis pruebas de red y -Shell 291 Rust/24 nativas/78 UI/16 herramientas/release/PE correctos. docs/evidence/M4-ESPERA-RED-SIN-ESCRITURAS.md. Cierre grande aún costoso, 164,94 s observado; siguiente ficha de M4: consolidar escrituras de pausa/cierre y probar fallo/reinicio. M3 cerrado (1 de 9), M4 abierto; sin nueva GUI ni instalador. Reanudación única de hoy 20:31:58 y permiso de PC vigentes.

Control M4 15:49: almacén/controlador conectados al arranque/cierre nativos, red/ajustes y snapshot. Integridad obligatoria antes de ejecutar y recuperación/rechazo de datos probados. -Shell 290 Rust/24 nativas/78 UI/16 herramientas/release/PE correcto; apertura/cierre de ventana real aislada conserva ES/historial/pausa/SHA, sin procesos restantes ni almacén vacío persistido. docs/evidence/M4-SEGUIDOS-CICLO-NATIVO.md. No acredita seguimiento remoto, E1 ni instalación. Foco M4; próximo reducir escrituras de estados de espera. M3 cerrado (1 de 9). Reanudación única de 20:31:58 Bogotá sigue vigente.

Control M4 15:33: planificador del motor por vencimientos/red/cambios/parada e informes, nueve integraciones y 1.001 pendientes entregados en dos tandas sin pérdida/duplicado. Lectura con búfer reduce reapertura local de 5.000 registros de 1,859 s a 88,783 ms; no acredita GUI. -Shell 290 Rust/20 nativas/78 UI/16 herramientas/release/PE correcto, más presupuesto temporal explícito. docs/evidence/M4-PLANIFICADOR-SEGUIDOS.md. Caso grande/parada 106,77 s en debug: escrituras por fila pendientes de optimizar. Siguiente: integrar almacén y controlador con arranque/cierre nativos; aún sin controles/avisos. M3 cerrado (1 de 9), M4 abierto. Permiso de PC vigente confirmado; reanudación única creada en este chat para hoy 20:31:58 Bogotá.

Control M4 15:03: revisión de páginas por metadatos conectada al almacén, sin marcar visto/descargar; entrada única admitida solo para seguimiento, fallos registran fecha/clave sin perder pendientes y novedades preceden a antiguos. Contención/cancelación no avanzan fecha; límite de fuente 1001 explícito y fallo de guardado conservan datos. Ocho pruebas nuevas, -Shell 281 Rust/20 nativas/78 UI/16 herramientas/release/PE correcto. docs/evidence/M4-REVISION-SEGUIDOS.md. Próxima ficha: planificador único por vencimientos/red/cambios/parada; aún sin Services/IPC/UI. M3 cerrado (1 de 9), M1/M2 y M4 siguen abiertos.

Control GUI 14:45: Sebas autorizó la apertura y la ventana real ya se abrió con datos aislados. Descarga local por teclado/progreso/historial, SHA idéntico al vídeo generado, pausa, idioma ES, cierre y reapertura con datos/archivo intactos comprobados. M1-M2-VENTANA-REAL.md. Espaciado señalado por Sebas corregido: etiquetas sobre campos, separación 6 px y botones alineados; revisado en la app real, 78 UI/lint/release/PE correctos (M5-ESPACIADO-BARRA.md). No hay permiso de apertura pendiente; M1/M2 siguen abiertos por verificaciones restantes, instalador y E1 forzado, no por la antigua caducidad. Tamaño mínimo/Narrator/200 % y memoria total pendientes; posible recorte de estado en filas por revisar. M3 cerrado (1 de 9); retomar foco M4 después de este bloque GUI solicitado.

Control M4 12:46: entrega de pendientes a cola con recibos durables por página/enlace, sin adoptar trabajos manuales ni duplicar/reiniciar recibos al reconciliar un guardado fallido. Counter avanza con la confirmación; siete integraciones nuevas, fallo de disco/reinicio/concurrencia/opciones/ocultación/corrupción comprobados. -Shell 273 Rust/20 nativas/78 UI/16 herramientas/release/PE correcto. docs/evidence/M4-ENTREGA-SEGUIDOS.md. Todavía sin Services/IPC/UI/sondeo/scheduler; Gallery aplazado antes de marcar visto. Foco M4, M3 cerrado (1 de 9); instalador anterior.

Control M4 12:34: FollowStore persiste configuración/vistos/pendientes conjuntamente; 501 y 560 novedades concurrentes sobreviven reapertura, fallo de escritura no avanza memoria, corrupción/futura/no-op/repetición de confirmación cubiertos. Nueve pruebas dirigidas y -Shell 266 Rust/20 nativas/78 UI/16 herramientas/release/PE correctos. docs/evidence/M4-ALMACEN-SEGUIDOS.md. Adaptador aún sin IPC/UI/sondeo/cola; siguiente ficha: entrega idempotente a cola y reconciliación. M3 cerrado (1 de 9), M4 sigue como foco único.

Control M4 12:25: pérdida de backup válido tras recuperación de estructura dañada reproducida en dos pruebas y corregida. Guardado valida principal con el tipo del registro antes de promoverlo. -Shell 257 Rust/20 nativas/78 UI/16 herramientas/release/PE correcto. docs/evidence/M4-BACKUP-TIPADO.md; lista de cierre docs/M4-CIERRE-PENDIENTES.md. M3 cerrado (1 de 9); siguiente ficha M4: persistencia de páginas seguidas, sin UI/scheduler todavía.

Control 12:18: M3 cerrado; docs/M3-CIERRE.md contiene correspondencia completa por módulo, vectores y adaptaciones. Subconjunto puro 290 casos (92 portados, 197 adaptados, uno no aplicable); el global conserva dos huecos de UI de perfil/M6. Check -Shell 255 Rust/20 nativas/78 UI/16 herramientas/release/PE correcto. 1 de 9 hitos cerrado. Siguiente foco único M4 con lista de cierre y fichas secuenciales; GUI/TLS/limpieza siguen aplazados.

Control 11:59: ficha de visibilidad de historial terminada con ocultación/restauración persistente, propiedad/archivos/duplicados conservados y protección de trabajos/diarios pendientes. -Shell 252 Rust/20 nativas/78 UI/16 herramientas/release/PE correcto, más verificaciones dirigidas tras textos/aserciones. docs/evidence/M4-M5-VISIBILIDAD-HISTORIAL.md. Por indicación de Sebas se pasa a un hito principal con lista de cierre: siguiente bloque M3, contraste por módulo/método y resolución de lo pendiente. No se abren nuevas fichas M4–M9 mientras M3 avance sin bloqueo real. Cierres formales: 0 de 9. El instalador 07:03 sigue como snapshot anterior al historial.

Control 07:03: fallo real de reproducibilidad del paquete por orden de carpetas de Tauri reproducido/corregido; guion temporal estabilizado y empaquetador oficial conservados. Paquete ccf0332, SHA 46627f…d3e, 107648099 bytes; repetición idéntica, firma de prueba y cuatro rechazos correctos, ensayo conserva bloqueo de M1–M9. Suite 247 Rust/20 nativas/76 UI/16 herramientas/release/PE correcta. docs/evidence/M9-ORDEN-DETERMINISTA.md. Se vuelve a M4; GUI/TLS/contrato de limpieza siguen aplazados. Android 0.5.2 sin cambio; guía de pruebas del Redmi en docs/ANDROID-INSTALACION-REDMI.md.

Control 06:22: SponsorBlock opcional y apagado por defecto conectado en Avanzado; categorías acotadas, captura por enlace de grupo/tarea, reanudación y detalle traducido. Cuatro casos con motor real/API local comprueban quitar vídeo/audio, marcar y no modificar vídeo sin segmentos. -Shell 247 Rust ordinarias/20 nativas/76 UI/12 herramientas/release/PE correcto; lint cero fallos/avisos. docs/evidence/M4-M6-SPONSORBLOCK.md. Sin servicio externo ni QA de ventana; nueve hitos abiertos. Se continúa lo independiente y se conservan bloqueos de GUI, TLS y propiedad de temporales.

Control 06:11: nombre global avanzado conectado a Descargas/registro/búsqueda contextual EN/ES con guardado/vista previa/plantillas y captura por trabajo. Tres trabajos reales (dos globales, uno explícito) con recortes, colisión segura e historial correctos. -Shell 242 Rust ordinarias/19 nativas/74 UI/12 herramientas/release/PE correcto; lint cero fallos/avisos. Matriz 94 portados/216 adaptados/8 no aplicables/2 huecos de perfil. docs/evidence/M5-M6-NOMBRE-PREDETERMINADO.md. Instalador anterior, nueve hitos abiertos; se continúa con opciones independientes de procesamiento.

Control 06:02: helpers restantes de enlaces/presentación preparados y probados; extracción léxica no autoriza red y heurística de dominio no autoriza sesiones. -Shell 240 Rust ordinarias/19 nativas/72 UI/12 herramientas/release/PE correctos. docs/evidence/M3-URLS-Y-PRESENTACION.md. Candidatas de actualización sin transporte, cuatro huecos de SettingsIndex en inventario y demás M4–M9 abiertos; se continúa nombre global avanzado/descubrimiento. Sin nueva automatización ni cambios Android.

Control actual 05:23: auditoría de los 320 casos clasificada (94 portados/210 adaptados/8 no aplicables/8 huecos), docs/M3-COBERTURA.md; -Shell 225 Rust ordinarias/19 nativas/71 UI/12 herramientas/release/PE correctos. Velocidad/proxy/catálogo de idiomas conectados. Nueve hitos abiertos; instalador anterior y QA nativa bloqueada. Reanudación de 05:05 consumida/eliminada, sin otra programación. Próximo: regresión de orden de publicación de grupos y pendientes independientes de M6.

Control 02:56: protocolo canónico add corregido tras prueba roja y alias download mantenido. Ambos validados, IPC Windows sin WebViews repetido 02:50 con los tres envíos y aislamiento correctos. `tools/check.ps1 -Shell`: 165 Rust, 8 nativas, 25 UI y 7 herramientas, release/PE timestamp cero correctos. Registro OS/ventana sin comprobar. Instalador de 02:43 es snapshot anterior; regenerar al preparar candidata completa. Retomo módulos M3, después sus conexiones.

Control 02:47: dos reconstrucciones con enlace release forzado, fuentes idénticas y mismas herramientas/caché dieron los mismos bytes de app e instalador. Timestamp del PE a cero y NSIS omite fechas de entradas. Instalador 102,39 MiB, SHA 94ea41bf99ac993004fb3e5fd5029b57fe16fdb1ead4de15fcf992d2f9bfac10; firma de prueba/ensayo repetidos correctos. Ambos scripts completos con 164 Rust, 8 nativas, 25 UI, 7 herramientas. No entorno limpio ni instalación; M9 sigue abierto. Vuelvo a protocolo/ports y demás funciones independientes.

Control 02:31: instalador de cinco motores generado (102,40 MiB), sin ejecutar. Integridad real del artefacto y ensayo sin publicar comprobados; firma del archivo 0.1.0 con clave de prueba aceptada por actualizador oficial y alteraciones rechazadas. `tools/check.ps1 -Shell`: 164 Rust, 8 nativas, 25 UI, 7 herramientas, release/manifiesto. Falta reproducibilidad tras reenlazar e instalación/actualización/desinstalación, además de M1–M8. Siguiente ficha: marca temporal determinista y comprobación de reconstrucción, sin tocar reloj ni herramientas globales.

Control 02:06: originales sin identidad estable admitidos con handle retenido de lectura y aviso explícito, sin reabrir rutas ni permisos destructivos. Cancelación y fallo retiran el permiso; copia privada rebobina y conserva origen/vecino. Tres pruebas simuladas y regresión roja/verde del permiso retenido tras fallo. `tools/check.ps1 -Shell`: 164 Rust, 8 nativas, 25 UI, 4 política, release/manifiesto; tres conversiones reales repetidas 02:05. No unidades externas/red ni ventana. Se continúa preparación de instalador/candidata mientras se aplazan esas comprobaciones.

Control 01:52: corregida cancelación de pausados y carrera Pausar→Cancelar que perdía la petición y conservaba el permiso. Dos pruebas primero rojas; 32 iteraciones/cuatro hilos, liberación de permiso y protección del diario correctas. `tools/check.ps1 -Shell`: 161 Rust, 8 nativas, 25 UI, 4 política, release/manifiesto correctos. Se continúa soporte de originales sin identidad estable; sin cierre de hitos.

Control 00:07: sustituida espera de 50 ms por trabajo por notificaciones al liberar turno/cambiar límite. Cuatro pruebas incluyen 1000 trabajadores, cancelación del avisado y límites dinámicos; `tools/check.ps1 -Shell`: 158 Rust, 8 nativas, 25 UI y 4 política, release/manifiesto correctos. Matriz generada ya versionada (solo CSV; sin modificar ignore raíz). Continúan todos los hitos abiertos y los recorridos nativos aplazados.

Control 23:58: conversión conectada a comandos/controles y recursos EN/ES. Tokens nativos sin rutas; avances/reanudación y recuperación del diario modelados. Integridad de los cinco motores verificada antes de uso, fuera del hilo UI, con bloqueo retenido. `tools/check.ps1 -Shell`: 154 Rust + 8 nativas + 25 UI + 4 política, release/manifiesto correctos. Tres trabajos con motores reales, hash original intacto y reapertura correctos (`spikes/evidence/conversion-queue.json`, 23:54). Sin selector/ventana reales; no se cierra M4/M5. Se continúa reducción del sondeo periódico en espera y permisos de origen en unidades sin identidad estable.

Control 23:39: conversión en cola Rust con permisos volátiles, turnos compartidos, pausa/cancelación y nueva selección obligatoria tras reinicio. Tres pruebas de integración sintéticas; `tools/check.ps1`: 152 Rust, 22 UI, 4 política correctos. Comandos/UI y recorrido real de esta conexión pendientes; se continúa sin cerrar M4.

Control 23:34: restauración y vista previa puras de perfiles portadas, 31 casos Android agrupados en 16 pruebas de perfiles con adaptaciones explícitas (`docs/M3-PERFILES.md`). `tools/check.ps1`: 149 Rust, 22 UI y 4 política correctos. No conexión a UI ni transacción entre almacenes todavía. Se continúa conversión/cola; todos los hitos siguen abiertos.
Marca con [x] y la fecha al terminar. «A revisar» si una decisión posterior la afecta. Fases del pipeline y su hito:

### Hito M1 · Fundamentos
- [x] 1 Brief confirmado contra el encargo y Android 0.5.2 (2026-11-16)
- [ ] 1b Licencias y panorama abierto (`LICENCIAS.md`)
- [x] 2 Matriz inicial actualizada desde Features: 30 filas, 28 aplicables (2026-11-16); paridad de implementación aún pendiente
- [x] 3 Mejoras (ya hecho: `C:\AI\QuietDLP\replica\downloaders\fixes.md`)
- [x] 4 SPEC de alcance completo, glosario y tres ADR añadidos (2026-11-16); validación ligada a hitos aún abierta
- [ ] 5 Arquitectura (parte de `docs/DESIGN.md`; falta lo que digan V1–V6)
- [x] 6 Marca y logo: no aplica, se conserva QuietDLP
- [x] 7 Diseño: se usa el sistema de diseño de Android; ver Brief
- [ ] V1 a V6 Verificaciones de riesgo (S1 a S6 de `docs/PLAN.md`)

### Hitos M2 a M6 · Construcción (fase 8)
- [ ] M2 Rebanada vertical
- [x] M3 Núcleo puro completo (2026-11-18; docs/M3-CIERRE.md)
- [ ] M4 Motor y cola completos
- [ ] M5 Interfaz principal completa
- [ ] M6 Ajustes y piezas comunes

### Hito M7 · Calidad (fases 9 y 10)
- [ ] 9 Pruebas
- [ ] 10 Paridad (bucle a M4–M6 hasta el objetivo)

### Hitos M8 y M9 · Publicación (fases 11 a 14)
- [ ] 11 Revisión final y seguridad
- [ ] 12 Barrido de licencias y avisos
- [ ] 13 Lanzamiento (solo README y notas de versión)
- [ ] 14 Despliegue: **solo Sebas y Claude**. Codex llega hasta la lista previa (M9)

## Decisiones
| Fecha | Decisión | Por qué |
| --- | --- | --- |
| 2026-11-16 | Tauri 2 + Rust, interfaz HTML, motores como programas aparte | `AGENTS.md`; accesibilidad de WebView2; misma pila que QuietCloud |
| 2026-11-16 | Mismo repositorio que Android, carpeta `desktop/`, etiquetas `desktop-v*` y `--latest=false` | Decisión de Sebas; la app Android lee `releases/latest` |
| 2026-11-16 | Inglés por defecto + español opcional | Decisión de Sebas, igual que Android |
| 2026-11-16 | Alcance: producto completo, por hitos y sin horas; trabajo continuo hasta completarlos si Sebas lo ordena | Decisión de Sebas |

## Huecos (de la Revisión de huecos de cada fase)
| Fase | Hueco | Estado (abierto/cerrado) | Qué se hizo o decidió |
| --- | --- | --- | --- |

## Pendientes (se rellenan al pausar)
- Dudas abiertas:
  - Dependencia directa rustls propuesta a Claude 20:41, sin respuesta aún. No añadir proveedor nuevo mientras tanto.
- A medias:
  - M4: convertir sus criterios de cierre en una lista comprobable y terminar motor/cola/almacenes, una ficha por vez. M3 cerrado; conexiones de perfiles/ajustes corresponden a M4/M6.
  - M5: revisar texto largo/acciones en filas fijas de 88 px al 200 %. Riesgo observado leyendo CSS, sin recorrido nativo todavía.
  - M8: Tauri recorre todo frontendDist, incluido ui/tests; comprobar y limitar los assets de producto. Lectura de código, no inspección del paquete final aún.
  - M7: inventory.mjs sobrescribe los estados curados de features.csv si se vuelve a ejecutar; protegerlos antes de usarlo de nuevo. Detectado por lectura, no se ejecutó sobre la matriz actual.
- Por probar o revisar:
  - Entornos limpios para reproducibilidad e instalación/upgrade/uninstall pendientes. La ventana ya está autorizada y el recorrido inicial pasó; faltan demás pruebas GUI, sin reutilizar el bloqueo antiguo.

## Registro de controles
Tipo: A = Aclaración, P = Pausa. En el modo continuo (ver `docs/ENCARGO-CODEX.md`) no hay pausas: cada hito deja un informe y se sigue, salvo parada dura.
| Fecha | Fase | Tipo | Motivo | Respuesta |
| --- | --- | --- | --- | --- |

## Siguiente paso
M3 cerrado. Siguiente foco M4: revisar pruebas de fallo/almacenes/cola y completar fichas independientes. M1/M2 y M5–M9 abiertos. Apertura GUI autorizada y recorrido inicial ejecutado el 2026-11-18 (M1-M2-VENTANA-REAL). No cerrar los recorridos restantes ni el instalador sin ejecutarlos.

## Inferencias y cobertura actual (2026-11-16)

- Control 23:20 Bogotá: instancia única aprobada integrada, `--data-dir` cambia identidad/configuración antes del plugin; WebView/datos aislados y rechazo de carpetas ajenas/no reconocidas probado rojo/verde. Parser web/protocolo y entrada con secuencia/acuse conectados; pendientes solo en memoria durante la sesión, no archivados al cerrar. `check.ps1 -Shell`: 139 núcleo/motor + 5 nativas + 22 UI + 4 publicación correctos; release/manifiesto. IPC Windows real con MockRuntime sin WebViews: referencia sintética separada, Unicode/emoji/pipe y protocolo codificado, secundaria reenvía y bloqueo liberado/reabierto. No se contactó identidad real ni se registró protocolo de Windows. V2 y M1 siguen abiertos. Inferencia alta: un override de pruebas usa marcador propio y solo adopta una carpeta vacía o reconocida, para no convertir archivos ajenos en datos de app; mantener compatibilidad de futuras versiones exige migración explícita. No cambió ninguna versión existente del lock: plugin añade 33 entradas, solo plugin y tracing-attributes son nuevas seleccionadas por Windows; evidencia en docs/evidence/single-instance-dependencies.json. Avisos regenerados, 513 paquetes/165 manifiestos sin verificar de otros destinos.

- Preparación de sesiones: todos los comandos propios comprueban main + origen local empaquetado. Dos pruebas nativas de política sin ventanas correctas, añadidas a `-Shell`; comprobación completa/release/manifiesto correctos con 133 Rust del núcleo/motor + 20 UI + 4 política. Perfil sin conectar retirado de las afirmaciones en Funciones. Dependencia de instancia única aprobada, archivo verificado y listo para integrar; continuar ficha V2 con identidad separada de pruebas y sin iniciar la ventana real por otra vía.

- ErrorLogText y SiteRules: cabecera/fallback y remove portados; metadatos privados/separadores saneados. Límite del log corregido tras prueba roja UTF-16 con emoji. `tools/check.ps1`: 133 Rust + 20 UI + 4 política. Se continúa auditando casos y conectando las funciones; M3 no se cierra todavía.

- Control 20:40 Bogotá: búsqueda NFD Rust aprobada y fijada tras checksum publicado/local coincidente; solo unicode-normalization 0.1.26 añadido al lock, sin otros cambios de paquetes. Licencia/aviso Unicode-3.0 y generador reproducible incorporados. Siete casos Kotlin y regresión de categoría de marcas compartidos con UI; `tools/check.ps1` correcto, 130 Rust + 20 UI + 4 política. M3 sigue abierto por auditado completo de casos y resto de piezas.

- C4: fixture release de 1 GiB, tres muestras antes y después; mediana 9,250 → 4,865 s con SHA durante la copia, sin segunda lectura del temporal. `tools/check.ps1`: 127 Rust + 19 UI + 4 política correctos. Se conserva el contrato de origen intacto para reintentar tras fallo del diario; no se sustituye por renombrado sin un permiso específico de artefacto consumible y recuperación correspondiente. Datos/evidencia en `spikes/publication-benchmark`; informe a Claude. Se retoma M3 con Unicode aprobado y verificado contra checksum publicado.

- Control 20:22 Bogotá: C1–C3 de Claude corregidos, commits separados; `tools/check.ps1 -Shell` correcto con 126 Rust + 19 UI + 4 política. Identidades completas/volumen y compatibilidad antigua NTFS comprobadas; degradación de reconocimiento de contenido con aviso, sin permiso destructivo. C4 se mide antes de modificar. Dependencias aprobadas aún sin incorporar; continúan conexiones de conversión y M3.

- Control posterior a revisión de Claude 17:40: aprobadas las cuatro dependencias propuestas con condiciones. C1 y C3 reproducidos y corregidos en commits separados; `tools/check.ps1 -Shell` correcto con 123 Rust + 19 UI + 4 política. C2 (identidad por volumen) y C4 (medición antes de optimizar publicación) siguen abiertos. La segunda reanudación solicitada ya se ejecutó; se eliminó su programación de un solo uso para evitar repeticiones. Se continúa trabajo M1–M9.

- Control 17:34 Bogotá: `tools/check.ps1 -Shell`, 121 Rust + 19 UI + 4 política correctos, release/manifiesto. Adaptador local de conversión probado con motores reales y clip AV generado: códecs/duración/hash, colisiones, limpieza y rechazo sin red de una lista disfrazada. Aún sin conexión a cola/UI. Inferencia de confianza alta: procesar copia privada desde un handle de lectura validado para no reabrir rutas mutables del usuario; cuesta una copia adicional y espacio temporal, avisar/medir al conectar UI. Cambiarlo requiere otra vía que mantenga la identidad del origen. Hitos abiertos.

- Control 17:03 Bogotá: `tools/check.ps1 -Shell`, 114 Rust + 19 UI + 4 política correctos, release/manifiesto. Plantillas/previews y etiquetas compatibles portadas. Corregidas extensión perdida con título largo, alias Windows Unicode y límites UTF-16. Se continúa ejecución local de conversiones; dependencias propuestas pendientes y todos los hitos abiertos.

- Control 16:53 Bogotá: `tools/check.ps1 -Shell`, 110 Rust + 19 UI + 4 política correctos, release/manifiesto. Ajustes con validación al cargar y guardar; backup tipado recuperado ante JSON de estructura incorrecta. Propuestas de dependencias adicionales en intercambio 16:50, sin incorporar hasta aprobación. Se continúa núcleo y funciones locales, hitos abiertos.

- Control 16:38 Bogotá: `tools/check.ps1 -Shell`, 106 Rust + 18 UI + 4 política correctos, release/manifiesto. Eventos individuales ordenados y snapshots coherentes; lista conserva nodos y gestiona foco/anuncios. Teclado/Narrator reales y rendimiento nativo siguen pendientes, sin cierre M5/M7. Continúo ajustes/modelos y resto de funciones.

- Control 16:20 Bogotá: `tools/check.ps1 -Shell`, 105 Rust + 12 UI + 4 política correctos. Registro/limpieza del TEMP de los ejecutores; avisos de backup y limpieza conectados. Flujo real sin UI repetido 16:16 correcto. Siguiente bloque: eventos de cola por elemento, foco y anuncios. Hitos abiertos.

- Control 16:05 Bogotá: `tools/check.ps1 -Shell`, 102 Rust + 12 UI + 4 política, release/manifiesto correctos. Sondeo conectado a la app; temporales registrados por identidad con recuperación. Prueba real sin UI volvió a confirmar limpieza, descarga y huella. Siguen pendientes recorrido nativo, resto de funciones M4–M6 y aprobaciones indicadas. No se cierra ningún hito.

- Control 15:45 Bogotá: `tools/check.ps1`, 97 Rust + 10 UI + 4 política correctos. Sondeo real del clip sintético y cola con huella/reapertura comprobados sin UI. Espacio de destino/temporales comprobado antes de encolar y tras esperar, desconocido distinto de suficiente. Próximo bloque: conectar sondeo y completar interfaz/almacenes. Hitos abiertos.

- Control 15:32 Bogotá: `tools/check.ps1 -Shell` correcto, 91 Rust + 10 UI + 4 política, release e inspección PE. Paletas/menús de conversión portados; ejecutor con metadatos grandes acotados y errores explícitos; cola recupera publicación también al reintentar y muestra fallo de escritura. Búsqueda Unicode Rust aplazada por aprobación de dependencia; se continúa trabajo independiente.

- Control 15:12 Bogotá: `tools/check.ps1` correcto, 80 Rust + 10 UI + 4 política. Historial, grupos, filtros, seguimiento JSON y tiempo, sitios y preparación de comentarios portados con vectores; conexión al producto pendiente. El último `-Shell` también pasó. Se continúa M3 sin declarar el hito completo.

- La orden directa de Sebas autoriza continuidad M1–M9 y sustituye pausas rutinarias. No autoriza publicar ni usar datos reales.
- Cwd corto y destinos largos con rutas extendidas: comprobado con el motor real, sin cambio de D1–D7.
- V1: muerte forzada del propietario y descendientes comprobada; falta observación visual de ausencia de consola. V2: instalación y recorrido visual/rendimiento abiertos.
- V3 recomienda QuickJS con evidencia y límites; firma V4 comprobada con clave de prueba. V5 y la conexión al producto de V4 siguen abiertas. V6 tiene los cinco binarios con hash y versión comprobados; galería se publica en Codeberg. Los avisos de terceros siguen incompletos.
- LICENCIAS/avisos son inventario inicial, no revisión final de distribución. No se ha completado ningún hito M1–M9.
- Informes intermedios en la carpeta de intercambio. Siguiente paso ejecutable: datos/procesos/ports y pruebas aisladas, mientras se aplazan las verificaciones que necesitan control de aplicaciones.
- Control ejecutado a las 10:07 Bogotá: `tools/check.ps1 -Shell`, 28 pruebas Rust y 9 Node correctas, compilación release correcta. Cola real con clip original, publicación y reapertura del historial comprobadas sin UI. Versionado de motores y DPAPI sintético probados; conexión al producto pendiente.
- Control hasta las 11:00 Bogotá: 52 pruebas Rust, 9 del modelo UI y 3 de política de publicación correctas; ensayo del actualizador oficial con firma de prueba correcto por separado. Manifiesto único comprobado. Instalador de cuatro motores de 101,50 MiB generado, sin instalar; aún no incluye el último diario de publicación. Galería localizada en su nueva sede oficial, hash y versión comprobados. Todos los hitos siguen abiertos.
- Control 14:43 Bogotá: `tools/check.ps1 -Shell` correcto: 62 Rust, 10 UI y 4 política de publicación, Clippy también sobre todos los targets de la aplicación, release/manifiesto correctos. Resuelta colisión de carpetas de fixtures. V3 recomienda QuickJS-NG 0.18.0 (MIT, 1,87 MB) tras comprobar desafío real y documentar límites; notas de versión y errores portados. Instalador con cinco motores pendiente de regenerar. Continúan todos los hitos abiertos; no hay publicación.

- Control 03:32 Bogotá: casos puros de subtítulos/capítulos y copia tipada de 46 preferencias portables. tools/check.ps1 correcto: 171 Rust, 25 UI, 7 herramientas. Sin -Shell nuevo, dependencias nuevas ni cierre de hitos. Ver docs/M3-CASOS.md; continuar matriz global y pendientes independientes.

- Control 03:37 Bogotá: inclusión de módulos de pruebas en recursos Tauri reproducida y corregida moviendo pruebas fuera de app/ui. Contexto generado exige siete recursos de producto. tools/check.ps1 -Shell: 171 Rust, 9 nativas, 25 UI, 7 herramientas; release/PE correctos. Ver docs/evidence/M9-ASSETS.md. Instalador previo, GUI pendiente, hitos abiertos.

- Control 03:41 Bogotá: avisos de conversión decididos por códec sondeado; dos regresiones UI corregidas, once vectores compartidos. tools/check.ps1 -Shell: 172 Rust, 9 nativas, 26 UI, 7 herramientas; release/PE correctos. Sin ventana ni cierre de hitos.

- Control 03:54 Bogotá: inicialización bloqueada con error localizado ante datos ilegibles/futuros; sin servicios por defecto ni reemplazo de archivos. Tres pruebas nativas agrupadas y prueba de claves UI. tools/check.ps1 -Shell: 172 Rust, 12 nativas, 27 UI, 7 herramientas; release/PE correctos. Ver docs/evidence/M4-ARRANQUE-DATOS.md. Sin ventana ni cierre de hitos.

- Control 03:57 Bogotá: generador de inventario protegido con creación exclusiva; prueba real rechaza reemplazo y conserva SHA del CSV revisado. Dos pruebas de herramientas nuevas. tools/check.ps1: 172 Rust, 27 UI, 9 herramientas correctas. Sin cambio de producto ni nuevo -Shell; hitos abiertos.

- Control 04:03 Bogotá: detalles completos de trabajos y acciones vigentes fuera de filas virtuales fijas. Cuatro pruebas de controlador sobre nodos simulados, sin DOM/layout/teclado real. tools/check.ps1 -Shell: 172 Rust, 12 nativas, 31 UI, 9 herramientas; release/PE correctos. Ocho recursos empaquetados, pruebas excluidas. Ver docs/evidence/M5-DETALLE-TRABAJO.md; revisión visual de filas aún pendiente y hitos abiertos.

- Control 04:12 Bogotá: once opciones de audio agrupadas y con hints EN/ES conectadas al formulario; tasas explícitas conservadas. Dos pruebas Rust y una UI; tools/check.ps1 -Shell: 174 Rust, 12 nativas, 32 UI, 9 herramientas; release/PE correctos. Ver docs/evidence/M3-M5-AUDIO.md. Continuar fixture de audio real y distinción Simple/Avanzado; hitos abiertos.

- Control 04:23 Bogotá: once descargas de audio reales completadas tras reproducir/corregir ALAC→AAC; códecs, tasas MP3, hashes/identidades/historial y paquetes AAC comprobados. tools/check.ps1 -Shell: 175 Rust, 12 nativas, 32 UI, 9 herramientas; release/PE correctos. M4 pendiente de propiedad y limpieza de copias duraderas state/work; no borradas, propuesta a Claude. Continuar controles Simple/Avanzado y matriz M3. Ver docs/evidence/M4-AUDIO-REAL.md.

- Control 04:29 Bogotá: calidad Simple en tres niveles y Avanzado detallado; adaptación de selecciones al cambiar modo y validación del sondeo sin cambiar Media a Alta ni conservar alturas ocultas. Dos pruebas UI nuevas; tools/check.ps1 -Shell: 175 Rust, 12 nativas, 34 UI, 9 herramientas; release/PE correctos. Ver docs/evidence/M5-MODOS-CALIDAD.md. Sin ventana ni cierre de hitos.

- Control 04:36 Bogotá: hipótesis de sustitución de ruta de motor por renombrar padres no reproducida; nueva regresión Windows sobre fixture, sin cambio productivo. tools/check.ps1: 176 Rust, 34 UI, 9 herramientas; último -Shell previo con 175 Rust/12 nativas y release correcto. Ver docs/evidence/M8-INTEGRIDAD-CARPETAS.md. M8 completo pendiente.

- Control 19:01 Bogotá tras interrupción: recorte conectado a núcleo/cola/IPC/UI Avanzado con EN/ES. Vectores de siete casos Kotlin, validación, argumentos y persistencia probados. Dos recortes reales de 3 s correctos tras arreglar soporte HTTP de rangos del fixture; original intacto. tools/check.ps1 -Shell: 180 Rust, 12 nativas, 35 UI, 9 herramientas, release/PE correctos. Ver docs/evidence/M4-M5-RECORTE.md. Preview de fotogramas, ventana, copias duraderas, TLS y demás pendientes siguen abiertos; ningún hito cerrado.

- Control 19:09 Bogotá: grafo declarado Windows normal/build y avisos reunidos, 274 archivos con SHA contra lock, 199 textos distintos; suplementos oficiales fijados para seis paquetes sin texto. Generación idéntica y tres pruebas propias. tools/check.ps1: 180 Rust, 35 UI, 12 herramientas. Sin -Shell nuevo ni cierre legal/V6/M8. Ver docs/evidence/M8-AVISOS-WINDOWS.md; continuar integración pendiente y entrega de avisos.

- Control 19:24 Bogotá: protocolo HKCU preparado y entrada --protocol de un URI con dos regresiones nativas; avisos/GPL empaquetados. Instalador nuevo 107467423 bytes, SHA e7dcb78c017c999a5684ce67ddcdcbf360f8681affbbdd7fb15b1a5a23b69510. Build completo: 180 Rust, 14 nativas, 35 UI, 12 herramientas; firma de prueba y ensayo correctos, sin instalar ni tocar registro. Ver docs/evidence/M1-PROTOCOLO-INSTALADOR.md. Matriz conserva parciales. Reproducibilidad anterior corresponde solo al snapshot anterior; todos los hitos abiertos.

- Control 19:40 Bogotá: música y portada conectadas con opciones tipadas/persistidas y controles Avanzado. Regresión JPEG rectangular corregida; ocho trabajos reales con tres imágenes/sin imagen correctos, plugins externos deshabilitados. tools/check.ps1 -Shell: 184 Rust, 14 nativas, 36 UI, 12 herramientas; release/PE correctos. docs/evidence/M4-M5-MUSICA-PORTADA.md. Instalador 19:24 previo, QA visual/matriz de formatos pendientes, hitos abiertos.

- Control 19:56 Bogotá: plantillas seguras conectadas a cola/IPC/Avanzado/detalle, cuatro presets y ejemplo EN/ES. 186 Rust, 14 nativas, 38 UI, 12 herramientas con -Shell y release/PE; tres trabajos reales con nombres repetidos y recorte sin sobrescritura. Ver docs/evidence/M4-M5-NOMBRES.md. Decisión: plantilla personalizada prevalece sobre nombre musical y conserva etiquetas/recorte; ejemplo con metadatos ficticios, no promesa de nombre final. Hitos abiertos.

- Control 20:07 Bogotá: recordar última calidad manual, desactivado por defecto, con ajuste/buscador/ayuda/Funciones ENES y restauración. Guardado solo tras aceptar en cola; fallo de ajustes avisa sin convertir el trabajo en fallo. Servicios comprobados con fallo de backup. 187 Rust, 15 nativas, 39 UI, 12 herramientas con -Shell/release/PE. Sin nuevas dependencias ni ventana; M6 sigue parcial. Ver docs/evidence/M6-RECORDAR-CALIDAD.md.

- Control 20:11 Bogotá: opciones/duración de presentaciones y diez casos puros del aviso/estado de actualización completados; red→verde en APIs ausentes. check.ps1: 190 Rust, 39 UI, 12 herramientas; última pasada -Shell anterior 187 Rust y 15 nativas. Sin UI/actualizador/presentación integrados ni cierre de hitos. docs/evidence/M3-PRESENTACION-Y-AVISOS.md.

- Control 20:20 Bogotá: duplicados informativos por enlace/tipo/archivo presente conectados a confirmación sin iniciar trabajo previo, con solicitud capturada y cancelación segura. No prueba propiedad ni contenido del archivo anterior. check.ps1 -Shell: 191 Rust, 15 nativas, 42 UI, 12 herramientas; release/PE y nueve assets de producto. Sin ventana ni cierre de hitos. docs/evidence/M4-M5-DUPLICADOS.md.

- Control 20:26 Bogotá: error final perdido reproducido y corregido drenando el canal terminado. Regresión de 32 procesos roja→verde y check.ps1: 192 Rust, 42 UI, 12 herramientas; sin -Shell nuevo. docs/evidence/M4-DIAGNOSTICO-FINAL.md. Próximo: adaptar conectividad/reintentos sin modificar Windows ni añadir paquetes no aprobados.

- Control 20:48 Bogotá: lectura WinRT de conexión/coste ejecutada sin datos identificables ni cambios de Windows; features del binding existente, cero paquetes/lock nuevo y mismos avisos completos. 194 Rust, 15 nativas, 42 UI, 12 herramientas con -Shell/release/PE. Falta integración en cola, en curso. docs/evidence/M4-LECTURA-RED-WINDOWS.md.

- Control 20:54 Bogotá: política de conexión en servicio/cola y ajuste guardado; espera antes del hueco, corte/reanudación con parcial al restringirse la red, conversión independiente. -Shell: 197 Rust, 15 nativas, 44 UI, 12 herramientas; release/PE. Red simulada en pruebas, sin alterar Windows. Cuatro guías visuales aplicadas; sin QA nativa. docs/evidence/M4-M5-POLITICA-RED.md. Reintento por error del motor en siguiente ficha.

- Control 21:09 Bogotá: seis reintentos de conexión con demora creciente, misma fila/parcial, presupuesto de espera y controles priorizados. Recuperación y parada verificadas; límite completo explícito en 105.97 s, siete intentos y una fila fallida. -Shell 200 Rust, 15 nativas, 44 UI, 12 herramientas/release/PE; más un caso Rust explícito. Excluye login/429, sin cambios de red/reloj. docs/evidence/M4-REINTENTO-RED.md. Sigue búsqueda de historial; hitos abiertos.

- Control 21:17 Bogotá: buscador del historial conectado con ENES, contador/limpiar, sin coincidencias y virtualización; progreso activo no recalcula el filtro. Opciones de descarga en disclosure nativo por pantalla, valores conservados. -Shell: 200 Rust ordinarias, 15 nativas, 47 UI, 12 herramientas; release/PE. Filtro Node 5000 filas mediana 6.485 ms, no medición de ventana. docs/evidence/M5-BUSQUEDA-HISTORIAL.md. Pendientes QA y acciones de archivo, hitos abiertos.

- Control 21:29 Bogotá: calidad predeterminada de quince modos, prioridad de última calidad y aplicación en enlaces nuevos conectadas. Respuesta nativa confirma el guardado antes de actualizar memoria local. Ask revisa en formulario, no activa descargas directas. -Shell: 201 Rust ordinarias, 16 nativas, 49 UI, 12 herramientas/release/PE; ensayo largo previo. docs/evidence/M6-CALIDAD-PREDETERMINADA.md. Reglas por sitio a continuación, hitos abiertos.

- Control 21:41 Bogotá: reglas por sitio de hasta 50 conectadas, canónicas/IDNA y con prioridad del dominio más específico. Editor conserva borrador y ajustes si falla; datos inválidos no desaparecen silenciosamente. -Shell: 204 Rust ordinarias, 17 nativas, 53 UI, 12 herramientas, release/PE y diez assets. docs/evidence/M6-REGLAS-SITIO.md. Adaptador Windows rechaza reglas de fotos hasta conectar ese motor; decodificador Kotlin de compatibilidad intacto. M6 sigue parcial.

- Control 21:56 Bogotá: preferencias de música/portada persistidas y aplicadas en ambos modos según Android; corrige restricción anterior de Simple. -Shell: 205 Rust ordinarias, 17 nativas, 54 UI, 12 herramientas/release/PE. M4A real con nombre, etiquetas y portada; verificación independiente de 174 paquetes AAC idénticos. docs/evidence/M6-PREFERENCIAS-MUSICA.md. Sin ventana ni cierre; continuar integración multimedia de M4.

- Control 22:12 Bogotá: subtítulos dentro de MP4/MKV y capítulos incrustados conectados; recorte incompatible bloqueado como en Android. -Shell: 208 Rust ordinarias, 17 nativas, 56 UI, 12 herramientas/release/PE; tres trabajos reales, idiomas y textos cotejados, dos capítulos, cero sidecars. docs/evidence/M4-M5-SUBTITULOS-CAPITULOS.md. Decisión: publicación de un archivo sigue vigente; subtítulos separados/división esperan transacción de múltiples salidas. Hitos abiertos.

- Control 23:56 Bogotá: grupos de enlaces con aceptación atómica, sin descargas parciales por entrada inválida o fallo de guardado. Formulario, defaults por sitio, duplicados y detalle ENES; tres salidas reales sin sobrescritura, hashes e historial correctos. -Shell 210 Rust ordinarias, 18 nativas, 60 UI, 12 herramientas/release/PE. Medición separada de consulta conjunta: 1000 enlaces/5000 filas, 25,5 ms mediana frente a 12,2 s repetida; no ventana. docs/evidence/M4-M5-GRUPOS-ENLACES.md. Seguir selección de listas; todos los hitos abiertos. Reanudación única en este chat creada para 18 noviembre 05:05 Bogotá a petición de Sebas.

- Control 2026-11-18 00:04 Bogotá: inspección/selección de listas conectada a grupos, límite explícito de 1000 y exclusión de carruseles/entrada única corregida con regresión. -Shell 211 Rust ordinarias, 18 nativas, 65 UI, 12 herramientas/release/PE. Lista local real de tres medios correcta; selección parcial solo modelo/controlador. docs/evidence/M4-M5-LISTAS.md. Sin ventana/instalador/publicación, todos los hitos abiertos.

- Control 2026-11-18 00:19 Bogotá: Comentarios con revisión de cuatro datos/URL oficial y copia explícita; lectura Windows real, sin nuevos paquetes/lock/avisos. -Shell 212 Rust ordinarias, 19 nativas, 68 UI, 12 herramientas y release/PE; UI y release repetidos tras aviso final. docs/evidence/M6-COMENTARIOS.md. C31 añadido y W28 corregido a parcial según evidencia existente. Android Redmi aplazado con guía de recogida, sin tocar teléfono ni código Android. Próximo: actualizar el instalador de ensayo; todos los hitos abiertos.

- Control 2026-11-18 00:30 Bogotá: instalador actualizado a04b1bd/sourceDirty=false, 107603442 bytes, SHA 7c95f708b178a8653c14f6e9208ae26241402debec4111da0c9b4e0115e31164. Dos paquetes idénticos en caché; fallo de carga NSIS normal y marcador NSS remanente explicados con comparación en memoria, sin modificar Windows/binario. Suite completa 212 Rust ordinarias/19 nativas/68 UI/12 herramientas; firma test y ensayo con nueve hitos bloqueados correctos. docs/evidence/M9-INSTALADOR-ACTUALIZADO.md. No instalación/entorno limpio/ventana/publicación; continuar funciones/documentación independientes.

- Control 2026-11-18 00:35 Bogotá: README Windows con uso/compilación y evidencia frente a pendientes, 13 enlaces locales correctos. Gap de rutas detectado por lectura: estado y trabajo derivan de app_data_dir; DESIGN separa temporales locales. docs/evidence/M4-RUTAS-PENDIENTES.md propone migración para Claude, sin datos reales leídos/movidos ni código cambiado. Continuar pendientes independientes; no cierra M4/M8.

- Control 2026-11-18 00:42 Bogotá: auditoría de casos Android localizó aviso de duplicados activos ausente en Queue, aunque el núcleo lo portaba. Regresión roja→verde con cola sin salida, parada/reapertura/reanudación/cancelación y DTO/texto ENES; grupos comparten consulta. -Shell 213 Rust ordinarias/19 nativas/69 UI/12 herramientas/release/PE. docs/evidence/M4-DUPLICADOS-ACTIVOS.md. Instalador previo, sin cierre.

- Control 2026-11-18 00:48 Bogotá: contraste de botones Paper/Sky corregido numéricamente y regla estrecha que ocultaba detalles retirada; filas mantienen 88 px. Cuatro guías visuales, lint correcto y -Shell 213 Rust ordinarias/19 nativas/69 UI/12 herramientas/release/PE. docs/evidence/M5-CONTRASTE-Y-FILAS.md. Revisión estática, sin certificación de ventana/200 %; instalador anterior.

- Control 2026-11-18 01:07 Bogotá: catálogo local Windows conectado a nombres ingleses de subtítulos, con respaldo puro y códigos originales intactos. Ejemplo OS y regresiones correctos; sin paquetes/lock/avisos nuevos. -Shell 216 Rust ordinarias/19 nativas/69 UI/12 herramientas/release/PE. docs/evidence/M3-M4-IDIOMAS-SUBTITULOS.md. Sin ventana, instalador previo y nueve hitos abiertos.

- Control 2026-11-18 01:14 Bogotá: límite por descarga nueva guardado/IPC/grupos/detalle ENES, 0 sin límite. Un fragmento cuando hay límite; trabajos existentes conservan valor. -Shell 217 Rust ordinarias/19 nativas/70 UI/12 herramientas/release/PE; lint correcto. Ensayos HTTP locales mismo MP4: 64 KiB/s 15.3535 s frente a ilimitado 7.2185 s, bytes/identidad/historial correctos. docs/evidence/M4-M6-LIMITE-TRANSFERENCIA.md. Proxy/transportes restantes/ventana pendientes; W29 parcial, instalador previo.

- Control 2026-11-18 01:24 Bogotá: proxy HTTP/HTTPS opcional y sin credenciales conectado a inspecciones y nuevos trabajos/grupos, valor conservado al reanudar; defaults vacíos del motor y sin ajustes Windows. Regresiones y -Shell 219 Rust ordinarias/19 nativas/71 UI/12 herramientas/release/PE correctos; lint correcto. Ensayo real exige proxy: 3 solicitudes, 0 directas/prohibidas, mismos bytes/identidad/historial. docs/evidence/M4-M6-PROXY.md. HTTPS/CONNECT/otros transportes/ventana pendientes, W29 parcial e instalador previo.

- Control 2026-11-18 01:36 Bogotá: inventario trazable M3 de 45 clases/320 casos Android, hashes y referencias; 47 portados/42 adaptados/7 no aplicables/224 pendientes. Diagnóstico de espacio restante ausente reproducido/corregido y vectores/aserciones de nombres, calidad y medios ampliados. -Shell 221 Rust/19 nativas/71 UI/12 herramientas/release/PE; tras solo pruebas, check base 222 Rust/71 UI/12 herramientas. Ver docs/M3-COBERTURA.md. Verificador estricto bloquea por incompleto; M3 abierto, continuar las revisiones.

- Control 2026-11-18 05:34 Bogotá: publicación adelantada de un miembro de grupo reproducida en rojo y corregida, con espera solo ante anteriores activos. Seis pruebas de procesos cubren orden/parada/reintento/independencia; -Shell 231 Rust ordinarias/19 nativas/72 UI/12 herramientas/release/PE y lint correctos. Ensayo real de tres medios repetido con bytes/identidades/historial correctos. docs/evidence/M4-ORDEN-GRUPOS.md. Sin ventana, instalador anterior, ocho huecos de la matriz y todos los hitos abiertos.

- Control 2026-11-18 05:51 Bogotá: parser puro release estable/último JSON/candidata NSIS x64, con origen exacto, integridad y límites; rojo por módulo ausente y cinco pruebas verdes. -Shell 236 Rust ordinarias/19 nativas/72 UI/12 herramientas/release/PE. docs/evidence/M3-M6-CANDIDATO-ACTUALIZACION.md. Matriz 320: 94 portados/214 adaptados/8 no aplicables/4 huecos de índice UI. Sin transporte/firma de producto/instalación; proveedor TLS aún pendiente. M3 sigue abierto por comprobación de métodos fuera del corpus de pruebas; próximo UrlUtils.
