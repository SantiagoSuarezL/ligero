# measure-memory.ps1
#
# SOLO LECTURA: muestrea el Private Working Set de los procesos del cliente
# oficial de League y de Ligero, cada N segundos, y guarda un CSV.
# No modifica ni termina ningun proceso. Ver RESEARCH_SPIKES.md S4.

param(
    [int]$IntervalSeconds = 5,
    [int]$DurationMinutes = 0,   # 0 = hasta Ctrl+C
    [string]$OutputPath = ".\memory-samples.csv"
)

$processNames = @(
    "LeagueClient",
    "LeagueClientUx",
    "LeagueClientUxRender",
    "RiotClientServices",
    "RiotClientUx",
    "RiotClientUxRender",
    "ligero"
)

"timestamp,process,pid,private_working_set_bytes,private_working_set_mb" | Out-File -FilePath $OutputPath -Encoding utf8

$end = if ($DurationMinutes -gt 0) { (Get-Date).AddMinutes($DurationMinutes) } else { $null }

while ($true) {
    if ($end -and (Get-Date) -ge $end) { break }

    $ts = (Get-Date).ToString("o")
    foreach ($name in $processNames) {
        $procs = Get-Process -Name $name -ErrorAction SilentlyContinue
        if (-not $procs) { continue }
        foreach ($p in $procs) {
            $ws = $p.PrivateMemorySize64
            $mb = [math]::Round($ws / 1MB, 2)
            "$ts,$name,$($p.Id),$ws,$mb" | Out-File -FilePath $OutputPath -Append -Encoding utf8
        }
    }

    Start-Sleep -Seconds $IntervalSeconds
}
