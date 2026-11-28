# IMPLEMENTATION_PLAN.md — Ligero

> Versión 0.1 · 2026-11-12. Responde **en qué orden construir y cómo saber que cada fase terminó**.
> Aplica siempre la "Definición de terminado" global de `ENGINEERING_PRINCIPLES.md` §10, además del DoD de cada fase.

## Convenciones

- **Quién:** `HUMANO` = requiere tu PC con League y tu cuenta; `AGENTE` = Opencode puede hacerlo sin el juego; `ORQUESTADOR` = revisión y actualización de docs.
- **Compuertas (Go/No-Go):** puntos donde se decide si el proyecto sigue, se reduce o se detiene.
- Una fase no empieza hasta que la anterior cumple su DoD, salvo que se indique "paralelizable".

## Mapa

```
F0 Spikes ─▶ F1 Conexión ─▶ F2 Estado+Mock ─▶ F3 UI base ─▶ F4 Lobby/Cola ─▶ F5 Champ select ─▶ F6 Cierre y benchmark ─▶ (F7 Chat, opcional)
   │ Compuerta A                                   │ Compuerta B
```

---

## Fase 0 — Cimientos y spikes

**Objetivo:** convertir las hipótesis de `RESEARCH_SPIKES.md` en hechos y dejar el repositorio listo.

| # | Tarea | Quién |
|---|-------|-------|
| 0.1 | Crear workspace Cargo con las crates de `ARCHITECTURE.md` §4 (vacías, compilando), `rust-toolchain.toml`, `deny.toml`, CI en Windows. | AGENTE | ✅ Completada 2026-11-28. CI verde tras 5 correcciones; ver `OPEN_QUESTIONS.md`. |
| 0.2 | **S1:** probar que el backend de League sigue vivo tras `kill-ux` (procedimiento en `RESEARCH_SPIKES.md`). | HUMANO |
| 0.3 | **S2:** probar el cierre de la UI del Riot Client tras el login. | HUMANO |
| 0.4 | **S3:** volcar el swagger de League (y del Riot Client si existe), guardarlo en `fixtures/swagger/{parche}/`. Confirmar formato de lockfile, WebSocket, y endpoints pendientes. | HUMANO + AGENTE |
| 0.5 | **S4:** medir la línea base del cliente oficial con el protocolo (script de PowerShell o `ligero-bench` temprano). | HUMANO |
| 0.6 | **S5:** prototipos mínimos Slint y GPUI (ventana con ~170 iconos) y medir. | AGENTE + HUMANO |
| 0.7 | Registrar el producto en el portal de desarrolladores (descripción, endpoints de la lista blanca, aviso legal). | HUMANO |
| 0.8 | Actualizar `RESEARCH_SPIKES.md`, `TECHNICAL_SPEC.md` §18 y `ARCHITECTURE.md` (ADR-2) con los resultados. | ORQUESTADOR |

**DoD Fase 0**
- [ ] El workspace compila y el CI pasa (`fmt`, `clippy`, `test`, `deny`).
- [ ] S1, S2, S3, S4 y S5 tienen resultado escrito con evidencia (capturas, volcados, tablas).
- [ ] Ningún `[VALIDAR]` de `TECHNICAL_SPEC.md` queda sin resolver o sin plan.
- [ ] Decisión de toolkit (ADR-2) confirmada o cambiada.
- [ ] Producto registrado en el portal de Riot.

**Compuerta A (fin de Fase 0)**
| Resultado | Decisión |
|-----------|----------|
| S1 aprobado | Se continúa con modo reemplazo habilitado (FR-23). |
| S1 falla | Se continúa **solo con modo convivencia**; se reformula el mensaje del experimento (UX, no ahorro). |
| S5 muestra que la UI nativa no ahorra frente a CEF | Se detiene o se replantea antes de invertir más. |
| Riot indica que usar `kill-ux` o algún endpoint no es aceptable | Se retira de la lista blanca y se actualizan PRD y spec. |

Actualización 2026-11-28: S1 **aprobado con advertencia** (ver `RESEARCH_SPIKES.md`): modo reemplazo viable, pero la UI oficial puede reaparecer en el ReadyCheck. Las tareas 0.2–0.5 siguen pendientes de validación local.

---

## Fase 1 — Conexión al cliente

**Objetivo:** descubrir, autenticar y escuchar al cliente real desde una herramienta de línea de comandos.

