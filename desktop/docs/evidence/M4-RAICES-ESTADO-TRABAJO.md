# M4 · Raíces separadas de estado y trabajo

2026-11-19, 00:03 Bogotá. Aplica la decisión de Claude del 18 a las 23:40, tras la aclaración directa de Sebas que anuló el PARAR por error de comunicación. M4 abierto; M3 único hito cerrado.

DataRoots recibe las carpetas conocidas inyectadas en pruebas y usa SHGetKnownFolderPath para resolverlas en producción. Estado en Roaming/QuietDLP; trabajo en Local/QuietDLP. No se usa app_data_dir() ni se lee, mueve o borra la ubicación antigua app.quietdlp.desktop. La resolución de producción está compilada; sus llamadas reales a las carpetas del usuario no se ejecutaron en este ensayo.

Antes de crear cualquiera de las raíces se comprueban ambas: absolutas, sin componentes padre, distintas y no anidadas, directorios regulares sin enlaces ni puntos de reanálisis en sus antecesores existentes. Se revalida tras crear y canonicalizar. Los subdirectorios de trabajo pasan la misma comprobación. No se afirma protección frente a toda carrera maliciosa de sustitución del árbol durante una sesión; esa revisión de seguridad sigue pendiente.

Application/open_services reciben state_root y work_root separados. Ajustes, sesiones, seguidas y queue.json, incluidos grupos y diarios pendientes de publicación, usan estado. Inspecciones, conversiones, parciales/temporales de descarga y perfiles WebView usan trabajo, con subdirectorios probes, conversions, downloads y webview/<etiqueta>. Los motores incluidos siguen leyéndose de los recursos de instalación; el futuro gestor de versiones deberá usar la raíz de trabajo al conectarse. Las salidas finales siguen siendo la carpeta de vídeos o outputs del fixture.

Queue::open_at y open_with_conversion_at admiten las dos raíces; la app usa estas entradas. Los constructores anteriores se conservan para los ejemplos y fixtures independientes con su disposición anterior, sin descubrir rutas de producción ni efectuar migraciones.

--data-dir X ahora usa X/state y X/work. El marcador de fixture es formato 2: los anteriores de formato 1 se rechazan antes de reenviar argumentos o abrir una ventana; no se aceptan como si sus datos fueran un historial nuevo vacío. Para comprobar este release se necesita un fixture nuevo. El fixture gui-authorized-20261118-a con diez trabajos/ocho vídeos y el paquete fijo M2 c3d6a98 quedan preservados para su ensayo previo; no abrir ese fixture antiguo con el nuevo ejecutable.

Pruebas ejecutadas:

- Carpetas conocidas sintéticas e inyectadas: estado/trabajo creados en las rutas esperadas, perfiles bajo trabajo; entradas relativas, iguales, anidadas, con componente padre o antecesor que es archivo rechazadas sin crear la otra raíz ni cambiar el archivo existente.
- Servicios nativos: ajustes, DPAPI y cola solo en estado; probes/downloads/conversions en trabajo. Archivo centinela de una ubicación de desarrollo antigua sintética intacto. Prueba del espacio de nombres de producción con carpetas inyectadas: WebView usa Local/QuietDLP/webview/main y no un directorio por identificador. Es configuración MockRuntime, sin WebView real.
- Cola: pausa/reapertura conserva el ID y el parcial en trabajo. Limpieza interrumpida mediante un archivo privado bloqueado deja su registro; al liberar el archivo y reabrir se encuentra y retira ese temporal registrado, conservando un vecino ajeno. Diario duradero en estado recupera una publicación tras perder el guardado final, con identidad fuerte y contenido correcto. Fallo de la segunda escritura de estado conserva memoria/bytes de cola y permite reintentar el cierre.
- Formato antiguo de fixture: prueba primero roja porque se aceptaba, después rechazo, marcador intacto y ninguna raíz nueva. Se mantienen las regresiones de ajustes/sesiones/seguidas dañados o futuros.

Una prueba real con unión de directorios NTFS no se pudo ejecutar: crear la unión devolvió Access is denied en el entorno restringido. Se conserva y marca ignored con ese motivo para ejecutarla expresamente cuando exista acceso de host. No cuenta como prueba superada de puntos de reanálisis. El código realiza la comprobación, pero falta la evidencia de esa variante real.

Durante el desarrollo se conservan fallos del arnés: PathBuf::join había normalizado el componente padre antes de entregarlo a la prueba; se cambió el vector para conservar la entrada literal. Los primeros intentos de crear la unión fallaron por acceso, no se eludió la restricción. Un intento de obtener identidad mediante una función privada se retiró: la prueba de limpieza final usa las interfaces públicas ScratchPool y Queue y un fallo real de borrado del temporal.

Validación final: check.ps1 -Shell pasó 330 Rust ordinarias, 36 nativas, 105 UI y 16 herramientas, pero se detuvo en Clippy nativo por dos ramas idénticas en un fixture adaptado. Corregida esa redundancia sin cambiar producto, se repitió la regresión afectada (correcta), Clippy nativo completo (correcto) y los pasos restantes: release e inspección PE/timestamp cero correctos. No se presenta el script completo como repetido tras el ajuste. Una prueba de unión queda aplazada. Persiste el aviso conocido de tauri-plugin-updater aún sin integrar.

Release SHA-256 405ee6d8fbbd05b2e03a1c42b61816e8fd0df878dfe8dbbf8727767c1149bbf2. Logs ignorados m4-roots-*. Sin dependencias/lock nuevos, nueva GUI, instalación ni migración. El cambio protegido de DESIGN.md pertenece a Claude y no se incluye en el commit de esta ficha.

Antes de generar otro instalador hay que resolver la opción genérica de borrar datos de NSIS: todavía apunta a APPDATA/LOCALAPPDATA por BUNDLEID, ubicación antigua que esta decisión prohíbe borrar. No se ha ejecutado ese código ni se ha regenerado el paquete fijo M2. Este límite se mantiene como bloqueo de un nuevo paquete; el trabajo siguiente hará que la desinstalación conserve datos y no ofrezca una eliminación que no está implementada con estas raíces.
