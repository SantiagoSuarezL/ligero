# OPEN_QUESTIONS.md — Ligero

## 2026-11-28 — Tarea 0.1: Rust/Cargo no disponible en el entorno

- **Contexto:** Durante la tarea 0.1 se intentó ejecutar `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` y `cargo deny check`. El entorno local no tiene `cargo`, `rustc` ni `cargo-deny` instalados (no se encontraron en `PATH` ni en ubicaciones comunes).
- **Impacto:** No se pudo validar que el workspace compile. Los archivos se crearon siguiendo la estructura de `ARCHITECTURE.md` §4 y la configuración de `TECHNICAL_SPEC.md` §15.
- **Opciones:**
  1. Instalar Rust vía rustup (requiere autorización del usuario; no instalado por el agente por política).
  2. Validar únicamente en CI (GitHub Actions, runner Windows) una vez se haga push (requiere autorización de push).
  3. Diferir la validación local hasta que el usuario confirme la instalación.
- **Recomendación:** El usuario instala Rust (rustup) y `cargo-deny` (`cargo install cargo-deny`), y luego re-ejecuta los cuatro comandos. El agente no instala dependencias sin autorización.

## 2026-11-27 — Tarea 0.1: esquema de deny.toml y versiones de Actions sin validar

- **Contexto:** En esta ejecución se crearon `deny.toml` y `.github/workflows/ci.yml`. El esquema de `deny.toml` (v2) y las versiones fijadas de las GitHub Actions (`actions/checkout@v4`, `dtolnay/rust-toolchain@stable`, `cargo install cargo-deny`) no se validaron localmente porque el usuario no autorizó ejecutar `cargo deny` ni instalar dependencias. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` y `cargo test --workspace` sí pasaron.
- **Impacto:** Si el esquema de `deny.toml` es inválido o las Actions cambian, el CI fallará en el primer push.
- **Opciones:**
  1. Validar `cargo deny check` en CI tras el primer push y ajustar el esquema según el error.
  2. Revisar manualmente el esquema contra la documentación vigente de cargo-deny antes de hacer push.
- **Recomendación:** Validar en CI (opción 1) y corregir si falla; no se instala nada localmente sin autorización.

Actualización: se reemplazó `cargo install cargo-deny` por `EmbarkStudios/cargo-deny-action@v2.1.4` en un job separado `deny` con runner `ubuntu-latest`, porque la acción es un container action solo soportada en Linux. La versión `v2.1.4` fue verificada por el usuario como la de la **acción**; la versión `0.22.2`/`0.22.1` corresponde a la herramienta `cargo-deny` que la acción incluye, no a la acción misma. `actions/checkout@v4` se mantiene sin versión exacta confirmada (UNVERIFIED).