| # | Tarea | Quién |
|---|-------|-------|
| 1.1 | `ligero-lcu::discovery` (lockfile, argumentos de proceso, ruta configurable). | AGENTE |
| 1.2 | Cliente HTTP con TLS (certificado raíz empotrado), timeouts, lista blanca y lista negra. | AGENTE |
| 1.3 | Cliente WebSocket con suscripción, filtrado por URI, latido y reconexión con retroceso. | AGENTE |
| 1.4 | Binario `lcu-probe` (en `ligero-app` o `examples/`) que imprime cambios de fase y eventos filtrados. | AGENTE |
| 1.5 | Redactor de secretos y logging con rotación. | AGENTE |
| 1.6 | Prueba manual contra el cliente real. | HUMANO |

**DoD Fase 1**
- [ ] Pruebas unitarias de lockfile, allowlist/denylist y redactor.
- [ ] `lcu-probe` imprime en vivo las transiciones `None → Lobby → … → ChampSelect` en un cliente real (evidencia: log sanitizado).
- [ ] Al cerrar y reabrir el cliente, `lcu-probe` se reconecta solo.
- [ ] Ninguna credencial aparece en logs (revisión manual de un log de 10 minutos).
- [ ] Ninguna petición de escritura fuera de la lista blanca es posible (test).

---

## Fase 2 — Dominio, Store y servidor simulado (paralelizable con Fase 1)

**Objetivo:** tener el núcleo y poder trabajar sin el juego.

| # | Tarea | Quién |
|---|-------|-------|
| 2.1 | Modelos de dominio y `AppState` (`TECHNICAL_SPEC.md` §4). | AGENTE |
| 2.2 | Reductores puros y validación de comandos por fase (§5.2). | AGENTE |
| 2.3 | Traits `ClientGateway` y `AssetProvider`. | AGENTE |
| 2.4 | DTO y mapeo DTO ↔ dominio con deserialización tolerante. | AGENTE |
| 2.5 | `ligero-mock` con los 5 escenarios (§12). | AGENTE |
| 2.6 | Captura y sanitización de fixtures reales. | HUMANO + AGENTE |
| 2.7 | Pruebas de contrato contra swagger y fixtures. | AGENTE |

**DoD Fase 2**
- [ ] Cobertura de reductores y comandos con pruebas, incluidos casos de fase inválida.
- [ ] `ligero-lcu` pasa los 5 escenarios del mock, incluido `client_restart` y `ws_drop`.
- [ ] Un campo desconocido o variante nueva **no** hace fallar el parseo (escenario `unknown_fields`).
- [ ] Fixtures sin datos personales (revisión manual).
- [ ] Resincronización tras reconexión verificada por test.

---

## Fase 3 — UI base y primera medición

**Objetivo:** ventana nativa con estado real y primera cifra de memoria.

| # | Tarea | Quién |
|---|-------|-------|
| 3.1 | Ventana principal con estado de conexión, tarjeta de invocador y fase actual. | AGENTE |
| 3.2 | `ligero-assets`: Data Dragon, caché por versión, caché LRU en RAM con tope. | AGENTE |
| 3.3 | Cadenas de interfaz centralizadas (español). Aviso legal visible. | AGENTE |
| 3.4 | `ligero-bench` v1 y primera medición **en reposo** (conectado, en `Lobby`). | AGENTE + HUMANO |

**DoD Fase 3**
- [ ] La app muestra nombre, nivel, icono y fase actual de un cliente real, en vivo.
- [ ] Aviso legal visible con el texto exacto de `PRD.md` §9.
- [ ] Tabla de memoria en reposo (Ligero vs UI oficial) con método y entorno documentados.
- [ ] Ventana lista en < 1 s (medido).
- [ ] Sin crecimiento de memoria tras 10 minutos en reposo (< 5 MB).

**Compuerta B (fin de Fase 3):** si Ligero en reposo no usa claramente menos memoria que la UI oficial de League (meta NFR-1), se detiene o se replantea el experimento antes de construir lobby y champ select.

---

## Fase 4 — Lobby y cola

