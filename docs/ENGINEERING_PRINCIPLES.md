# ENGINEERING_PRINCIPLES.md — Ligero

> Este documento es la **referencia que debe seguir el agente de código (Opencode) cuando exista ambigüedad**.
> Si dos fuentes se contradicen, gana la de mayor jerarquía (§1). Si ninguna resuelve la duda, **detente y pregunta** (§2).

## 0. Cómo leer la documentación

Orden de lectura al iniciar cualquier tarea:
1. Este documento.
2. `PRD.md` (qué y qué NO se hace).
3. `ARCHITECTURE.md` (dónde va cada cosa).
4. `TECHNICAL_SPEC.md` (cómo funciona).
5. `IMPLEMENTATION_PLAN.md` (en qué fase estamos y qué cuenta como terminado).
6. `RESEARCH_SPIKES.md` (evidencia y lo que sigue sin validar).

## 1. Jerarquía para resolver ambigüedades

De mayor a menor autoridad:

0. **Instrucciones globales del usuario (control humano).** Si el AGENTS.md global del usuario exige autorización explícita para crear archivos, ejecutar builds o pruebas, instalar dependencias o hacer commits, esa regla manda sobre cualquier paso de este plan. Que una tarea figure en `IMPLEMENTATION_PLAN.md` **no** equivale a autorización: la autorización la da el usuario en su mensaje.
1. **Política vigente de Riot** (portal de desarrolladores) y la ley.
2. **No-objetivos y restricciones de `PRD.md`** (§4 y §9).
3. **`ARCHITECTURE.md`** (capas, dependencias, ADR).
4. **`TECHNICAL_SPEC.md`**.
5. **Este documento.**
6. **`IMPLEMENTATION_PLAN.md`** (orden y alcance de fase).
7. Convenciones idiomáticas de Rust y de las crates usadas.
8. Tu criterio, siempre documentado.

Si una instrucción del usuario choca con los niveles 1–2, no la ejecutes: explica el conflicto.

## 2. Cuándo detenerte y preguntar

Detente, no improvises, y escribe la duda en `docs/OPEN_QUESTIONS.md` (fecha, contexto, opciones, tu recomendación) cuando:
- Necesites un endpoint, campo o comportamiento del cliente de Riot que **no esté** en `TECHNICAL_SPEC.md`.
- La tarea implique tocar algo de la lista negra o ampliar la lista blanca de endpoints.
- Un requisito contradiga la política de Riot o los no-objetivos.
- Quieras añadir una dependencia no prevista, una crate nueva al workspace o romper una regla de dependencias.
- Los resultados de un spike contradigan la documentación.
- No puedas cumplir el criterio de "terminado" de la fase.

## 3. Hechos y evidencia

- **No inventes endpoints, campos ni formatos.** La fuente de verdad es el swagger del cliente o los fixtures capturados.
- Lo no confirmado se marca en el código con `// UNVERIFIED(Sx): …` (donde Sx es el spike) y se lista en `TECHNICAL_SPEC.md` §18.
- Cuando valides algo, **actualiza el documento** correspondiente en la misma tarea. La documentación es parte del trabajo.
- Si algo funciona "de casualidad" con un cliente real, no lo des por correcto sin un fixture o prueba.

## 4. Reglas inviolables (cumplimiento)

El agente **nunca**:
- Lee memoria de otros procesos, inyecta código, hookea ni modifica archivos del cliente de Riot.
- Maneja, guarda o transmite credenciales, tokens de cuenta o cookies de Riot.
- Llama endpoints de tienda, compras, loot, login ni pagos (lista negra de `TECHNICAL_SPEC.md` §6).
- Envía peticiones de escritura fuera de la lista blanca.
- Automatiza acciones de juego sin intervención del usuario (aceptar partidas, elegir campeones, etc., por su cuenta). Toda acción nace de un clic explícito.
- Muestra información que el cliente oficial no mostraría.
- Termina procesos de Riot con llamadas del sistema operativo; usa el endpoint oficial y solo en modo reemplazo.
- Usa el nombre, logos o arte de Riot fuera de lo permitido (press kit, Data Dragon).
- Comunica con hosts distintos de `127.0.0.1` y `ddragon.leagueoflegends.com`.

## 5. Principios de código

### 5.1 General
- **Simple antes que ingenioso.** El código se escribe para ser leído por otro agente o persona.
- **Una responsabilidad por módulo.** Si un archivo supera ~400 líneas, evalúa dividirlo.
- **Tipos fuertes.** Newtypes para identificadores (`QueueId`, `ChampionId`, `CellId`). Enumeraciones en vez de cadenas mágicas.
- **Dominio puro.** `ligero-core` no hace I/O. Los efectos entran por traits.
- **Inmutabilidad por defecto.** `mut` solo cuando aporta claridad.
- **Sin código muerto.** Sin `TODO` huérfanos: cada `TODO` referencia un issue o una línea de `OPEN_QUESTIONS.md`.

