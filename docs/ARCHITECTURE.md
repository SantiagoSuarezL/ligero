# ARCHITECTURE.md — Ligero

> Versión 0.1 · 2026-11-12. Responde **cómo está organizado el sistema**. Los detalles de cada pieza están en `TECHNICAL_SPEC.md`.

## 1. Principios de diseño

1. **La UI es reemplazable y tonta.** No contiene lógica de negocio ni habla con la red.
2. **El dominio no conoce la red ni la UI.** Depende solo de traits que define él mismo.
3. **Una sola fuente de verdad:** un `Store` con el estado del cliente, alimentado por eventos del WebSocket.
4. **Todo lo que toca el cliente oficial pasa por una frontera única** (`ligero-lcu`) con lista blanca de endpoints.
5. **Memoria es el producto.** Cada decisión se evalúa contra su costo de memoria y CPU.
6. **Desarrollo sin el juego:** todo debe poder ejecutarse contra un servidor simulado.

## 2. Topología de procesos

```
 ┌────────────── Procesos oficiales de Riot ──────────────┐
 │  RiotClientServices ──(API local, puerto A)             │
 │      ├─ RiotClientUx (CEF)        ← fuera de nuestro control (S2)
 │  LeagueClient       ──(API local, puerto B, lockfile)   │
 │      └─ LeagueClientUx (CEF)      ← suprimible (S1, modo reemplazo)
 └──────────────────────────▲──────────────────────────────┘
                            │ HTTPS + WebSocket, 127.0.0.1
                    ┌───────┴────────┐
                    │  ligero.exe    │   (un solo proceso)
                    └────────────────┘
```

- Ligero nunca reemplaza los backends; solo reemplaza la UI de League.
- Ligero consume el puerto B (League). El puerto A (Riot Client) se usa solo en la fase 2 (chat y amigos).

## 3. Capas

```
┌──────────────────────────────────────────┐
│ Presentación   ligero-ui   (Slint)       │  vistas, view-models, navegación
├──────────────────────────────────────────┤
│ Aplicación     ligero-core               │  Store, reductores, comandos, casos de uso
│ Dominio        ligero-core::domain       │  modelos, fases, reglas
├──────────────────────────────────────────┤
│ Infraestructura                          │
│   ligero-lcu     conexión al cliente     │
│   ligero-assets  Data Dragon y caché     │
│   ligero-platform procesos, rutas, config│
└──────────────────────────────────────────┘
 Ensamblado:  ligero-app (binario)
 Soporte:     ligero-mock (servidor LCU simulado), ligero-bench (medición)
```

**Regla de dependencias:** las flechas apuntan hacia adentro.
`ligero-ui → ligero-core`; `ligero-lcu → ligero-core`; `ligero-assets → ligero-core`; `ligero-platform → ligero-core`.
`ligero-core` **no depende de ninguna otra crate del workspace**. Solo `ligero-app` conoce a todos y los conecta.

## 4. Módulos y responsabilidades

| Crate | Responsabilidad | Prohibido |
|-------|-----------------|-----------|
| `ligero-core` | Modelos de dominio, `Store`, reductores de eventos, comandos (intenciones del usuario), traits `ClientGateway` y `AssetProvider`. | I/O, red, UI, `tokio::spawn` directo. |
| `ligero-lcu` | Descubrimiento de credenciales, cliente HTTP, cliente WebSocket, modelos de transporte (DTO), traducción DTO ↔ dominio, lista blanca de endpoints, reconexión. Implementa `ClientGateway`. | Lógica de negocio, dependencia de la UI. |
| `ligero-assets` | Cliente de Data Dragon, caché en disco por versión, decodificación bajo demanda. Implementa `AssetProvider`. | Descargar assets que no sean de Data Dragon. |
| `ligero-platform` | Rutas del sistema, lectura/escritura de configuración, localización del directorio de instalación, gestión del proceso de la UI oficial (solo vía endpoint oficial). | Terminar procesos con APIs del sistema operativo salvo el proceso propio. |
| `ligero-ui` | Vistas Slint, view-models, conversión de estado a propiedades de UI, eventos de usuario → comandos. | Llamadas de red, lógica de dominio. |
| `ligero-app` | `main`, inicialización de logging, runtime, cableado de dependencias, ciclo de vida. | Lógica reutilizable (debe vivir en una crate). |
| `ligero-mock` | Servidor local que simula la API de League (REST y WebSocket) con escenarios reproducibles. | Usarse en producción. |
| `ligero-bench` | Muestreo de memoria y CPU del árbol de procesos y generación de reportes. | Modificar procesos medidos. |

