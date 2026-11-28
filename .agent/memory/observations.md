# Observaciones — ligero-core

> 5to archivo del protocolo, explícito (no un archivo suelto). Solo
> observaciones EN CURSO (no resueltas todavía, requieren más monitoreo).
> Una vez que una observación se convierte en regla de código confirmada,
> se archiva en `observations_archive.md` y queda solo una línea de cierre
> acá apuntando a la Regla de Oro correspondiente en `lessons_learned.md`.

Formato de cada entrada: fecha, target/módulo, observación, hipótesis, estado, acción.

## En curso

- 2026-11-28, modo reemplazo: la UI oficial puede reaparecer sola al encontrarse partida (observación del usuario, no medida contando procesos). Hipótesis: el backend relanza la UX en ReadyCheck. Estado: pendiente de medición. Acción: contar procesos de UI en cada muestra con `tools/measure-memory.ps1` extendido.
- 2026-11-28, champ select: en el primer ReadyCheck la fase volvió a `Matchmaking` antes de `ChampSelect` (causa desconocida). Hipótesis: penalización LEAVER_BUSTED o timing de aceptación. Estado: pendiente de reproducir. Acción: registrar transiciones de gameflow-phase en el siguiente spike.