| # | Tarea | Quién |
|---|-------|-------|
| 4.1 | Lista de colas y creación de lobby. | AGENTE |
| 4.2 | Vista de lobby con miembros y salir. | AGENTE |
| 4.3 | Iniciar y cancelar búsqueda con temporizador. | AGENTE |
| 4.4 | Ready check con aceptar y rechazar. | AGENTE |
| 4.5 | Preferencias de posición (P1). | AGENTE |
| 4.6 | Prueba manual completa contra bots. | HUMANO |

**DoD Fase 4**
- [ ] Desde Ligero: crear lobby contra bots → buscar → ready check → llegar a champ select, sin tocar la UI oficial (modo convivencia).
- [ ] Los comandos fuera de fase se rechazan sin llegar a la red (tests).
- [ ] Cancelar búsqueda y salir del lobby funcionan.
- [ ] Todos los endpoints usados están en la lista blanca y en el registro de Riot.
- [ ] Evidencia manual (capturas o video corto) adjunta.

---

## Fase 5 — Champ select

| # | Tarea | Quién |
|---|-------|-------|
| 5.1 | Render de sesión: equipos, bans, picks, temporizador, fases. | AGENTE |
| 5.2 | Hover, pick y ban mediante `actions/{id}`. | AGENTE |
| 5.3 | Selección de hechizos de invocador (`my-selection`). | AGENTE |
| 5.4 | Páginas de runas: listar y seleccionar existente (P1). | AGENTE |
| 5.5 | Skins poseídas (P2, solo si sobra tiempo). | AGENTE |
| 5.6 | Liberación de estado al salir de champ select. | AGENTE |
| 5.7 | Prueba manual de 5 ciclos consecutivos de champ select. | HUMANO |

**DoD Fase 5**
- [ ] Un pick y un ban completos desde Ligero, verificados contra el cliente real.
- [ ] 5 ciclos seguidos sin crecimiento de memoria > 10 MB (NFR-4), con medición en tabla.
- [ ] Reconexión a mitad de champ select recupera el estado correcto.
- [ ] Ninguna información mostrada excede lo que el cliente oficial muestra.

---

## Fase 6 — Cierre, modo reemplazo y benchmark final

| # | Tarea | Quién |
|---|-------|-------|
| 6.1 | Modo reemplazo (`suppress_official_ux`) usando el endpoint oficial; manejo de reaparición de la UI. Solo si S1 aprobó. | AGENTE + HUMANO |
| 6.2 | Reposo mínimo durante partida (`InProgress`) y regreso al finalizar (`EndOfGame`). | AGENTE |
| 6.3 | Benchmark final E1 y E2 con totales A y B y lista de funciones faltantes. | HUMANO + AGENTE |
| 6.4 | README, guía de reproducción del benchmark y de compilación. | AGENTE |
| 6.5 | Revisión de cumplimiento: lista blanca vs registro en Riot, aviso legal, nombre y arte propios. | ORQUESTADOR + HUMANO |
| 6.6 | Material para el video: guion, tablas y comparaciones honestas. | ORQUESTADOR |

**DoD Fase 6**
- [ ] Demo completa del criterio de éxito 1 de `PRD.md` §8, grabada.
- [ ] Informe de benchmark publicado con método, entorno, A y B, y limitaciones.
- [ ] Lista de endpoints usados idéntica a la registrada en Riot.
- [ ] `cargo deny check` limpio; licencias revisadas; licencia del proyecto elegida.
- [ ] Guía que permita a un tercero reproducir la compilación y la medición.

---

## Fase 7 — Chat y amigos (opcional)

Solo si las fases 0–6 terminaron y hay tiempo. Requiere validar los endpoints de chat en el puerto del Riot Client.

**DoD:** lista de amigos con presencia y envío/recepción de mensajes de texto, con nueva entrada en la lista blanca y actualización del registro en Riot.

---

## Riesgos que pueden mover el plan

| Riesgo (ver `PRD.md` §10) | Señal | Respuesta |
|---------------------------|-------|-----------|
| R1 API cambia | Tests de contrato fallan tras un parche | Volcar swagger nuevo, ajustar DTO, actualizar fixtures. |
| R2 S1 falla | Compuerta A | Solo convivencia. |
| R4 Riot objeta endpoint | Respuesta en el portal | Retirar de la lista blanca. |
| R5 UI no ahorra | Compuerta B | Replantear o detener. |

## Control de cambios

- Cada fase completada se marca aquí con fecha y enlace a la evidencia.
- Cambios de alcance requieren actualizar `PRD.md` y este plan en el mismo PR.