## 5. Flujo de datos

```
 Cliente League ──WS evento──▶ ligero-lcu ──DTO→dominio──▶ ligero-core::Store
                                                              │ (notifica cambio)
                                                              ▼
                                                        ligero-ui (vista)
 Usuario ──clic──▶ ligero-ui ──Comando──▶ ligero-core ──ClientGateway──▶ ligero-lcu ──HTTP──▶ Cliente
```

- Los eventos entran por **un canal acotado** (bounded) hacia el `Store`. Nunca hay estado duplicado en la UI.
- Los comandos son valores (`enum Command`) validados en `ligero-core` contra el estado actual antes de llegar a la red (ejemplo: no se puede aceptar un ready check si la fase no es `ReadyCheck`).
- Tras reconectar, el `Store` se **resincroniza** consultando el estado actual (gameflow, lobby, champ select) antes de volver a confiar en eventos.

## 6. Modelo de concurrencia

- Un runtime **tokio** multihilo con pocos hilos (configurable; por defecto 2).
- La UI corre en su propio hilo (bucle de eventos de Slint). La comunicación con el runtime es por canales; las actualizaciones de UI se despachan con el mecanismo del toolkit para el hilo de UI.
- Prohibido bloquear dentro de tareas async. Operaciones bloqueantes (disco, decodificación de imágenes) van a `spawn_blocking`.

## 7. Dominios de falla

| Falla | Comportamiento esperado |
|-------|-------------------------|
| Cliente no está ejecutándose | Estado `Disconnected`; sondeo con retroceso exponencial; mensaje claro. |
| Cliente se reinicia (cambia el puerto) | Se descartan credenciales, se vuelve a descubrir y se resincroniza. |
| WebSocket se cae | Reconexión con retroceso; resincronización completa. |
| Endpoint cambió o devuelve 404 | Error tipado `EndpointUnavailable`; la función se desactiva sin tumbar la app. |
| Campo desconocido o variante nueva | Se ignora o se mapea a `Unknown(String)`; se registra una advertencia una sola vez. |
| Data Dragon no disponible | Usar caché; si no hay, mostrar marcadores de posición. |
| UI oficial reaparece tras `kill-ux` | Se registra; en modo reemplazo se permite un único reintento y luego se degrada a convivencia. |
| UI oficial reaparece en el ReadyCheck (modo reemplazo) | **CONFIRMADO EN LOCAL 2026-11-28:** puede reaparecer al encontrarse partida. Registrar y degradar a convivencia si se repite. |

## 8. Decisiones de arquitectura (ADR resumidos)

| ID | Decisión | Estado | Motivo |
|----|----------|--------|--------|
| ADR-1 | Workspace Cargo multi-crate con dominio aislado. | Aprobada | Pruebas sin red, fronteras claras para un agente. |
| ADR-2 | UI con **Slint** (no GPUI, no web). | Aprobada, sujeta a S5 | Versión estable, documentación, bajo riesgo para desarrollo asistido. Alternativa: GPUI (la usa Discord, pero es más joven). |
| ADR-3 | Capa propia sobre HTTP/WS en vez de depender de `league-link`. | Aprobada | La crate es inmadura (0.1.0); control sobre lista blanca y modelos tolerantes. Se usa como referencia. |
| ADR-4 | Sin base de datos. Configuración TOML y caché de archivos. | Aprobada | El estado vive en el cliente de Riot; no hay datos propios que persistir. |
| ADR-5 | Lista blanca de endpoints en código para toda escritura. | Aprobada | Cumplimiento de política y protección frente a errores del agente. |
| ADR-6 | No manejar credenciales ni login. | Aprobada | Seguridad y política. |
| ADR-7 | Windows primero. | Aprobada | El cliente de Riot se usa mayoritariamente en Windows; reduce superficie. |

Toda decisión nueva se agrega aquí con el mismo formato y motivo.

## 9. Extensiones previstas (no implementar en v1)

- Soporte de chat y amigos mediante el puerto del Riot Client (`ligero-lcu` expondrá un segundo `ClientGateway`).
- Otros sistemas operativos tras abstraer `ligero-platform`.
- Temas visuales intercambiables (siempre distintos del estilo oficial).
