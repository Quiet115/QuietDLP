# M5 · Interfaz principal de Windows

27 de noviembre de 2026. Revisión de cierre abierta. El recorrido de la ventana con datos aislados usó `c90043b3…27f47`. El puente de ensayo leyó el contenido de WebView2 y envió las teclas a esa copia de QuietDLP.

| Recorrido | Resultado | Pendiente |
| --- | --- | --- |
| Teclado y confirmaciones | Tab pasó del selector de modo a Ajustes y luego a Enlace multimedia. Espacio activó Avanzado. La confirmación de acceso local enfocó Cancelar. Escape devolvió el foco al campo y conservó la cola. | Tecnología de asistencia de Windows en la candidata. |
| Descarga y navegación | Simple, Avanzado y un grupo de dos enlaces guardaron cuatro vídeos sintéticos con la misma huella que el original. Se visitaron Siguiendo y Convertir un archivo. El enlace de Avanzado llegó por un evento de arrastre de WebView2. | Arrastre desde otra aplicación y activación del protocolo registrado. El ensayo de Ctrl+V se aplazó al encontrar ocupado el portapapeles. |
| Historial | La ventana filtró 5.000 filas y devolvió solo la coincidencia. La respuesta visible se observó a los 72 ms en el recorrido que completó ambas descargas. La cifra incluye el mecanismo de comprobación de la prueba. | Repetición en la candidata instalada. |
| Diálogos de archivos y descarga | Los ensayos anteriores comprobaron el selector de conversión, el recorte de un vídeo, SRT en dos idiomas, los formatos de audio y las fotos. [Conversión](evidence/M7-PARIDAD.md) · [Recorte](evidence/M4-M5-RECORTE.md) · [SRT](evidence/M4-M5-SUBTITULOS-CAPITULOS.md). | Cuadrícula de fotogramas desde una fuente HTTPS compatible y confirmación de la operación de Papelera desde la ventana. |
| Bandeja, protocolo y cierre | Una compilación previa reabrió mediante una segunda instancia. La compilación final recibió una URI `quietdlp://` desde un segundo proceso, conservó sus parámetros y cerró con código cero mediante el servicio nativo. Quedaron las 5.002 filas y las dos salidas verificadas. [Bandeja](evidence/M1-M5-BANDEJA.md). | Las acciones del icono de la bandeja y la barra de tareas. Queda invocar el protocolo desde el registro del instalador. |

Registros `spikes/evidence/m5-native-window-repeat-20261127.log` y `spikes/evidence/m5-native-two-modes-repeat-20261127.log`. [Estado del proyecto](../ESTADO.md).

La compilación final `d27c0c03…e2ba14` pasó la comprobación visual en ambos temas y colores forzados. Repitió los recorridos de teclado y descarga y volvió a filtrar las 5.000 filas. El ensayo del grupo conservó las 5.004 filas al cerrar. Registros `spikes/evidence/m5-native-protocol-close-20261127.log`, `spikes/evidence/m5-native-group-20261127.log` y `spikes/evidence/m5-windows-paste-20261127.log`. [Formulario, opciones y cola](evidence/M5-ESPACIADO-BARRA.md#formulario-opciones-y-cola).

La suite completa de esta misma compilación pasó con 544 pruebas Rust, 184 de JavaScript y herramientas, formato, Clippy e inspección PE. Registro `spikes/evidence/quietdlp-final-visual-shell-20261127.log`.
