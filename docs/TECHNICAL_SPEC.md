# TECHNICAL_SPEC.md — Ligero

> Versión 0.1 · 2026-11-12. Responde **cómo funcionan concretamente las piezas**.
> Todo lo marcado `[VALIDAR]` proviene de `RESEARCH_SPIKES.md` y debe confirmarse contra un cliente real o su swagger antes de darse por correcto.

## 1. Descubrimiento y autenticación (`ligero-lcu::discovery`)

**Objetivo:** obtener `{ port, password, protocol }` del backend de League (`LeagueClient.exe`).

Orden de intentos:

1. **Lockfile** del directorio de instalación: archivo `lockfile`. Formato `[VALIDAR]`: `nombre:pid:puerto:contraseña:protocolo`.
2. Si no existe o está obsoleto: localizar el proceso `LeagueClientUx.exe` y leer sus argumentos `--app-port`, `--remoting-auth-token`, `--install-directory`. **Esta vía deja de funcionar si la UI oficial está suprimida**, por eso es secundaria.
3. Directorio de instalación: configuración del usuario → argumento `--install-directory` → ruta por defecto `C:\Riot Games\League of Legends`.

Reglas:
- Validar que el `pid` del lockfile siga vivo; si no, tratar como obsoleto.
- Sondeo cada 1 s (primeros 30 s), luego 3 s, con tope. Sin credenciales válidas el estado es `Discovering`.
- Las credenciales viven solo en memoria (`secrecy::SecretString` o equivalente), nunca en logs ni en disco.
- **CONFIRMADO EN LOCAL (2026-11-28):** no existe endpoint de swagger; usar `GET /help` (`?format=Console`) para descubrir rutas. El puerto del lockfile cambia al reiniciar el cliente o cambiar de cuenta: releer el lockfile en cada reconexión. Los errores de negocio llegan como HTTP 500/404 con cuerpo `{"errorCode":"RPC_ERROR","message":"<CÓDIGO>"}`; mapear por el campo `message`.

**Autenticación:** HTTP Basic con usuario `riot` y la contraseña obtenida. Se envía en HTTP y en el handshake del WebSocket.

## 2. Cliente HTTP (`ligero-lcu::http`)

- Base: `https://127.0.0.1:{port}`. **Solo loopback**; rechazar cualquier otro host.
- TLS: `rustls`. Cargar el certificado raíz de Riot (`riotgames.pem`, publicado en el portal de desarrolladores) como ancla de confianza **empotrada en el binario**. No desactivar la verificación globalmente. Si la validación con el certificado falla, existe el flag de configuración `allow_insecure_loopback` (por defecto `false`) que solo aplica a `127.0.0.1`.
- Timeouts: conexión 2 s, petición 5 s.
- Reintentos: solo para `GET` idempotentes, máximo 2, con retroceso corto. **Nunca** reintentar `POST`, `PATCH`, `PUT` ni `DELETE` automáticamente.
- Todas las peticiones de escritura pasan por la lista blanca (§6).

## 3. Cliente WebSocket (`ligero-lcu::ws`)

- URL: `wss://127.0.0.1:{port}`, con cabecera `Authorization: Basic …`.
- Suscripción `[VALIDAR]`: tras conectar, enviar `[5, "OnJsonApiEvent"]`. Los eventos llegan como `[8, "OnJsonApiEvent", { "eventType": "...", "uri": "...", "data": ... }]`.
- Filtrado **en cliente** por prefijo de URI. Prefijos de interés:
  - `/lol-gameflow/v1/gameflow-phase`
  - `/lol-gameflow/v1/session`
  - `/lol-lobby/v2/lobby`
  - `/lol-matchmaking/v1/ready-check`
  - `/lol-champ-select/v1/session`
  - `/lol-perks/v1/pages`
- Mensajes que no coincidan se descartan **antes** de deserializar el `data` (ahorra memoria y CPU).
- Canal hacia el `Store`: acotado (capacidad 256). Si se llena, se descartan eventos intermedios de la misma URI conservando el último, y se registra una métrica.
- Latido: si no llega nada en 60 s, enviar ping; sin pong en 10 s, reconectar.

## 4. Modelos de datos

### 4.1 Reglas generales de modelado
- Los DTO de transporte (`ligero-lcu::dto`) están separados de los modelos de dominio (`ligero-core::domain`). La conversión vive en `ligero-lcu::mapping`.
- Deserialización tolerante: `#[serde(default)]`, campos opcionales por defecto, **ignorar campos desconocidos**.
- Enumeraciones con variante `Unknown(String)` para valores no previstos.
- Ningún `unwrap` sobre datos del cliente.

### 4.2 Dominio (resumen)

