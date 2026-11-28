# Tech Stack — ligero-core

> Se completa la primera vez durante el bootstrap (ver BOOTSTRAP.md),
> leyendo ARCHITECTURE.md/TECHNICAL_SPEC.md UNA vez. Después de eso, este
> archivo se actualiza SOLO si un cambio de stack/arquitectura es inamovible
> (ver PROTOCOLO_SALIDA.md §1) — no en cada sesión.

## Stack Actual

**Lenguaje:** Rust (estable, edición 2021+), toolchain fijado en `rust-toolchain.toml`.

**Dependencias principales:**
- Runtime async: `tokio` (multihilo, pocos hilos)
- HTTP: `reqwest` con `rustls`
- WebSocket: `tokio-tungstenite` con `rustls`
- Serialización: `serde`, `serde_json`, `toml`
- Errores: `thiserror` (librerías), `anyhow` (solo `ligero-app`)
- Logs: `tracing`, `tracing-subscriber`, `tracing-appender`
- Secretos: `secrecy`
- Rutas: `directories`
- UI: `slint`
- Procesos / medición: `sysinfo`
- Servidor simulado: `axum` (solo `ligero-mock`)
- Imágenes: `image` (features mínimas)
- Auditoría: `cargo-deny`

**Arquitectura:**
```
ligero/ (workspace root)
├── crates/
│   ├── ligero-core/       # dominio puro: modelos, Store, reductores, comandos, traits
│   ├── ligero-lcu/        # conexión al cliente: discovery, HTTP, WS, DTO, allowlist
│   ├── ligero-assets/     # Data Dragon + caché en disco + LRU en RAM
│   ├── ligero-platform/   # rutas, config TOML, localización de instalación
│   ├── ligero-ui/         # vistas Slint, view-models
│   ├── ligero-app/        # binario: main, logging, runtime, cableado
│   ├── ligero-mock/       # servidor LCU simulado (axum) + escenarios
│   └── ligero-bench/      # muestreo de memoria/CPU y reportes
├── spikes/
│   └── slint-baseline/   # prototipo de medición (excluido del workspace)
├── docs/
├── tools/
├── .agent/memory/
├── Cargo.toml (workspace)
├── rust-toolchain.toml
├── deny.toml
└── .github/workflows/ci.yml
```

**Configuración tooling:** `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` (CI job `build`, runner Windows); `cargo deny check` en job `deny` (runner Ubuntu, `EmbarkStudios/cargo-deny-action@v2.1.4`).

**Suite de tests:** pendiente de ejecución local (Rust/Cargo no disponible en el entorno; ver OPEN_QUESTIONS.md).

---

## Protocolos Críticos (Inamovibles)

> Protocolos Críticos solo para invariantes que costó aprender — no transcribir
> el spec. Regla corta y prescriptiva acá. La historia completa (bug, root
> cause, código) vive en `lessons_learned.md` o `lessons_learned_archive.md` —
> referenciada por número `(Ref: X.Y)`, nunca repetida palabra por palabra.

(vacío al arrancar — se agrega un ítem numerado cada vez que una decisión de
arquitectura se vuelve inamovible, con referencia a la Regla de Oro que la originó)