### 5.2 Rust
- Toolchain fijada en `rust-toolchain.toml`. Sin características inestables (`nightly`).
- `cargo fmt` y `cargo clippy -- -D warnings` limpios siempre.
- `unsafe` está **prohibido** salvo aprobación expresa; si se aprueba, un comentario `// SAFETY:` explica el invariante.
- `unwrap`/`expect`/`panic!` solo en tests o con invariante demostrado por comentario.
- Errores: `thiserror` en librerías, `anyhow` solo en `ligero-app`. Nada de `Box<dyn Error>` en APIs públicas.
- Async: nunca bloquear dentro de funciones async; `spawn_blocking` para I/O bloqueante. No mantener un `Mutex` durante un `.await`.
- Canales **acotados**. Todo búfer tiene tope.
- Visibilidad mínima: `pub(crate)` por defecto.
- Documentación `///` en todo elemento público.

### 5.3 Idioma
- **Documentación de proyecto (`docs/`)**: español.
- **Código, identificadores, comentarios, mensajes de commit y de log**: inglés.
- **Texto visible al usuario**: español por defecto, en un único módulo de cadenas, listo para traducirse.

## 6. Memoria y rendimiento (el producto es la métrica)

- Toda estructura que crezca (listas, cachés, historiales de eventos) tiene tope explícito.
- Sin asignaciones por cuadro en rutas calientes de la UI.
- Imágenes: decodificar bajo demanda, caché LRU con tope, liberar al salir de la vista.
- Descartar eventos del WebSocket **antes** de deserializar si no interesan.
- Cualquier cambio con posible impacto en memoria o CPU se acompaña de una medición con `ligero-bench` (antes/después) en el PR.
- No optimizar sin medir; no declarar mejoras sin números.
- Al terminar cada ciclo de champ select, el estado asociado se libera (sin retención en el `Store`).

## 7. Pruebas

- Todo reductor, parser y validación de comandos tiene pruebas unitarias.
- Todo DTO tiene una prueba de contrato contra un fixture real sanitizado.
- Toda funcionalidad nueva se desarrolla primero contra `ligero-mock`.
- Los tests no dependen del reloj real, de la red ni de League instalado.
- Un bug se corrige primero reproduciéndolo con un test que falla.
- Los fixtures **nunca** contienen nombres reales, PUUID ni tokens.

## 8. Dependencias

- Mínimas. Antes de añadir una: ¿se puede resolver con la biblioteca estándar o con lo que ya tenemos?
- Criterios: mantenida (actividad reciente), licencia compatible, sin avisos de seguridad (`cargo deny`), tamaño razonable, features mínimas habilitadas.
- Versiones fijadas con `Cargo.lock` versionado.
- Cada dependencia nueva se justifica en el PR y se añade a `TECHNICAL_SPEC.md` §17.

## 9. Git y flujo de trabajo

- **Autorización primero:** sin autorización explícita del usuario, el agente **no** crea commits, ramas, push ni PR. Prepara los cambios, propone el mensaje de commit (Conventional Commits) y el usuario decide.
- Ramas pequeñas por tarea: `feat/…`, `fix/…`, `docs/…`, `chore/…`.
- Commits en **Conventional Commits** (`feat(lcu): add lockfile discovery`).
- Un PR = una tarea de `IMPLEMENTATION_PLAN.md`. Máximo ~500 líneas de diff salvo código generado o fixtures.
- Cada PR indica: tarea, requisito del PRD que cubre, pruebas añadidas, resultado de `fmt/clippy/test/deny`, y si cambia la lista de endpoints o la memoria.
- Cambios de arquitectura ⇒ nuevo ADR en `ARCHITECTURE.md` en el mismo PR.

## 10. Definición de "terminado" (global)

Una tarea está terminada solo si:
1. Cumple su criterio de aceptación en `IMPLEMENTATION_PLAN.md`.
2. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` y `cargo deny check` pasan.
3. Las pruebas nuevas existen y fallan sin el cambio.
4. Los documentos afectados están actualizados.
5. No se violó ninguna regla de §4.
6. El resumen del PR lista lo que **no** se pudo validar.

## 11. Cómo reportar

- Sé explícito sobre lo verificado y lo supuesto. Nunca afirmes que algo "funciona con el cliente real" si solo corrió contra el mock.
- Si algo no se pudo ejecutar (por falta de cliente de League, por ejemplo), dilo y entrega los pasos manuales para el humano.
- Entrega resultados de medición en tablas con método, escenario y entorno.