```rust
pub enum GameflowPhase {
    None, Lobby, Matchmaking, ReadyCheck, ChampSelect, GameStart,
    InProgress, Reconnect, WaitingForStats, PreEndOfGame, EndOfGame,
    FailedToLaunch, TerminatedInError, CheckedIntoTournament,
    Unknown(String),
}

pub struct Summoner { pub riot_id: RiotId, pub level: u32, pub profile_icon_id: u32 }
pub struct RiotId { pub game_name: String, pub tag_line: String }

pub struct Queue { pub id: u32, pub name: String, pub is_available: bool, pub category: QueueCategory }

pub struct Lobby { pub queue_id: u32, pub members: Vec<LobbyMember>, pub can_start: bool, pub is_leader: bool }

pub enum SearchState { Idle, Searching { elapsed_s: u32, estimated_s: Option<u32> }, Found }

pub struct ReadyCheck { pub state: ReadyCheckState, pub player_response: PlayerResponse, pub timer_s: f32 }

pub struct ChampSelect {
    pub local_cell_id: i32,
    pub phase: ChampSelectPhase,        // Planning, Banning, Picking, Finalization...
    pub my_team: Vec<ChampSelectPlayer>,
    pub their_team: Vec<ChampSelectPlayer>,
    pub bans: Bans,
    pub actions: Vec<Vec<ChampSelectAction>>,
    pub timer: ChampSelectTimer,
}
```

Los campos exactos se derivan del swagger real (`GET /swagger/v2/swagger.json` `[VALIDAR]` o el volcado de `lcu-schema`) y se versionan como fixtures (§12).

### 4.3 Estado global (`Store`)

```rust
pub struct AppState {
    pub connection: ConnectionState,
    pub summoner: Option<Summoner>,
    pub phase: GameflowPhase,
    pub queues: Vec<Queue>,
    pub lobby: Option<Lobby>,
    pub search: SearchState,
    pub ready_check: Option<ReadyCheck>,
    pub champ_select: Option<ChampSelect>,
    pub last_error: Option<UserFacingError>,
}
```

Los reductores son **funciones puras**: `fn reduce(state: &AppState, event: DomainEvent) -> AppState`. Esto permite pruebas deterministas sin red.

## 5. Máquinas de estado

### 5.1 Conexión
```
Disconnected → Discovering → Connecting → Connected(Syncing) → Connected(Live)
      ▲              │             │               │                │
      └──────────────┴─────────────┴───────────────┴────────────────┘  (cualquier falla)
```
- `Syncing`: tras conectar se consultan gameflow, summoner, lobby y champ select para poblar el `Store` y **después** se activan los eventos.
- Reconexión con retroceso exponencial: 500 ms, 1 s, 2 s, 4 s, tope 5 s, con jitter ±20 %.

### 5.2 Validación de comandos por fase

| Comando | Fase requerida |
|---------|----------------|
| `CreateLobby` | `None` o `Lobby` |
| `StartSearch` | `Lobby` y `lobby.can_start` y es líder |
| `CancelSearch` | `Matchmaking` |
| `AcceptReadyCheck` / `DeclineReadyCheck` | `ReadyCheck` |
| `HoverChampion` / `LockAction` / `SetSpells` | `ChampSelect` |
| `LeaveLobby` | `Lobby` o `Matchmaking` |

Un comando fuera de fase se rechaza en `ligero-core` con `CommandError::InvalidPhase` **sin** llegar a la red.

### 5.3 Búsqueda y penalización (CONFIRMADO EN LOCAL 2026-11-28)

`GET /lol-lobby/v2/lobby/matchmaking/search-state` devuelve:

```json
{
  "errors": [],
  "lowPriorityData": {
    "bustedLeaverAccessToken": "...",
    "penalizedSummonerIds": [],
    "penaltyTime": 0,
    "penaltyTimeRemaining": 0,
    "reason": "LEAVER_BUSTED"
  },
  "searchState": "Searching"
}
```

`searchState` es `Searching` o `Found`. La UI debe mostrar la penalización (`reason`, `penaltyTimeRemaining`) cuando corresponda.

## 6. Comandos y lista blanca de endpoints (`ligero-lcu::allowlist`)

Toda petición que no sea `GET` debe coincidir con una entrada de la lista blanca. Cualquier otra se rechaza con `LcuError::NotAllowed` y se registra.

```
POST   /lol-lobby/v2/lobby
DELETE /lol-lobby/v2/lobby
POST   /lol-lobby/v2/lobby/matchmaking/search
DELETE /lol-lobby/v2/lobby/matchmaking/search          [VALIDAR]
GET    /lol-lobby/v2/lobby/matchmaking/search-state   (confirmado 2026-11-28)
PUT    /lol-lobby/v2/lobby/members/localMember/position-preferences   [VALIDAR método]
POST   /lol-matchmaking/v1/ready-check/accept
POST   /lol-matchmaking/v1/ready-check/decline
PATCH  /lol-champ-select/v1/session/actions/{id}
PATCH  /lol-champ-select/v1/session/my-selection
POST   /riotclient/kill-ux                              (solo en modo reemplazo)
```

