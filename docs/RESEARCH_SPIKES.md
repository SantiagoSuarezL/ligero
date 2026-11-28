# RESEARCH_SPIKES.md — Resultados de investigación previa

> Proyecto: **Ligero** · Fecha: 2026-11-12 · Estado: investigación documental (sin ejecución local)
>
> Este documento responde las preguntas que condicionan la arquitectura. Está basado en fuentes públicas.
> Nada aquí fue probado contra un cliente real: lo que dice "VALIDAR LOCALMENTE" **debe** ejecutarse en un PC con League instalado
> antes de dar por cerrada la fase correspondiente (ver `IMPLEMENTATION_PLAN.md`, Fase 0).

## Niveles de confianza

- **[OFICIAL]** documentación publicada por Riot.
- **[COMUNIDAD]** proyectos o referencias de la comunidad, útiles pero no garantizadas.
- **[ANECDÓTICO]** reporte aislado; solo orienta.
- **[HIPÓTESIS]** inferencia nuestra; requiere prueba.

## Resumen ejecutivo

| # | Pregunta | Respuesta | Confianza | Acción |
|---|----------|-----------|-----------|--------|
| S1 | ¿Sobrevive el backend de League si se cierra su UI? | Sí (aprobado con advertencia) | Alta (validado localmente 2026-11-28) | Validado |
| S2 | ¿Se puede cerrar la UI del Riot Client tras el login? | No confirmado | Baja | Validar; no bloquea el proyecto |
| S3 | ¿Qué endpoints cubren lobby, cola y champ select? | Identificados (ver tabla) | Media | Validar contra swagger real |
| S4 | ¿Cuál es la memoria base del cliente oficial? | No hay cifra pública reciente | — | Medir localmente (protocolo abajo) |
| S5 | ¿Cuánta memoria consume una ventana vacía en Windows con Slint vs GPUI? | Pendiente | — | Medir (añadido por el orquestador) |

---

## Contexto de arquitectura del cliente oficial

Hay **dos aplicaciones** con backend y UI separados:

| Aplicación | Backend | UI (Chromium/CEF) |
|-----------|---------|-------------------|
| Riot Client | `RiotClientServices.exe` | `RiotClientUx.exe` (+ `RiotClientUxRender.exe`) |
| League Client | `LeagueClient.exe` | `LeagueClientUx.exe` (+ `LeagueClientUxRender.exe`) |

- Cada backend expone una API local HTTPS (REST + WebSocket) con certificado autofirmado. [OFICIAL]
- La UI es un cliente de esa API. Riot lo describe como una arquitectura cliente-servidor dentro del mismo equipo, con front-end CEF. [OFICIAL — blog de ingeniería de Riot]
- Se lanza League con `RiotClientServices.exe --launch-product=league_of_legends --launch-patchline=live`. Abrir `LeagueClient.exe` directamente termina abriendo el Riot Client. [COMUNIDAD]
- Algunos endpoints viven en el puerto del Riot Client y no en el de League (p. ej. chat: `/chat/v5/participants`, `/chat/v1/suspend`). [COMUNIDAD]

---

## S1 — ¿Sobrevive el backend de League sin su UI?

**Respuesta:** probablemente sí. El diseño lo sugiere con fuerza, pero falta la prueba directa.

**Evidencia**
1. La documentación comunitaria de la API (lcu.vivide.re) lista `POST /riotclient/kill-ux` y `POST /riotclient/kill-and-restart-ux`, esta última descrita como usada solo cuando la UI se cae. Eso implica que el backend está diseñado para sobrevivir a su UI. [COMUNIDAD]
2. Los logs de `LeagueClient.exe` muestran una fase "Launch Ux Process": el backend **lanza** la UI como proceso hijo. [COMUNIDAD]
3. Riot explicó en su blog de ingeniería que, al minimizar el cliente, pueden matar la UI CEF y dejar solo la base. [OFICIAL]
4. Una herramienta de la comunidad mata `LeagueClientUxRender.exe` y reporta que el cliente se reinicia sin salir de lobby ni de champ select. [COMUNIDAD — mata solo el renderer, evidencia parcial]
5. Una guía de Steam Remote Play (2022) mata procesos hijos de `LeagueClient.exe` y juega. [ANECDÓTICO]

