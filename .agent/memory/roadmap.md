# Roadmap — ligero-core

> Estado (✅/[ ]) + referencia. Detalle vive en lessons/session_log.
> La lista de fases se completa UNA vez durante el bootstrap, copiando los
> nombres/orden de fases desde IMPLEMENTATION_PLAN.md. Después de eso, solo
> se actualiza el estado (✅/[ ]) de cada fase — no se vuelve a copiar el
> plan completo.

## Fases

- [ ] **Fase 0** — Cimientos y spikes
- [ ] **Fase 1** — Conexión al cliente
- [ ] **Fase 2** — Dominio, Store y servidor simulado (paralelizable con Fase 1)
- [ ] **Fase 3** — UI base y primera medición
- [ ] **Fase 4** — Lobby y cola
- [ ] **Fase 5** — Champ select
- [ ] **Fase 6** — Cierre, modo reemplazo y benchmark final
- [ ] **Fase 7** — Chat y amigos (opcional)

## Pendientes Críticos Detectados

- (vacío al arrancar — se agrega acá cualquier deuda técnica o decisión de arquitectura pendiente que no sea parte del plan original)
- Duplicación de crates en raíz y en `crates/` (a consolidar). (Ref: OPEN_QUESTIONS)
- Rust/Cargo no disponible localmente; validación diferida a CI. (Ref: OPEN_QUESTIONS 2026-11-28)