**Lista negra permanente** (rechazada aun si alguien la añade a la lista blanca por error): rutas que empiecen con `/lol-store`, `/lol-purchase`, `/lol-loot`, `/lol-inventory` (escritura), `/lol-login`, `/rso-auth`, y cualquier ruta relacionada con pagos, regalos o autenticación.

**Colas (CONFIRMADO EN LOCAL 2026-11-28):** las colas 830/840/850 aparecen con `isEnabled=false` y estado `PlatformDisabled`; la cola 4320 está disponible. La UI debe mostrar solo colas habilitadas y disponibles.

Esta lista es también el **inventario que se declara a Riot** en el registro del producto. Cada cambio a ella requiere actualizar el registro.

## 7. Assets y Data Dragon (`ligero-assets`)

- Versión vigente: `GET https://ddragon.leagueoflegends.com/api/versions.json` (primer elemento). La versión usada en el cliente de cada región puede diferir (`/realms/{region}.json`); usar la del jugador cuando se conozca.
- Datos: `.../cdn/{v}/data/{locale}/champion.json`, `summoner.json`, `item.json` (solo si hace falta).
- Imágenes: icono de campeón `.../cdn/{v}/img/champion/{Id}.png`, hechizos `.../img/spell/{Id}.png`, iconos de perfil `.../img/profileicon/{n}.png`. Arte de campeón (`splash`/`loading`) solo bajo demanda.
- Idioma: el del cliente de League si está disponible, si no `en_US`.
- **Caché en disco:** `%LOCALAPPDATA%\ligero\cache\{version}\…`. Se purgan versiones antiguas, conservando las dos últimas.
- **Presupuesto de memoria de imágenes:** decodificar solo lo visible; caché LRU en RAM con tope de **32 MB**; el tope es configurable y se mide en el benchmark.
- Solo se descargan archivos de `ddragon.leagueoflegends.com`. Cualquier otro host se rechaza.

## 8. Configuración (`ligero-platform::config`)

Archivo: `%APPDATA%\ligero\config.toml`. Se crea con valores por defecto si no existe.

```toml
[client]
install_dir = ""                  # vacío = autodetectar
allow_insecure_loopback = false

[mode]
suppress_official_ux = false      # modo reemplazo; requiere spike S1 aprobado

[assets]
locale = "auto"
image_cache_mb = 32

[logging]
level = "info"                    # error | warn | info | debug | trace
```

- Validación al cargar; valores inválidos → error claro y uso del valor por defecto.
- Sin secretos en este archivo.

## 9. Manejo de errores

- Bibliotecas (`ligero-*`): `thiserror` con enums por crate (`LcuError`, `AssetError`, `ConfigError`, `CommandError`).
- Binario (`ligero-app`): `anyhow` solo en `main` y arranque.
- Prohibido `unwrap`/`expect` en código de producción salvo invariantes demostradas con comentario.
- Cada error que llegue a la UI se convierte en `UserFacingError { code, title, hint }` con mensaje en lenguaje claro (español por defecto). Los detalles técnicos van al log.

Ejemplos de códigos: `E-CLIENT-NOT-RUNNING`, `E-AUTH-FAILED`, `E-ENDPOINT-UNAVAILABLE`, `E-INVALID-PHASE`, `E-ASSETS-OFFLINE`.

**CONFIRMADO EN LOCAL (2026-11-28):** los errores de negocio llegan como HTTP 500/404 con cuerpo `{"errorCode":"RPC_ERROR","message":"<CÓDIGO>"}`. Mapear por el campo `message`.

## 10. Logging

- `tracing` + `tracing-subscriber`, archivo con rotación diaria en `%LOCALAPPDATA%\ligero\logs`, conservando 7 días.
- **Redacción obligatoria:** contraseñas, tokens y cabeceras `Authorization` nunca se registran. El tipo secreto implementa `Debug` enmascarado.
- Nivel `info` por defecto; `trace` puede incluir cuerpos de petición pero siempre pasando por el redactor.

## 11. Persistencia

Sin base de datos (ADR-4). Se persisten únicamente: `config.toml`, caché de Data Dragon y logs.

## 12. Servidor simulado y fixtures (`ligero-mock`)

- Servidor `axum` que emula los endpoints de §3 y §6 más un WebSocket que reproduce **escenarios** (archivos de guion).
- Escenarios mínimos:
  1. `happy_path_bots`: `None → Lobby → Matchmaking → ReadyCheck → ChampSelect → GameStart → InProgress`.
  2. `client_restart`: caída y regreso con otro puerto.
  3. `ws_drop`: caída del WebSocket a mitad de champ select.
  4. `unknown_fields`: respuestas con campos y variantes nuevas.
  5. `endpoint_404`: un endpoint desaparece.
