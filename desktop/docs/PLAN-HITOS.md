# QuietDLP para Windows · plan por hitos

Escrito por Claude el 2026-11-16. **Este es el plan vigente.** Sin horas ni calendario: son hitos con criterios de aceptación, y Codex puede trabajar hasta completarlos todos (ver `ENCARGO-CODEX.md`). Alcance: **el producto completo** de `DESIGN.md` (todas las funciones de la app Android que aplican a Windows, más los extras de escritorio). `PLAN.md` queda como detalle de las fichas de cada fase; aquí manda el orden y los criterios de cierre.

Un hito se cierra cuando todos sus criterios están **ejecutados** (prueba, compilación o la propia app), no solo leídos. Lo no comprobado se anota como «sin comprobar» con su motivo, en `ESTADO.md` y en el informe.

## Orden de hitos

| Hito | Nombre | Pipeline / workflow | Detalle |
|---|---|---|---|
| M1 | Fundamentos y verificaciones de riesgo | pipeline 1–7 | abajo |
| M2 | Rebanada vertical | workflow 4 | abajo |
| M3 | Núcleo puro completo | workflow 5, pipeline 8 | `PLAN.md` Fase 1 |
| M4 | Motor y cola completos | workflow 5, pipeline 8 | `PLAN.md` Fase 2 |
| M5 | Interfaz principal completa | workflow 5, pipeline 8 | `PLAN.md` Fase 3 |
| M6 | Ajustes y piezas comunes | workflow 5, pipeline 8 | `PLAN.md` Fase 4 |
| M7 | Calidad y paridad | pipeline 9–10 | abajo |
| M8 | Revisión final | workflow 6, pipeline 11–13 | abajo |
| M9 | Candidata a versión | pipeline 14 (solo la lista previa) | abajo |

Cada hito va en commits pequeños de la rama `codex/desktop`, con el prefijo del hito (`M3: …`). Al cerrar un hito: informe en la carpeta del chat, `PIPELINE.md` y `ESTADO.md` al día.

## M1 · Fundamentos y verificaciones de riesgo

Documentos (pipeline fases 1 a 7, usando lo que ya existe como entrada, no repitiendo preguntas):
- `PIPELINE.md` al día (la plantilla ya está rellenada con Brief, decisiones y las fases que no aplican).
- `LICENCIAS.md` (fase 1b): cada binario y crate previsto con licencia verificada, versión, URL oficial y SHA-256 (ffmpeg/ffprobe GPL, yt-dlp, gallery-dl, motor de JavaScript, Tauri y crates).
- `replica/features.csv` (fase 2; parte de `C:\AI\QuietDLP\replica\features.csv`, la matriz de Android): una fila por función de la app Android (`README.md` y pestaña Funciones), con su destino en Windows (igual / adaptada / nueva / no aplica) y su modo (Simple o Avanzado). Es la base de la medida de paridad de M7.
- `docs/SPEC.md` (fase 4): historias numeradas con criterio de aceptación comprobable, derivadas de `DESIGN.md` y del csv. Todo el alcance entra; «Después» solo para lo que `DESIGN.md §13` y «Más adelante» de `PLAN.md` dejan fuera (ARM64, portable, extensión de navegador, firma de código).
- `GLOSSARY.md` y `docs/adr/` (fases 4–5): ADRs de la pila, el formato de datos y la licencia; marca (fase 6) y diseño (fase 7): se conservan la marca QuietDLP y `docs/design-system.md` de Android; solo se anota.

Verificaciones de riesgo (código desechable en `desktop/spikes/`, ignorada por Git; el entregable es la respuesta con evidencia). Los criterios de aceptación de **V1 a V6 son los de S1 a S6 de `PLAN.md`, Fase 0**. Orden: V1 y V2 primero; si fallan de forma que cambie la pila, **parar y avisar**.

Cierre: V1–V6 con veredicto (sirve / con límites / no sirve), decisiones D1–D7 confirmadas o con propuesta de cambio en el informe, `LICENCIAS.md` y `SPEC.md` completos.

## M2 · Rebanada vertical

