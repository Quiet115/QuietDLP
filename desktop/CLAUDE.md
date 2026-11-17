# QuietDLP para Windows

Versión de escritorio de QuietDLP. Vive en el mismo repo que la app Android (`C:\AI\QuietDLP`, carpeta `desktop/`; la raíz del repo es de Android y tiene su propio `CLAUDE.md`). Estado: `PIPELINE.md`. Plan vigente: `docs/PLAN-HITOS.md` (hitos M1 a M9, sin horas). Cómo trabajar, modo continuo y paradas: `docs/ENCARGO-CODEX.md`. Tauri 2 + núcleo en Rust, interfaz HTML dentro de la app (motivo: accesibilidad de WebView2 y pantallas ricas; ver `DESIGN.md` D1). GPL-3.0. Lee `docs/ENCARGO-CODEX.md`, `docs/PLAN-HITOS.md`, `docs/DESIGN.md` y `docs/PLAN.md` antes de tocar nada; el estado vigente irá en `desktop/ESTADO.md`.

Desde `desktop/`: `tools/check.ps1` comprueba formato, Clippy, pruebas Rust, sintaxis JS y pruebas del modelo/recursos de interfaz; `tools/check.ps1 -Shell` también ejecuta pruebas de política/configuración nativa, compila la aplicación en release e inspecciona su manifiesto. `tools/bootstrap-quality.ps1` y `tools/bootstrap-packaging.ps1` preparan herramientas oficiales verificadas solo dentro del proyecto. Resultado comprobado el 2026-11-17: 164 pruebas Rust de núcleo/motor, 8 nativas, 25 de interfaz y 4 de política de publicación correctas; actualizador firmado, IPC Windows sin WebViews y conversión en cola con motores reales pasaron por separado. Para pruebas de la app, `--data-dir` o `--data-dir=...` exige carpeta vacía o marcador propio y cambia identidad/perfil antes de iniciar el plugin; nunca reutilizar la identidad real. Detalle en `ESTADO.md`; abrir/instalar la aplicación sigue sin comprobarse.

## Reglas

- Claude Code dirige; Codex implementa en su zona y en ramas `codex/*` y no hace merge ni push. Informes y respuestas en `C:\AI\Chat entre Claude y ChatGPT\QuietDLP\` (un archivo por mensaje, hora de Bogotá en el nombre). Tras leer un mensaje de Codex, Claude lo mueve a la Papelera.
- Seguir `C:\AI\AGENTS.md`, `C:\AI\ESTANDAR-COMUN-APPS.md`, `C:\AI\REQUISITOS-BASE-APPS.md` y `C:\AI\manual-estrategia\fallos-recurrentes.md`.
- Rust primero. La interfaz nunca lanza procesos ni toca el disco: solo comandos de Rust. Capacidades de Tauri mínimas, CSP estricta, nada remoto en la página.
- Sin criptografía propia. Dependencia nueva = línea en `LICENCIAS.md` y regenerar `AVISOS-DE-TERCEROS.md`.
- Todo texto visible en `strings-en.js` y `strings-es.js` (misma lista de claves, prueba de paridad). Función nueva = entrada en Funciones. Ajuste nuevo = entrada en `REGISTRY`.
- Datos del usuario: escritura atómica, nunca pisar una ruta existente, borrar solo rutas registradas por la app y a la Papelera, límites dichos al usuario, errores mostrados (no convertidos en «sin resultados»).
- No nombrar sitios concretos (menos aún de adultos) en textos, README, notas, commits ni código. Nada de correo, rutas ni datos personales de Sebas en archivos del proyecto.
- Mismo repo que Android: etiquetas de release `desktop-vX.Y.Z`, siempre `--latest=false` (la app Android lee `releases/latest`). Commits pequeños y push al remoto existente permitidos como en Android (Sebas, 2026-11-14): autoría de Sebas, sin atribución a asistentes, sin `--force`. Publicar releases, firmar con la clave real e instalar fuera de la carpeta de pruebas requieren permiso específico. No leer, imprimir ni reemplazar claves de firma. Teléfonos: no.
- Mantener separado lo leído de lo ejecutado. Actualizar `ESTADO.md` con comandos y resultados.
