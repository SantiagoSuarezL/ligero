# AGENTS.md — Ligero

Ligero es un experimento: una UI nativa en Rust (Slint) que reemplaza la interfaz de League of Legends en el flujo previo a la partida, hablando con la API local del cliente oficial. No es un cliente completo ni un producto comercial.

La documentación vive en `docs/`. **Este archivo es corto a propósito: lee los documentos según la tarea.**

## Relación con las instrucciones globales

Este archivo **complementa** el AGENTS.md global del usuario, no lo reemplaza. Si algo de aquí o de `docs/` choca con el control humano del global (autorizar archivos, builds, pruebas, instalaciones y commits), **gana el global**: que una tarea esté en el plan no la autoriza; la autoriza el mensaje del usuario. Al terminar una tarea, detente.

## Antes de cualquier tarea

1. `docs/ENGINEERING_PRINCIPLES.md` (ya se carga siempre; es la referencia ante ambigüedad).
2. `docs/IMPLEMENTATION_PLAN.md`: identifica la fase actual y la tarea exacta. Trabaja **solo** en esa tarea.
3. Lee bajo demanda, según lo que toques:
   - Qué se hace y qué no: `docs/PRD.md`
   - Dónde va cada cosa: `docs/ARCHITECTURE.md`
   - Cómo funciona cada pieza: `docs/TECHNICAL_SPEC.md`
   - Qué está validado y qué no: `docs/RESEARCH_SPIKES.md`

## Reglas que nunca se rompen (detalle en ENGINEERING_PRINCIPLES §4)

- No leer memoria de otros procesos, no inyectar, no modificar archivos del cliente de Riot.
- No manejar credenciales ni tokens de cuenta de Riot.
- No llamar endpoints fuera de la lista blanca; nunca tienda, compras, loot ni login.
- No automatizar acciones de juego: toda acción nace de un clic del usuario.
- No inventar endpoints ni campos: la fuente de verdad es el swagger o los fixtures.
- Solo hablar con `127.0.0.1` y `ddragon.leagueoflegends.com`.

## Tareas marcadas HUMANO

Las tareas `HUMANO` del plan requieren el cliente de League y una cuenta real. **No las ejecutes.** Prepara scripts o instrucciones paso a paso, entrégalas y detente.

## Si hay duda

Detente y registra la pregunta en `docs/OPEN_QUESTIONS.md` (fecha, contexto, opciones, tu recomendación). No improvises sobre política de Riot, endpoints no documentados o dependencias nuevas.

## Comandos (cuando exista el workspace)

```
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
cargo deny check
```

## Idioma

- `docs/` en español.
- Código, identificadores, comentarios, commits y logs en inglés.
- Texto visible al usuario en español, centralizado en un módulo de cadenas.

## Al terminar una tarea

Reporta: qué hiciste, resultado de los comandos de arriba, qué **no** pudiste validar (por ejemplo, por no tener el cliente de League) y qué documentos actualizaste.
