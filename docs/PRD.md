# PRD.md — Ligero

> Versión 0.1 · 2026-11-12 · Documento de producto
> Orden de lectura para agentes: `ENGINEERING_PRINCIPLES.md` → `PRD.md` → `ARCHITECTURE.md` → `TECHNICAL_SPEC.md` → `IMPLEMENTATION_PLAN.md`. Evidencia técnica en `RESEARCH_SPIKES.md`.

## 1. Qué es

**Ligero** es un experimento: una interfaz de escritorio nativa, escrita en Rust y sin motor de navegador, que reemplaza la **interfaz** del cliente de League of Legends en el flujo previo a la partida (lobby, cola, ready check, champ select). Habla con el backend oficial a través de la API local del cliente.

No es un cliente completo ni un producto comercial. Es una prueba de concepto pública para demostrar, con números, cuánta memoria y CPU puede ahorrar una UI nativa frente a la UI basada en Chromium (CEF) del cliente oficial.

## 2. Problema

El cliente oficial usa Chromium Embedded Framework para su interfaz. Riot ha documentado fugas de memoria y crecimiento de consumo entre sesiones de champ select, y ha dedicado una campaña a mejorarlo. Para muchos jugadores el cliente sigue siendo pesado. Discord anunció en noviembre de 2026 que abandona Electron por una interfaz en Rust (GPUI), lo que reabrió la conversación sobre apps de escritorio basadas en web.

**Pregunta que responde el proyecto:** ¿qué ahorro real se obtiene si el flujo pre-partida se dibuja con una UI nativa, manteniendo los backends oficiales?

## 3. Objetivos

| ID | Objetivo |
|----|----------|
| G1 | Demostrar que el flujo lobby → cola → ready check → champ select funciona de extremo a extremo con una UI nativa. |
| G2 | Medir y publicar una comparación de memoria y CPU **honesta**, con metodología reproducible (ver `RESEARCH_SPIKES.md` S4). |
| G3 | Cumplir la política de desarrolladores de Riot: producto registrado, endpoints declarados, aviso legal visible. |
| G4 | Dejar el proyecto documentado y reproducible por otra persona o agente. |
| G5 | Producir material suficiente (código abierto, benchmark, demo) para un video y, eventualmente, llamar la atención de Riot. |

## 4. No-objetivos

- **No** reemplazar el login. El usuario inicia sesión en el Riot Client oficial.
- **No** manejar credenciales, tokens de cuenta ni cookies de Riot.
- **No** implementar tienda, compras, loot, misiones, colección, perfil ampliado ni eventos.
- **No** tocar nada dentro de la partida (overlays, estadísticas en vivo, alertas).
- **No** leer memoria de procesos, inyectar código, modificar archivos del cliente ni cambiar skins.
- **No** monetizar. Sin anuncios, sin cobros, sin cuentas.
- **No** replicar el estilo visual de Riot. La paridad es **funcional**, no estética.
- **No** soportar macOS ni Linux en la v1 (Windows 10/11 primero).
- **No** soportar otros juegos de Riot (VALORANT, TFT, LoR) en la v1.

## 5. Usuarios

- **Autor del proyecto:** desarrolla, mide y presenta el experimento.
- **Espectadores y desarrolladores:** ven el video, leen el código, reproducen el benchmark.
- **Riot (potencial):** ven una demostración técnica; el proyecto debe ser registrable sin fricción.

## 6. Requisitos funcionales

Prioridad: **P0** obligatorio para la demo, **P1** deseable, **P2** opcional.

### Conexión
| ID | Requisito | P |
|----|-----------|---|
| FR-1 | Detectar un cliente de League en ejecución y conectarse a su API local. | P0 |
| FR-2 | Reconectar automáticamente si el cliente se reinicia o la conexión cae. | P0 |
| FR-3 | Mostrar estado de conexión y errores comprensibles. | P0 |
| FR-4 | Permitir indicar manualmente el directorio de instalación. | P1 |

### Identidad y estado
| ID | Requisito | P |
|----|-----------|---|
| FR-5 | Mostrar nombre de invocador (Riot ID), nivel e icono. | P0 |
| FR-6 | Reflejar en tiempo real la fase de gameflow (None, Lobby, Matchmaking, ReadyCheck, ChampSelect, InProgress, etc.). | P0 |

### Lobby y cola
| ID | Requisito | P |
|----|-----------|---|
| FR-7 | Listar colas disponibles y crear un lobby para la elegida. | P0 |
| FR-8 | Mostrar miembros del lobby. | P0 |
| FR-9 | Iniciar y cancelar la búsqueda de partida. | P0 |
| FR-10 | Mostrar el ready check y permitir aceptar o rechazar. | P0 |
| FR-11 | Elegir posiciones preferidas. | P1 |
| FR-12 | Salir del lobby. | P0 |

### Champ select
| ID | Requisito | P |
|----|-----------|---|
| FR-13 | Mostrar el estado de champ select: equipos, bans, picks, temporizador. | P0 |
| FR-14 | Hover, pick y ban de campeón. | P0 |
| FR-15 | Elegir hechizos de invocador. | P0 |
| FR-16 | Ver y seleccionar páginas de runas ya existentes (no editarlas). | P1 |
| FR-17 | Elegir skin entre las que el jugador posee. | P2 |

### Transición a partida
| ID | Requisito | P |
|----|-----------|---|
| FR-18 | Indicar la carga y el inicio de partida, y quedar en reposo mínimo durante la partida. | P0 |
| FR-19 | Reconexión a una partida en curso (fase `Reconnect`). | P1 |

