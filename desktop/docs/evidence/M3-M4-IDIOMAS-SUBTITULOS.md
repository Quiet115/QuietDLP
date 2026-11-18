# M3–M4 · Nombres de idiomas de subtítulos

2026-11-18, 01:07 Bogotá. No cierra hitos.

Android obtiene nombres ingleses mediante Locale, con respaldo del sitio o código. El núcleo Rust solo reconocía doce idiomas. El sondeo de Windows ahora consulta su catálogo local con GetLocaleInfoEx y LOCALE_SENGLISHDISPLAYNAME, sin leer la configuración regional del usuario. El núcleo recibe un proveedor de nombres; conserva su implementación portátil de respaldo. Los códigos originales y el orden manual/automático siguen intactos, quitando `-orig` únicamente al consultar el nombre.

La prueba nueva falló primero por las interfaces ausentes. Luego pasó con nombres adicionales, pista original automática, orden y respaldo ante nombres vacíos, demasiado largos o con controles. Dos pruebas del adaptador Windows comprueban idiomas/regiones y entradas inválidas sin recurrir al idioma predeterminado. Ejemplo subtitle-languages ejecutado en este Windows: nl Dutch, tr Turkish, uk Ukrainian, es-419 Spanish (Latin America), zh-Hans Chinese (Simplified), en-US English (United States); desconocido null. Evidencia ignorada subtitle-languages.json.

Solo se habilita Win32_Globalization en windows 0.62.2 ya aprobado. Cargo.lock conserva SHA-256 82cb1e4be0d375b7272c2b2aca9c186f9d822b8219460bdb83f583f3b884a792. Avisos regenerados sin diferencias de contenido: 274 archivos de registro verificados, 199 textos, cero ausencias.

tools/check.ps1 -Shell correcto: 216 pruebas Rust ordinarias de núcleo/motor, 19 nativas, 69 UI, 12 herramientas; formato, Clippy, sintaxis, release x64/manifiesto correctos. Evidencia subtitle-catalog-check.log. El aviso conocido del plugin actualizador todavía sin integrar permanece. No se abrió una ventana ni se probó un sitio real. Los nombres son los disponibles en este Windows; no se promete coincidencia literal con cada versión de Java/Android ni soporte de todos los tags privados.

Referencias primarias: [GetLocaleInfoEx](https://learn.microsoft.com/en-us/windows/win32/api/winnls/nf-winnls-getlocaleinfoex), [nombres ingleses](https://learn.microsoft.com/en-us/windows/win32/intl/locale-senglish-constants). Los datos del catálogo pueden variar entre versiones de Windows. Instalador anterior, sin publicación.
