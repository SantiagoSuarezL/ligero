# Session Log — ligero-core

> MEMORIA ACTIVA. Se lee completa al inicio de sesión.
> REGLA DE ROTACIÓN (obligatoria, no opcional): al cerrar CADA sesión nueva,
> la sesión que hoy está en "ÚLTIMA SESIÓN" se comprime a 1-3 líneas y pasa a
> "HISTORIAL RELEVANTE"; el detalle completo se mueve a `session_log_archive.md`.
> Nunca debe haber más de 1 sesión en detalle completo en este archivo.
> Si este archivo supera ~150-200 líneas, la compresión no se está
> aplicando — parar y corregir antes de seguir agregando.

---

## ÚLTIMA SESIÓN (detalle completo)

Sesión 1 — 2026-11-28 — Beam Free vía OpenCode

- Tarea 0.1: scaffold del workspace Cargo (8 crates en crates/), rust-toolchain.toml 1.100.1, deny.toml, .gitignore, CI en GitHub Actions. fmt/clippy/test pasan localmente.
- Correcciones de CI: job `deny` en ubuntu-latest con `EmbarkStudios/cargo-deny-action@v2.1.4`; deny.toml ajustado (`unmaintained = "workspace"`, eliminada clave `vulnerability`).
- Spikes S1 validados en local: kill-ux/launch-ux sin tumbar el backend; lobby por API con cola 4320; search-state y colas deshabilitadas documentadas en spec.
- Prototipo Slint en `spikes/slint-baseline/` (release, ~78,7 MB mediana) y script `tools/measure-memory.ps1`.
- Documentación actualizada: TECHNICAL_SPEC, ARCHITECTURE, IMPLEMENTATION_PLAN, RESEARCH_SPIKES, OPEN_QUESTIONS. Sin commits hasta este cierre.

---

## HISTORIAL RELEVANTE (comprimido, detalle completo en session_log_archive.md)

(vacío)