### Fase 2 (fuera de la demo mínima)
| ID | Requisito | P |
|----|-----------|---|
| FR-20 | Lista de amigos y presencia. | P2 |
| FR-21 | Mensajes de chat. | P2 |

### Modos de operación
| ID | Requisito | P |
|----|-----------|---|
| FR-22 | **Modo convivencia:** funciona junto a la UI oficial abierta. | P0 |
| FR-23 | **Modo reemplazo:** suprime la UI oficial de League mediante el endpoint oficial de la API, solo si el spike S1 resulta aprobado. | P1 |

## 7. Requisitos no funcionales

| ID | Requisito | Tipo |
|----|-----------|------|
| NFR-1 | Memoria de la UI de Ligero **< 50 %** de la UI oficial de League en el mismo escenario. Es una **hipótesis a validar**, no una promesa. | Meta |
| NFR-2 | Ventana lista en **< 1 s** tras iniciar la app (sin contar la espera por el cliente). | Meta |
| NFR-3 | CPU en reposo **< 1 %** en un equipo de gama media. | Meta |
| NFR-4 | Sin crecimiento sostenido de memoria entre ciclos de champ select (pendiente: <10 MB tras 5 ciclos). | Meta |
| NFR-5 | Binario autocontenido para Windows, sin runtime externo. | Restricción |
| NFR-6 | Toda comunicación solo con `127.0.0.1` y con Data Dragon por HTTPS. Sin telemetría. | Restricción |
| NFR-7 | Ningún secreto en logs, configuración ni disco. | Restricción |

## 8. Criterios de éxito del experimento

1. **Demo completa:** abrir el Riot Client oficial → iniciar sesión → abrir Ligero → crear lobby contra bots → buscar → aceptar → champ select → elegir campeón → partida inicia.
2. **Benchmark publicado** con escenarios E1 y E2 (ver `RESEARCH_SPIKES.md`), mostrando los totales A y B y la lista de funciones faltantes.
3. **Registro en el portal de desarrolladores de Riot** con los endpoints declarados.
4. **Repositorio reproducible:** un tercero puede compilar y repetir la medición siguiendo `docs/`.

## 9. Restricciones de política (obligatorias)

Resumen de la política vigente del portal de desarrolladores (verificada en nov. 2026). Si algo contradice esta sección, gana la política oficial de Riot.

- El producto debe **registrarse** en el portal de desarrolladores aunque no use la API oficial.
- La API del cliente **no es oficial ni tiene soporte**; Riot pide que se le informe qué endpoints se usan.
- No puede **parecerse mucho** a los productos de Riot en estilo o función. Mitigación: identidad visual propia y alcance limitado.
- Solo se pueden usar assets del **press kit** y **datos estáticos de juego** (Data Dragon). Nada extraído del cliente.
- Debe mostrar en un lugar visible el aviso legal. Texto exacto:
  > Ligero is not endorsed by Riot Games and does not reflect the views or opinions of Riot Games or anyone officially involved in producing or managing Riot Games properties. Riot Games and all associated properties are trademarks or registered trademarks of Riot Games, Inc
- No debe dar ventaja competitiva ni mostrar información que el cliente no mostraría. Ligero solo muestra lo que el cliente oficial ya muestra.
- No usar claves de API en el código ni en binarios. (La v1 no usa la API pública de Riot; solo Data Dragon, que no requiere clave.)
- El nombre del producto no debe incluir marcas de Riot (League, Riot, Hextech, etc.).
- Riot ha bloqueado desde oct. 2026 el acceso a la memoria del juego para apps desconocidas. Ligero **no** accede a memoria.

## 10. Riesgos

| ID | Riesgo | Prob. | Impacto | Mitigación |
|----|--------|-------|---------|------------|
| R1 | La API del cliente cambia entre parches. | Alta | Medio | Modelos tolerantes, tests de contrato contra swagger, volcado de esquema por parche. |
| R2 | El backend no sobrevive sin su UI (S1 falla). | Media | Alto | Modo convivencia como plan B; el experimento se reduce a un demo de UX. |
| R3 | La comparación se percibe injusta. | Media | Alto | Reportar totales A y B y las funciones ausentes. |
| R4 | Riot considera inaceptable suprimir su UI o un endpoint usado. | Baja-Media | Alto | Registrar el producto, declarar endpoints, usar solo el endpoint oficial `kill-ux`, contactar a Riot antes de publicar. |
| R5 | El toolkit nativo no ahorra lo esperado (S5). | Media | Medio | Medir pronto; reportar con franqueza. |
| R6 | Riesgo para la cuenta del jugador. | Baja | Alto | Probar con cuenta secundaria y colas contra bots; no tocar memoria ni archivos; sin automatización de acciones. |
| R7 | Interpretación de "parecerse a productos de Riot". | Media | Medio | Diseño visual distinto; alcance limitado; consulta previa a Riot. |

## 11. Preguntas abiertas

- Licencia del proyecto (depende de la licencia elegida para Slint; ver `TECHNICAL_SPEC.md` §17).
- ¿Se publica el binario o solo el código?
- ¿Se incluye fase 2 (chat y amigos) en la versión del video?

## 12. Glosario

- **LCU:** League Client Update; la API local del cliente de League.
- **CEF:** Chromium Embedded Framework, el motor de navegador de la UI oficial.
- **Gameflow:** máquina de estados del cliente (Lobby, Matchmaking, ChampSelect, etc.).
- **Data Dragon:** datos y assets estáticos oficiales de Riot para desarrolladores.
- **Convivencia / Reemplazo:** ver FR-22 y FR-23.
