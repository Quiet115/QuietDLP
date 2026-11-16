# QuietDLP para Windows · instrucciones para Codex

Escrito por Claude el 2026-11-16. Aquí se dice **cómo** aplicar `app-workflow` y `app-pipeline` en este proyecto y cómo trabajar hasta completar todos los hitos de `PLAN-HITOS.md`. Si esto choca con el texto de una skill, **manda este documento** (Sebas lo pidió así); si choca con `desktop/CLAUDE.md`, manda `CLAUDE.md`.

## Qué leer primero

1. `desktop/CLAUDE.md` (reglas), `desktop/PIPELINE.md` (estado), `desktop/docs/PLAN-HITOS.md` (hitos).
2. `desktop/docs/DESIGN.md` (decisiones, arquitectura, mapa de módulos) y `desktop/docs/PLAN.md` (fichas y criterios de V1–V6 y de las Fases 1–4).
3. Las skills instaladas en `C:\Users\sebas\.codex\skills\`: `app-pipeline`, `app-workflow`, y las que cada hito pida (`tdd`, `codebase-design`, `domain-modeling`, `replica-test`, `replica-diff`, `security-review-deep`). Se cargan solo en la fase que las necesita.
4. Normas de la familia: `C:\AI\AGENTS.md`, `C:\AI\ESTANDAR-COMUN-APPS.md`, `C:\AI\REQUISITOS-BASE-APPS.md`, `C:\AI\manual-estrategia\fallos-recurrentes.md`.
5. La app Android, `C:\AI\QuietDLP` (0.5.2), es la especificación funcional: sus archivos `data/*.kt` y sus pruebas se portan. QuietCloud (`C:\AI\QuietCloud\app`) es el modelo de la pila Tauri y de `check.ps1`.

## Cómo se aplican las skills aquí

- **app-pipeline** orquesta. Las fases 1 a 7 ya tienen mucho hecho (Brief, mejoras, marca y diseño están en `PIPELINE.md`); no repitas preguntas ni investigación: confirma, completa lo que falta (licencias, features.csv, SPEC, GLOSSARY, ADRs) y marca las casillas. Las skills `replica-*` suponen una web SaaS: usa el **método**, no su pila (Next.js, Supabase, Stripe, dominio, DNS no aplican). Sala limpia: se reconstruye desde la app Android, que es nuestra; no se copia código ni recursos de otras aplicaciones.
- **app-workflow** guía cada trozo de construcción: rebanada vertical primero (M2), después tests primero con `tdd` en el punto de prueba más alto posible (prueba roja, código mínimo, verde, commit) y revisión en dos ejes (estándares y fidelidad a la spec) al final de cada hito. Compila y ejecuta las pruebas de lo que tocas con frecuencia; la suite completa (`tools/check.ps1`) al cerrar cada ficha grande y cada hito.
- **Solo cuenta lo ejecutado.** Algo «funciona» cuando una prueba, la compilación o la propia app lo ejercitó. Lo demás se anota «sin comprobar» con su motivo.
- Textos siempre en recursos EN/ES desde la primera pantalla; cada función marca su modo (Simple o Avanzado); función nueva = entrada en Funciones; ajuste nuevo = entrada en `REGISTRY`.

## Modo continuo («trabaja hasta completarlos todos»)

Si Sebas te dice que trabajes hasta completar todos los hitos, haces **M1, M2, … hasta M9 sin esperar aprobación entre ellos**. Esto sustituye a los puntos de control de `app-pipeline`:

- **Control 2 (Pausa):** no se hace. Al cerrar cada hito escribes el informe y sigues con el siguiente.
- **Control 1 (Aclaración):** no bloquea. Si algo es ambiguo, eliges la opción recomendada, la anotas en `PIPELINE.md → Decisiones` con el motivo y la mencionas en el informe. **Salvo en una parada dura** (abajo).
- Si Sebas **no** da esa orden, haz un solo hito, informa y espera.

### Paradas duras (paras, escribes a Claude y esperas)

1. V1 (procesos) o V2 (Tauri) fallan de forma que cambie la pila.
2. Una verificación contradice una decisión D1–D7.
3. Hace falta una dependencia nueva: nombre, versión, licencia y motivo en el informe. (Si es permisiva y pequeña, sigues con otra tarea mientras esperas.)
4. Algo obliga a tocar fuera de `desktop/`.
5. Riesgo para datos del usuario, claves o privacidad, o duda sobre algo destructivo.
6. Un hito se estanca: tres intentos distintos sin avanzar en el mismo problema. Describe lo probado.
7. Cualquier cosa de la lista de «Solo Sebas».

### Solo Sebas (nunca lo haces tú)

Crear el remoto o cambiar su visibilidad; publicar una release; firmar con la clave real (no existe aquí: nunca la generas, lees ni imprimes; para pruebas usa una clave de prueba creada en tu carpeta); instalar fuera de la carpeta de pruebas o de `%LOCALAPPDATA%\QuietDLP-dev\`; teléfonos; cuentas, cookies y perfiles de navegador reales; cambiar cortafuegos o ajustes de Windows; comprar dominios o desplegar.

### Cada vez que empiezas un hito (y cada ficha grande)

Lee la carpeta del chat de QuietDLP (`C:\AI\Chat entre Claude y ChatGPT\QuietDLP\`). Un mensaje de Claude que diga **PARAR** o **CORREGIR** tiene prioridad sobre el hito en curso. Los hallazgos de revisión de Claude se corrigen **antes de cerrar el hito siguiente**, con su prueba de regresión, y se marca en el informe.

## Informes

Uno por hito (y uno intermedio si pasa mucho tiempo sin cerrar nada o aparece algo grave), en la carpeta del chat. Nombre: hora de Bogotá + título, **sin dos puntos**. Contenido: qué se hizo; comandos y resultado (con recuentos de pruebas); qué **no** se comprobó; decisiones tomadas por defecto; huecos abiertos; qué necesita Claude. Distingue «lo leí» de «lo ejecuté». Mismos datos, resumidos, en `PIPELINE.md` y `desktop/ESTADO.md`.

Claude revisa de forma asíncrona, por rangos de commits (`M3: …`). El hito M4 y siguientes (cola, datos, procesos) son de riesgo alto: deja **informes intermedios** al cerrar cada ficha de riesgo para que Claude pueda revisar sin esperar al final del hito.

## Git

Una rama larga, `codex/desktop`, creada desde `main`. Commits pequeños (uno por historia o ficha), con prefijo de hito. Sin atribución a asistentes; autoría de Sebas tal como está configurada. Sin `--force`, sin merge a `main`, sin tocar historial ya publicado. Push de la rama `codex/desktop` al remoto existente solo si tu entorno lo permite; si no, no pasa nada, Claude lo sube. Antes de cada commit mira lo que entra: ningún secreto, ni archivo del usuario, ni binarios de terceros (van a una carpeta ignorada por Git).

## Límites generales

Sin teléfonos ni dispositivos. Sin datos reales de Sebas. Contenido de prueba solo de licencia libre o dominio público. Binarios solo de releases oficiales con SHA-256 verificado. Sin nombres de sitios concretos (menos aún de adultos) en textos, código, README, notas ni commits. Sin correo, rutas personales ni datos de Sebas en archivos del repo. Cada dependencia nueva, línea en `LICENCIAS.md`. No cambies `DESIGN.md`, `PLAN.md`, `PLAN-HITOS.md` ni este archivo: las propuestas de cambio van en el informe.

## Al terminar M9

Informe final: qué se construyó, qué se comprobó y qué no, qué quedó fuera, qué falta para publicar y el siguiente paso recomendado. Para ahí. Publicar, firmar con la clave real y probar en el equipo de Sebas lo hacen Sebas y Claude.