**Puntos delicados**
- Muchas herramientas obtienen puerto y token desde los argumentos de línea de comandos de `LeagueClientUx` (`--app-port`, `--remoting-auth-token`, `--install-directory`). Si la UI muere, **esa fuente desaparece**. Debemos usar el `lockfile` del backend como fuente primaria (ver `TECHNICAL_SPEC.md` §1). [HIPÓTESIS: formato `nombre:pid:puerto:contraseña:protocolo`]
- Se desconoce si el backend relanza la UI automáticamente tras `kill-ux`.
- Preferir el endpoint oficial `kill-ux` antes que terminar procesos con el sistema operativo. Riot pide que declaremos los endpoints que usamos, y esto debe declararse. Ver riesgo R4.

**VALIDAR LOCALMENTE (criterio de aprobación)**
1. Iniciar League con el comando de arriba y esperar el login manual.
2. Leer el lockfile del directorio de instalación y consultar `GET /lol-gameflow/v1/gameflow-phase` → debe responder.
3. `POST /riotclient/kill-ux` → los procesos `LeagueClientUx*` desaparecen.
4. Repetir la consulta del paso 2 → **debe seguir respondiendo**.
5. Crear un lobby de partida contra bots (buscar la cola con `GET /lol-game-queues/v1/queues`), iniciar búsqueda, aceptar ready check por API y llegar a champ select. Verificar que llegan eventos WebSocket.
6. Registrar si la UI reaparece sola.

Recomendación de seguridad: usar una cuenta secundaria y colas contra bots.

**Si falla:** el modo "reemplazo total" se descarta y Ligero opera en modo **convivencia** (UI oficial abierta, nuestra UI como segunda ventana). El ahorro de memoria desaparece y el proyecto pasa a ser una demostración de UX.

**Resultados confirmados en local (CONFIRMADO EN LOCAL, 2026-11-28, Windows 11 Home build 10.0.26300):**

- S1a: `POST /riotclient/kill-ux` → 204 y `POST /riotclient/launch-ux` → 204, repetidos. El backend sigue respondiendo sin UI. (UNVERIFIED: si el backend relanza la UI automáticamente; observación del usuario: la UI oficial se reabrió sola al encontrarse partida en el primer ReadyCheck.)
- S1b: lobby creado por API con cola 4320 (`POST /lol-lobby/v2/lobby` con `{"queueId":4320}` → 200). `kill-ux` no destruyó el lobby. `POST /lol-lobby/v2/lobby/matchmaking/search` → 204 sin UI. La fase pasó `Matchmaking` → `ReadyCheck` → `ChampSelect` (405 s, incluida una penalización LEAVER_BUSTED de 300 s). `POST /lol-matchmaking/v1/ready-check/accept` → 204. `DELETE /lol-lobby/v2/lobby` → 204.
- NO MEDIDO: la UI oficial se reabrió sola al encontrarse partida. Pendiente de medir contando procesos de UI en cada muestra. En el primer ReadyCheck la fase volvió a `Matchmaking` antes de `ChampSelect` (causa desconocida).
- `search-state`: `GET /lol-lobby/v2/lobby/matchmaking/search-state` devuelve `{errors, lowPriorityData{bustedLeaverAccessToken, penalizedSummonerIds[], penaltyTime, penaltyTimeRemaining, reason}, searchState: Searching|Found}`. La UI debe mostrar la penalización.
- Colas 830/840/850: `isEnabled=false`, `PlatformDisabled`; 4320 disponible. Mostrar solo colas habilitadas y `Available`.
- Esquema: no hay swagger; se usa `GET /help` (`?format=Console`). El puerto del lockfile cambia al reiniciar o cambiar de cuenta: releer. Errores de negocio llegan como HTTP 500/404 con `{"errorCode":"RPC_ERROR","message":"<CÓDIGO>"}`: mapear por `message`.

**Veredicto:** S1 **APROBADO CON ADVERTENCIA** (modo reemplazo viable, pero la UI oficial puede reaparecer en el ReadyCheck).

---

## S2 — ¿Se puede cerrar la UI del Riot Client tras el login?

**Respuesta:** no hay evidencia pública. Solo se confirma que existen procesos separados `RiotClientServices`, `RiotClientUx` y `RiotClientUxRender`, y que las guías de solución de problemas los terminan en conjunto (caso de cliente atascado, no de uso normal).

**Impacto:** bajo para la comparación. La UI del Riot Client estará presente en **ambos** escenarios (oficial y Ligero), así que se excluye de la métrica principal. Solo limita el ahorro total del sistema.

**VALIDAR LOCALMENTE**
1. Con League en ejecución y el backend respondiendo, terminar `RiotClientUx.exe` (probar primero el endpoint oficial si existe en el swagger del Riot Client).
2. Comprobar: ¿sigue respondiendo la API de League? ¿Funciona el chat? ¿Se puede lanzar la partida?
3. Anotar si el proceso reaparece.