Flujo mínimo de extremo a extremo con datos reales: pegar un enlace → descargar con progreso → archivo en `Videos\QuietDLP` → fila en el historial persistente.
- Workspace `desktop/` con `core/qdlp-core`, `core/qdlp-engine`, `app/src-tauri`, `app/ui`; `tools/check.ps1`; versiones fijadas de QuietCloud.
- Ejecutor de procesos de V1 y gestor de motores mínimo (yt-dlp, ffmpeg, motor de JavaScript elegido en V3).
- Núcleo mínimo con vectores: `UrlUtils`, `QualityLevel`, `FileNameTemplate` simple con saneado de Windows.
- Cola mínima (1 descarga), almacén de historial atómico, mover al destino sin pisar archivos.
- Interfaz mínima (campo de enlace, barra de progreso, historial) con textos en recursos EN/ES desde la primera pantalla.
- Un instalador de prueba que instala y desinstala limpio en una carpeta de pruebas.

Cierre: recorrido real con un clip de licencia libre, `check.ps1` verde, E1 de V1 repetido sobre la app real.

## M3 a M6 · Construcción

Siguen `PLAN.md` Fases 1 a 4 (fichas y criterios allí), en este orden. Para cada ficha: workflow fase 5 (`tdd`: prueba roja, código mínimo, verde, commit). Reglas de datos de `DESIGN.md §6–§8` y de `fallos-recurrentes.md`. Ninguna ficha se da por cerrada sin su prueba ejecutada.

Cierre de cada hito: `check.ps1` completo en verde, informe con casos portados u omitidos (con motivo), y `ESTADO.md`.
- M3 cierra con los vectores de todos los módulos de `DESIGN.md §3` marcados «Portar».
- M4 cierra con las pruebas de fallo de la cola, los almacenes y los archivos (falla la segunda escritura, archivo dañado, espacio desconocido, pisar archivos, Papelera, pendientes > 500 con aviso).
- M5 cierra con el recorrido real completo de la interfaz, teclado incluido, y 5 000 filas de historial fluidas.
- M6 cierra con la lista de `ESTANDAR-COMUN-APPS.md` (§1, 3, 4, 6, 7, 9, 11, 12, 13) cumplida punto por punto, cada requisito cumplido / incumplido con motivo / no aplicable.

## M7 · Calidad y paridad

- `replica-test`: plan de pruebas de flujos y casos límite (archivo enorme, formato raro, sin espacio, cancelar a medias, ruta larga, nombre repetido, red caída, motor roto) ejecutado en la app real, con informe.
- Pruebas de caos propias (la skill `tiny-monkey` no cubre Tauri): bucle que lanza acciones al azar sobre la interfaz y la cola con una carpeta de datos aislada y comprueba que no hay cierres, procesos huérfanos ni archivos pisados.
- `replica-diff`: paridad contra `replica/features.csv`. **Objetivo: 100 % de las funciones obligatorias del alcance; lo parcial lleva nota.** Si no se alcanza, volver a M4–M6 con la lista de lo que falta (bucle).
- Accesibilidad: teclado completo, Narrator, alto contraste, escala 200 %, con informe de hallazgos.
- Rendimiento: arranque, memoria y CPU en reposo, historial grande, 5 descargas a la vez; medidas anotadas frente al presupuesto de `DESIGN.md §12`.

## M8 · Revisión final

- Workflow fase 6: revisión del propio diff (estándares y fidelidad a la `SPEC.md`) y la lista de lanzamiento.
- `security-review-deep` sobre procesos, rutas, actualizador, sesiones y la capa Tauri; hallazgos corregidos con su prueba de regresión.
- `REQUISITOS-BASE.md` y `ESTANDAR-COMUN-APPS.md`: cada requisito cumplido, incumplido (motivo) o no aplicable.
- Barrido de licencias y avisos (pipeline 12): `AVISOS-DE-TERCEROS.md` generado, cada dependencia con su línea.
- README, notas de versión sin Markdown crudo, `docs/RED.md` (salidas de red) y `ESTADO.md` completos. Revisión de huecos global del pipeline.

## M9 · Candidata a versión

- Instalador reproducible con `build-windows.ps1`; instalar, actualizar desde una versión anterior de prueba y desinstalar sin perder datos.
- Script de publicación en **ensayo, sin publicar**: pruebas, SHA-256, firma con **clave de prueba**, comprobación de etiqueta `desktop-vX.Y.Z` y de `--latest=false`.
- Lista previa de despliegue (pipeline 14) completada hasta antes de publicar.

Cierre: informe final con lo comprobado y lo no comprobado, y lo que falta para publicar. **Termina el trabajo autónomo.** Publicar, firmar con la clave real y probar en el equipo de Sebas: Sebas y Claude.