- Los fixtures se capturan de un cliente real y se **sanitizan** (sin nombres, PUUID ni tokens) antes de guardarse en `fixtures/`. Cada archivo lleva la versión de parche de origen.

## 13. Estrategia de pruebas

| Nivel | Qué | Herramienta |
|-------|-----|-------------|
| Unitarias | Reductores, validación de comandos, parsers, lista blanca, redactor de secretos. | `cargo test` |
| De contrato | Deserializar fixtures reales y comparar contra el swagger vigente; fallan si un campo requerido desaparece. | `cargo test` con fixtures |
| Integración | `ligero-lcu` contra `ligero-mock` (HTTP y WS, reconexión). | `cargo test` + mock |
| De UI | Estado → propiedades de vista; sin captura de pantalla en CI. | pruebas de view-model |
| Manuales (humano) | Flujo completo contra el cliente real. Se documentan en `IMPLEMENTATION_PLAN.md` con pasos y evidencia. | checklist |

Las pruebas **no** requieren League instalado.

## 14. Herramienta de benchmark (`ligero-bench`)

- Entrada: nombres de procesos, escenario, duración, intervalo.
- Salida: CSV por muestra y un resumen en Markdown (mediana, máximo, por proceso y totales A y B).
- Métrica: Private Working Set (mediante `sysinfo` u otra fuente de Windows).
- Detalles de escenarios y reglas de honestidad: `RESEARCH_SPIKES.md` S4.
- Debe poder medir procesos que no controla, **solo leyendo** contadores públicos.

## 15. Construcción, CI y empaquetado

- Rust estable (versión fijada en `rust-toolchain.toml`), edición 2021 o superior.
- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --workspace` corren en CI en un job `build` con runner `windows-latest`. `cargo deny check` corre en un job `deny` separado con runner `ubuntu-latest`, usando `EmbarkStudios/cargo-deny-action@v2.1.4` (container action, solo Linux). La versión `v2.1.4` es la de la acción; la herramienta `cargo-deny` que incluye es la 0.22.1. `rust-toolchain.toml` fija la versión 1.100.1.
- Perfil `release`: `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.
- Artefacto: `ligero.exe` único. Cero dependencias de runtime externas.
- Versionado semántico; `CHANGELOG.md` mantenido.

## 16. Seguridad y cumplimiento

- Solo `127.0.0.1` y `ddragon.leagueoflegends.com`.
- Sin telemetría, sin cuentas, sin almacenamiento de credenciales.
- No lectura de memoria de otros procesos, no inyección, no modificación de archivos del cliente.
- Aviso legal visible en la pantalla "Acerca de" y en la ventana principal (texto exacto en `PRD.md` §9).
- Registro del producto en el portal de desarrolladores antes de cualquier publicación.
- Las cadenas de interfaz y el arte son propios o de Data Dragon. Nada se copia del cliente oficial.

## 17. Dependencias previstas

Las versiones se **fijan al implementar**, tras comprobar en crates.io que están mantenidas, con licencia compatible y sin avisos de seguridad.

| Área | Candidata | Nota |
|------|-----------|------|
| Runtime async | `tokio` | multihilo, pocos hilos |
| HTTP | `reqwest` con `rustls` | sin OpenSSL |
| WebSocket | `tokio-tungstenite` con `rustls` | |
| Serialización | `serde`, `serde_json`, `toml` | |
| Errores | `thiserror`, `anyhow` | |
| Logs | `tracing`, `tracing-subscriber`, `tracing-appender` | |
| Secretos | `secrecy` | |
| Rutas | `directories` | |
| UI | `slint` | **Verificar la licencia vigente** (GPLv3, licencia gratuita con atribución o comercial) antes de elegir la licencia del proyecto. |
| Procesos / medición | `sysinfo` | solo lectura |
| Servidor simulado | `axum` | solo en `ligero-mock` |
| Imágenes | `image` (solo decodificadores necesarios) | minimizar features |
| Auditoría | `cargo-deny` | |

Regla: cada dependencia nueva requiere justificación en el PR (qué problema resuelve, tamaño, mantenimiento, alternativas).

## 18. Puntos pendientes de validación

1. Formato real del lockfile y ubicación (S1).
2. Existencia y ruta del swagger de League (S3).
3. Formato exacto del suscriptor WebSocket (S3).
4. Método y ruta exactos para cancelar la búsqueda y para preferencias de posición (S3).
5. Si la UI oficial reaparece tras `kill-ux` (S1).
6. Comportamiento sin la UI del Riot Client (S2).
7. Memoria de ventana vacía en Windows: Slint vs GPUI (S5).