**Resultados preliminares (PRELIMINAR, 2026-11-28, Windows 11 Home build 10.0.26300, 15,6 GB RAM, RTX 5060 + Intel UHD):** con League abierto, `RiotClientUx` no estaba corriendo; faltan condiciones de inicio para reproducir el escenario. Pendiente de reintentar.

**Login:** Ligero **no maneja credenciales**. El usuario inicia sesión en el Riot Client oficial. (Existe un endpoint de autenticación en el Riot Client que la comunidad usa en scripts, pero está fuera de alcance por seguridad y política.)

---

## S3 — Endpoints para lobby, cola y champ select

Fuentes: documentación comunitaria de la API, paquetes que envuelven la API, y notas de migración de proyectos que siguen los parches actuales. Los endpoints **cambian entre parches** (ejemplo documentado: `/lol-queue/v1/queues` fue reemplazado por `/lol-game-queues/v1/queues`). La fuente de verdad es el swagger del cliente en ejecución.

### Conexión
- API local HTTPS en `127.0.0.1`, puerto aleatorio; autenticación HTTP Basic con usuario `riot` y la contraseña del lockfile. [OFICIAL/COMUNIDAD]
- Certificado autofirmado de Riot; Riot publica el certificado raíz (`riotgames.pem`) en el portal de desarrolladores. [OFICIAL]
- Esquema: `GET /swagger/v2/swagger.json` (documentado para la API del Riot Client; **validar** que exista igual para League).

### Endpoints

| Área | Método y ruta | Nota |
|------|---------------|------|
| Gameflow | `GET /lol-gameflow/v1/gameflow-phase` | Fase actual (cadena) |
| Gameflow | `GET /lol-gameflow/v1/session` | Detalle de sesión |
| Invocador | `GET /lol-summoner/v1/current-summoner` | Perfil local |
| Colas | `GET /lol-game-queues/v1/queues` | Reemplaza a `/lol-queue/v1/queues` |
| Lobby | `POST /lol-lobby/v2/lobby` con `{"queueId": N}` | Crear lobby |
| Lobby | `GET /lol-lobby/v2/lobby` | Estado del lobby |
| Lobby | `DELETE /lol-lobby/v2/lobby` | Salir |
| Lobby | `PUT /lol-lobby/v2/lobby/members/localMember/position-preferences` | Posiciones (validar método) |
| Cola | `POST /lol-lobby/v2/lobby/matchmaking/search` | Iniciar búsqueda |
| Cola | `DELETE /lol-lobby/v2/lobby/matchmaking/search` | Cancelar (validar) |
| Ready check | `POST /lol-matchmaking/v1/ready-check/accept` | |
| Ready check | `POST /lol-matchmaking/v1/ready-check/decline` | |
| Champ select | `GET /lol-champ-select/v1/session` | Sesión; usa `myTeam[]` y `localPlayerCellId` |
| Champ select | `PATCH /lol-champ-select/v1/session/actions/{id}` | Hover, pick, ban, completar |
| Champ select | `PATCH /lol-champ-select/v1/session/my-selection` | Cuerpo: `selectedSkinId`, `spell1Id`, `spell2Id` |
| Runas | `GET /lol-perks/v1/pages` | Páginas de runas |
| Chat (fase 2) | `/lol-chat/v1/...` y `/chat/v5/...` en el Riot Client | Validar puertos |

### Fases de gameflow
`None → Lobby → Matchmaking → ReadyCheck → ChampSelect → GameStart → InProgress → WaitingForStats → PreEndOfGame → EndOfGame`.
Valores adicionales observados: `CheckedIntoTournament`, `FailedToLaunch`, `Reconnect`, `TerminatedInError`. El modelo debe tolerar valores desconocidos.

### WebSocket
- Se suscribe por URI; cada evento trae `eventType` (Create, Update, Delete), `uri` y `data`. [COMUNIDAD]
- Suscripciones útiles: `/lol-gameflow/v1/gameflow-phase`, `/lol-gameflow/v1/session`, `/lol-lobby/v2/lobby`, `/lol-champ-select/v1/session`.
- [HIPÓTESIS, de conocimiento general, validar] El canal usa mensajes tipo WAMP: se envía `[5, "OnJsonApiEvent"]` para recibir todo y llegan arreglos `[8, "OnJsonApiEvent", {…}]`. Se filtra por URI en el cliente.

