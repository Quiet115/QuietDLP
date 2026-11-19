# M4 · Confirmación para enlaces a direcciones locales

2026-11-19. B5 del informe de Claude. La app clasifica la dirección de entrada antes de pasarla al motor. Reconoce nombres locales y direcciones de bucle invertido, privadas, de enlace local y sin especificar. La inspección en ambos modos, las altas de descargas y grupos, y el alta de páginas seguidas requieren confirmación cuando encuentran uno de estos destinos. El aviso está en inglés y español. El botón Cancelar recibe el foco inicial y la confirmación reenvía la solicitud capturada. Para una página local, el texto explica que seguirla permite futuras consultas al mismo destino.

Un enlace local descubierto por una página seguida queda pendiente. Una entrega conjunta que lo incluya pide abrir la revisión y escoger los enlaces. Al confirmar, la entrega individual o de una selección válida acepta únicamente las direcciones seleccionadas. La verificación se hace bajo el mismo bloqueo que la entrega duradera. El aviso permanece visible en la página con enlaces locales pendientes. La cola y la página siguen intactas si falta confirmación.

Pruebas ejecutadas. Las regresiones iniciales reprodujeron las interfaces ausentes y pasaron tras añadir las comprobaciones. El arnés de Rust probó nombres y direcciones locales y públicas sin consultar la red. La entrega de seguidos conservó un grupo mixto pendiente y admitió solo el enlace seleccionado después de confirmar. La prueba de interfaz comprobó que cancelar no reenvía la solicitud del grupo y que el consentimiento reenvía la misma solicitud. Pasaron 369 pruebas Rust ordinarias, 38 nativas, 108 de interfaz y 19 de herramientas con `tools/check.ps1 -Shell`. Formato, Clippy, compilación de release e inspección PE correctos (`m4-b5-local-address-final.log`). El código IPC de encolar conserva sus campos con nombre para los llamadores existentes.

La compilación abrió con datos aislados. La actividad en el equipo aplazó el primer recorrido del diálogo. El alcance comprobado es la dirección escrita o seleccionada. La resolución DNS, las redirecciones internas del motor y las tareas guardadas previamente quedan fuera de esta comprobación de entrada.

## Recorrido real en Windows, 12:32 Bogotá

Tras reanudar la prueba por indicación de Sebas, se ejercitó el diálogo en inglés y español con `test-data/local-consent-gui-20261119`. Solo se sirvió un vídeo sintético del proyecto en `127.0.0.1`. El servidor registró una consulta HEAD de comprobación. Abrir el aviso no añadió solicitudes. La interacción detectada durante el primer intento coincidió con un GET y la aparición del título. Se repitieron los controles para atribuir los siguientes resultados a acciones observadas.

| Acción observada en la ventana | Resultado |
| --- | --- |
| Cancelar la inspección con Escape | Se conservó el enlace y apareció el estado de cancelación. |
| Enter con el foco inicial en Cancelar | Volvió a la inspección sin que aumentara el contador del servidor. |
| Tab hacia Permitir y continuar, luego Enter | Un GET adicional y detalles del vídeo visibles. |
| Pedir la descarga del mismo enlace y cancelarla con Escape | Se mostró una nueva confirmación. El contador permaneció en tres, la cola seguía vacía y no había archivo de salida. |
| Repetir la descarga y pulsar Permitir y continuar | Dos GET adicionales. Un único trabajo persistido en `done` y un MP4 de 2561895 bytes. Tamaño y SHA-256 coinciden con el vídeo sintético `299b61f0448f467a286341412c8aac9ed31ae0101b15b7fa05892b1fcacb43b2`. |
| Cambiar a Español, abrir el aviso y pulsar Cancelar | Título, destino, explicación, botones y mensaje de cancelación visibles en español. El contador final siguió en cinco. |

Registro de solicitudes en `spikes/evidence/m4-b5-local-address-server.json`. El servidor se detuvo al terminar. Los grupos y la entrega de seguidos conservan la cobertura de las pruebas automáticas. El límite de ámbito descrito arriba sigue vigente.
