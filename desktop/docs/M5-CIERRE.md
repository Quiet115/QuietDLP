# M5 · Interfaz principal de Windows

27 de noviembre de 2026. Revisión de cierre abierta. El recorrido de la ventana con datos aislados usó `c90043b3…27f47`. El puente de ensayo leyó el contenido de WebView2 y envió las teclas a esa copia de QuietDLP.

| Recorrido | Resultado | Pendiente |
| --- | --- | --- |
| Teclado y confirmaciones | Tab pasó del selector de modo a Ajustes y luego a Enlace multimedia. Espacio activó Avanzado. La confirmación de acceso local enfocó Cancelar. Escape devolvió el foco al campo y conservó la cola. | Teclado comprobado. Narrator, alto contraste y escalado global de Windows se verifican en M7. |
| Descarga y navegación | Simple, Avanzado y un grupo de dos enlaces guardaron cuatro vídeos sintéticos con la misma huella que el original. Se visitaron Siguiendo y Convertir un archivo. El enlace de Avanzado llegó por un evento de arrastre de WebView2. | Arrastre desde otra aplicación. El ensayo de Ctrl+V se aplazó al encontrar ocupado el portapapeles. |
| Historial | La ventana filtró 5.000 filas y devolvió solo la coincidencia. La respuesta visible se observó a los 72 ms en el recorrido que completó ambas descargas. La cifra incluye el mecanismo de comprobación de la prueba. | Repetición en la candidata instalada, M9. |
| Diálogos de archivos y descarga | Los ensayos anteriores comprobaron el selector de conversión, el recorte de un vídeo, SRT en dos idiomas, los formatos de audio y las fotos. La ventana mostró los dos fotogramas generados con sus tiempos. En el diálogo de Papelera, Escape conservó el vídeo y su huella. [Conversión](evidence/M7-PARIDAD.md) · [Recorte](evidence/M4-M5-RECORTE.md) · [SRT](evidence/M4-M5-SUBTITULOS-CAPITULOS.md). | Queda aceptar la confirmación de Papelera en la ventana. Obtener la cuadrícula desde una fuente HTTPS remota pertenece a M4. |
| Bandeja, protocolo y cierre | Windows confirmó que «Cerrar» ocultó la ventana y que la segunda instancia recuperó la misma ventana. La compilación final recibió una URI `quietdlp://` con sus parámetros y cerró con código cero mediante el servicio nativo. Las descargas de prueba permanecieron en el historial. [Bandeja](evidence/M1-M5-BANDEJA.md). | Quedan las acciones del menú del icono y la barra de tareas. Invocar el protocolo desde el registro del instalador pertenece a M9. |
| Diseño visual | La ventana de Windows mostró las opciones a la derecha de la Cola y el Historial en apaisado y la lista en una columna al estrechar la ventana. Se comprobaron ambos temas, distintos tamaños, el foco y los colores forzados de WebView2. [Recorrido visual](evidence/M5-VISTA-VERTICAL.md#división-lateral-en-apaisado). | Sin pendientes de diseño. Sebas lo aprobó el 28 de noviembre. |

Registros `spikes/evidence/m5-native-window-repeat-20261127.log` y `spikes/evidence/m5-native-two-modes-repeat-20261127.log`. [Estado del proyecto](../ESTADO.md).

La compilación final `d27c0c03…e2ba14` pasó la comprobación visual en ambos temas y colores forzados. Repitió los recorridos de teclado y descarga y volvió a filtrar las 5.000 filas. El ensayo del grupo conservó las 5.004 filas al cerrar. Registros `spikes/evidence/m5-native-protocol-close-20261127.log`, `spikes/evidence/m5-native-group-20261127.log` y `spikes/evidence/m5-windows-paste-20261127.log`. [Formulario, opciones y cola](evidence/M5-ESPACIADO-BARRA.md#formulario-opciones-y-cola).

La suite completa de esta misma compilación pasó con 544 pruebas Rust, 184 de JavaScript y herramientas, formato, Clippy e inspección PE. Registro `spikes/evidence/quietdlp-final-visual-shell-20261127.log`.

En el ensayo posterior de bandeja se comprobó la visibilidad del mismo identificador de ventana de Windows antes de cerrar, después de ocultarse y tras la segunda instancia. El seguimiento sintético permaneció local y la cola mantuvo las 5.000 filas iniciales. Registro `spikes/evidence/m5-native-tray-window-handle-20261127.log`.

En la ventana de Windows, el diálogo de Papelera abrió con foco en Cancelar. Escape conservó el vídeo, su huella y los dos resultados de descarga. El ensayo posterior con `9fa9b2cf…5586d` esperó confirmación antes de mover el archivo sintético. Al vencer la espera cerró con código cero y dejó ambos vídeos en la carpeta de prueba. Registros `spikes/evidence/m5-windows-recycle-cancel-verified-20261127.log` y `spikes/evidence/m5-closing-window-20261126-dICZd3.json`.

Tras ajustar la vista previa de recorte, `tools/check.ps1 -Shell` volvió a pasar con 544 pruebas de Rust y 184 de JavaScript y herramientas. La compilación `9fa9b2cf…5586d` pasó también la revisión del separador en ambos temas, a tamaño mínimo y con colores forzados. Al desplazar las opciones, la cola mantuvo su posición y el selector quedó legible en los cinco casos. Registros `spikes/evidence/quietdlp-m5-frames-final-shell-20261127.log` y `spikes/evidence/m5-final-layout-{after,paper}-20261127.log`.

## Vista vertical

27 de noviembre. Sebas pidió corregir la ventana en vertical. La disposición en una columna está hecha y comprobada en `8179173e…1090c`. [Detalle y límites](evidence/M5-VISTA-VERTICAL.md). La apaisada no cambió en ese paso salvo el orden del formato de audio.

## Puerta 3

28 de noviembre. Sebas aprobó el diseño sobre la compilación de desarrollo de `535d2b9`, con las secciones de siempre y el formulario de descarga solo en la Cola. M5 sigue abierto por los demás pendientes de la tabla.
