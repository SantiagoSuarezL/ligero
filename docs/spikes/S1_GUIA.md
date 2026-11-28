# Guía S1 — ¿Sobrevive el backend de League sin su UI?

> Solo lectura y pruebas manuales. **No** modificar archivos del cliente de Riot. Usar cuenta secundaria y colas contra bots.

## Requisitos

- League of Legends instalado en Windows.
- PowerShell 5.1 o superior.
- Variables a ajustar al inicio de la sesión.

## 1. Iniciar League

```powershell
& "C:\Riot Games\Riot Client\RiotClientServices.exe" --launch-product=league_of_legends --launch-patchline=live
```

Iniciar sesión manualmente en el Riot Client. Esperar a que el backend de League esté listo.

## 2. Localizar el lockfile (UNVERIFIED: ruta y formato)

Ruta por defecto (UNVERIFIED):

```powershell
$installDir = "C:\Riot Games\League of Legends"
$lockPath = Join-Path $installDir "lockfile"
Get-Content $lockPath
```

Formato esperado (UNVERIFIED): `nombre:pid:puerto:contraseña:protocolo`.

```powershell
$parts = (Get-Content $lockPath) -split ':'
$port = $parts[2]
$token = $parts[3]
$pidLcu = $parts[1]
```

Verificar que el pid sigue vivo:

```powershell
Get-Process -Id $pidLcu -ErrorAction SilentlyContinue
```

## 3. Consultar el backend (antes de matar la UI)

```powershell
$pair = "riot:$token"
$bytes = [System.Text.Encoding]::ASCII.GetBytes($pair)
$basic = [Convert]::ToBase64String($bytes)
$headers = @{ Authorization = "Basic $basic" }
$base = "https://127.0.0.1:$port"
Invoke-RestMethod -Uri "$base/lol-gameflow/v1/gameflow-phase" -Headers $headers -SkipCertificateCheck
```

Debe responder con la fase actual (por ejemplo `Lobby`). **UNVERIFIED**: el parámetro `-SkipCertificateCheck` requiere PowerShell 6+; en 5.1 usar el certificado raíz de Riot o una sesión con verificación desactivada solo para la prueba.

## 4. Matar la UI oficial por endpoint

```powershell
Invoke-RestMethod -Method Post -Uri "$base/riotclient/kill-ux" -Headers $headers -SkipCertificateCheck
```

Comprobar que los procesos `LeagueClientUx*` desaparecen:

```powershell
Get-Process LeagueClientUx* -ErrorAction SilentlyContinue
```

## 5. Verificar que el backend sigue vivo

```powershell
Invoke-RestMethod -Uri "$base/lol-gameflow/v1/gameflow-phase" -Headers $headers -SkipCertificateCheck
```

Debe seguir respondiendo. Anotar si la UI reaparece sola (repetir el comando de verificación de procesos cada 30 s durante 5 minutos).

## 6. Flujo mínimo por API (solo si el paso 5 pasó)

```powershell
# Colas disponibles (UNVERIFIED: ruta exacta del parche)
Invoke-RestMethod -Uri "$base/lol-game-queues/v1/queues" -Headers $headers -SkipCertificateCheck

# Crear lobby contra bots (UNVERIFIED: queueId real)
$body = @{ queueId = 830 } | ConvertTo-Json
Invoke-RestMethod -Method Post -Uri "$base/lol-lobby/v2/lobby" -Headers $headers -Body $body -ContentType "application/json" -SkipCertificateCheck
```

Iniciar búsqueda, aceptar ready check y llegar a champ select por los endpoints de `TECHNICAL_SPEC.md` §6. Registrar si llegan eventos WebSocket.

## 7. Registrar resultados

Anotar en `RESEARCH_SPIKES.md` S1:

- ¿El backend respondió tras `kill-ux`? (sí/no)
- ¿Reapareció la UI? (sí/no, en cuánto tiempo)
- ¿Funcionó el flujo lobby → champ select por API?
- Versión de Windows, parche de League, fecha.

## Nota de seguridad

Preferir el endpoint oficial `kill-ux` sobre terminar procesos con el sistema operativo. No leer memoria de otros procesos ni modificar archivos del cliente.