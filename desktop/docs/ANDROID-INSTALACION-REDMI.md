# Instalación de QuietDLP 0.5.2 en el Redmi

Pendiente comunicado por Sebas el 18 de noviembre de 2026. El teléfono es de su padre. El mensaje se recuerda aproximadamente como «paquete no disponible» o «no compatible»; todavía no conocemos su texto exacto ni la versión de Android. No se ha reproducido el rechazo y no hay una causa confirmada.

## Qué recoger mañana

1. En «Acerca del teléfono», anotar el modelo exacto —incluido Note, Pro y 4G/5G si aparecen—, la versión de Android y la versión de HyperOS/MIUI. No hacen falta IMEI, número de serie, cuentas ni datos personales.
2. Anotar el nombre completo y tamaño del archivo APK recibido, de dónde se obtuvo y qué aplicación se usó para abrirlo: gestor de archivos, mensajería, navegador, Bluetooth, etc. Indicar si se compartió el archivo original o se extrajo desde una aplicación ya instalada.
3. Confirmar si QuietDLP ya estaba instalada antes. Si lo estaba, apuntar su versión. Conservarla y conservar sus datos: no desinstalar ni borrar datos para probar.
4. Al intentar instalar, copiar el mensaje completo tal como aparece, incluyendo detalles o códigos. Una foto de ese aviso también sirve. Anotar si falla al abrir el archivo o después de pulsar «Instalar».
5. Comprobar qué aplicación concreta tiene permitido instalar aplicaciones desconocidas y si coincide con la que abrió el APK. Basta anotar su estado; no desactivar Play Protect ni cambiar protecciones de HyperOS para esta recogida.
6. Apuntar aproximadamente cuánto almacenamiento interno libre queda. Si el archivo aún está dentro de un mensaje o enlace temporal, indicar si llegó a guardarse completo como archivo local antes de abrirlo.

Solo necesitamos esos datos para la siguiente revisión. Cualquier prueba adicional con el teléfono se acordará cuando esté disponible y con permiso de su dueño.

## Plantilla para responder aquí

```text
Modelo exacto:
Android:
HyperOS/MIUI:
APK: nombre y tamaño:
Origen del APK y aplicación que lo abrió:
¿QuietDLP estaba instalada antes? ¿Qué versión?:
Mensaje exacto:
¿Falla al abrir el archivo o al pulsar Instalar?:
Aplicación con permiso para instalar desconocidas:
Almacenamiento interno libre aproximado:
```

## Qué se comprobó en el ordenador

Se inspeccionó el APK release que está en este proyecto, sin modificarlo, instalarlo ni leer claves privadas:

| Dato | Resultado |
| --- | --- |
| Paquete | com.quietdlp.app |
| Versión / código | 0.5.2 / 36 |
| Tamaño exacto | 64.236.361 bytes, aproximadamente 61,3 MiB |
| Android mínimo real del APK | API 24, Android 7.0 |
| Android objetivo | API 35; esto no significa que exija Android 15 |
| Arquitectura incluida | arm64-v8a |
| Firma | apksigner verify correcto, esquema v2, un firmante |
| SHA-256 del archivo | d45db4d59342bc515681f33dfb7ee5bd57196d0cc54f39893974f20ebf399a1a |

Las cinco bibliotecas/ejecutables ELF ARM64 presentes tienen segmentos de carga alineados a 16 KiB. Otros dos archivos llamados .so son archivos de recursos de los motores, no ELF. Esta inspección estática no certifica todo el funcionamiento en dispositivos de 16 KiB ni demuestra la causa del rechazo.

El APK debug local corresponde a 0.5.1/código 35 y tiene otra firma. Una instalación previa con firma distinta puede impedir actualizarla, pero no sabemos si existe esa situación en el teléfono. No se propone desinstalar nada para comprobarlo. Tampoco sabemos si el archivo compartido coincide con este release local: el nombre «0.5.2» por sí solo no acredita su integridad.

Las fichas oficiales del [Redmi Note 14 Pro](https://www.mi.com/global/support/faq/details/KA-521487/) y del [Pro 5G](https://www.mi.com/sg/support/faq/details/KA-521445/) describen procesadores de 64 bits. Eso hace menos probable una incompatibilidad básica de CPU si se trata de uno de esos modelos; el modelo y sistema del teléfono concreto siguen sin comprobar.

Xiaomi explica que el permiso se concede a la [aplicación que abre el instalador](https://www.mi.com/global/support/faq/details/KA-06974/). Android también distingue el [permiso por origen](https://developer.android.com/studio/publish#unknown-sources). Tenerlo activado no comprueba la firma, integridad, compatibilidad ni acceso al archivo compartido. La [documentación oficial sobre páginas de 16 KiB](https://developer.android.com/guide/practices/page-sizes) exige revisar las bibliotecas nativas; aquí solo se realizó la inspección indicada.

No se conectó ningún teléfono, no se cambiaron ajustes de Android y no se modificó el código Android. Se aplaza el diagnóstico profundo hasta tener el mensaje y los datos anteriores; continúa el plan Windows M1–M9.