### Referencias técnicas
- Esquemas del cliente por parche: proyecto `lcu-schema` de la comunidad y volcado de swagger del propio cliente.
- Existe un paquete Rust llamado `league-link` (v0.1.0) con descubrimiento de credenciales, HTTP tipado y WebSocket filtrado. Es inmaduro: usarlo como **referencia**, no como dependencia (decisión en `TECHNICAL_SPEC.md` §17).

---

## S4 — Línea base de memoria del cliente oficial

**Respuesta:** no encontré una cifra pública reciente ni confiable. Lo disponible es histórico: Riot informó (≈2020, percentil 90) que la memoria del cliente subía a **481 MB** en la primera pasada por champ select, **+56 MB** en la segunda y **+15–25 MB** en cada una siguiente, por fugas. Riot luego mejoró memoria, CPU y estabilidad actualizando CEF. Sirve para saber **qué medir** (crecimiento por repetición), no como línea base.

### Protocolo de medición (obligatorio y reproducible)

- **Métrica:** *Private Working Set* sumado sobre el árbol de procesos de cada escenario.
- **Procesos oficiales a medir:** `LeagueClientUx.exe`, `LeagueClientUxRender.exe`, y por separado `LeagueClient.exe`, `RiotClientServices.exe`, `RiotClientUx.exe`, `RiotClientUxRender.exe`.
- **Procesos Ligero:** `ligero.exe` (y cualquier hijo).
- **Muestreo:** cada 5 s.
- **Escenarios:**
  - **E1 — Lobby inactivo:** 10 minutos en un lobby.
  - **E2 — Ciclo de champ select:** 5 repeticiones de cola contra bots → champ select → salir (anotar la memoria al final de cada pasada).
- **Registrar:** versión de Windows, RAM, parche de League, versión de Ligero, hardware.
- **Reporte:** mediana y máximo por escenario, y **dos totales**: (A) solo UI oficial de League vs UI de Ligero; (B) sistema completo (incluye backends y Riot Client UI en ambos).
- **Regla de honestidad:** publicar siempre A y B, y la lista de funciones que Ligero **no** tiene.

**Resultados preliminares (PRELIMINAR, 2026-11-28, Windows 11 Home build 10.0.26300, 15,6 GB RAM, RTX 5060 + Intel UHD, ambas apps en la RTX 5060):** UI de League ~399 MB (1 `LeagueClientUx` + 6 `LeagueClientUxRender`); backend de League ~1056 MB; backend del Riot Client ~352 MB. Medición con `tools/measure-memory.ps1`. Cifras sujetas a revisión con el protocolo completo (E1/E2).

---

## S5 — Línea base de ventana vacía (añadido por el orquestador)

**Motivo:** un benchmark publicado en el repositorio de Zed (en macOS, autor interesado) mostró que Slint, egui y GPUI rondan los ~120 MiB en una prueba con 100 000 filas, frente a ~214 MiB de Qt. Es decir, la UI nativa **no es mágicamente liviana**; el ahorro viene de abandonar Chromium. Hay que medir en Windows y con una UI parecida a la nuestra antes de comprometerse.

**Tarea:** construir dos prototipos mínimos (Slint y GPUI): una ventana con una cuadrícula de ~170 iconos de campeones cargados desde Data Dragon. Medir Private Working Set tras 60 s en reposo y durante desplazamiento.

**Criterio de decisión:** si la diferencia entre ambos es <15 %, se queda **Slint** (menor riesgo por estabilidad y documentación). Si GPUI es claramente mejor y funciona estable en Windows, se reabre la decisión con un ADR.

**Resultados preliminares (PRELIMINAR, 2026-11-28, Windows 11 Home build 10.0.26300, 15,6 GB RAM, RTX 5060 + Intel UHD, ambas apps en la RTX 5060):** prototipo Slint en `release`, caché llena, 3 pasadas de 12 muestras tras 60 s de calentamiento: 78,5 / 78,7 / 78,9 MB, mediana 78,7 MB. Con caché vacía fue ~89 MB. Pendiente de comparar con GPUI (S5 no completado). Medición con `tools/measure-memory.ps1`.

---

## Fuentes consultadas

- Riot Developer Portal: política de API, API del cliente, Data Dragon, FAQ.
- Blog de ingeniería de Riot: "The Architecture of the League Client Update".
- Blog "Client Cleanup" de League (CEF, memoria de champ select).
- lcu.vivide.re (documentación comunitaria de la API del cliente).
- hextechdocs.dev (introducción a la API del cliente).
- Proyectos de la comunidad: league-connect, league-link, Mimic, Khaos (notas de migración), lcu-schema, league-refresher, RiotKiller.
- Discusión de benchmark de toolkits en el repositorio de Zed.
