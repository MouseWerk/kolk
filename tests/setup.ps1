# Installiert mit der echten Setup-Datei ohne Fenster in einen Testordner, startet das Modell und deinstalliert wieder.
param([Parameter(Mandatory)][string]$Setup, [string]$Modell = 'bolt', [string]$Ordner = (Join-Path $env:TEMP 'Kolk Test'), [switch]$NurOffline)
$ErrorActionPreference = 'Stop'; $bad = 0; $Setup = (Resolve-Path $Setup).ProviderPath
function Check($n, $ok) { if (-not $ok) { $script:bad++ }; "$(if ($ok) { 'OK    ' } else { 'FEHLER' }) $n" }
if (Test-Path $Ordner) { throw "$Ordner gibt es schon." }
$a = @('/S', '-Modell', $Modell, '-Root', "`"$Ordner`"", '-OhneVerknuepfungen'); if ($NurOffline) { $a += '-Offline' }
$p = Start-Process $Setup -ArgumentList $a -PassThru; $null = $p.Handle; $p.WaitForExit()
$log = [IO.File]::ReadAllText("$env:TEMP\Kolk-Setup.log"); ($log -split "`r?`n" | Where-Object { $_ -match '^(>|Fertig|Fehler|  [KO])' }) -join "`n"
Check 'Setup ohne Fehler beendet' ($p.ExitCode -eq 0)
Check 'Kolk.exe ist da' (Test-Path "$Ordner\Kolk.exe")
Check 'Temp-Ordner aufgeräumt' (-not @(Get-ChildItem $env:TEMP -Directory -Filter 'Kolk-Setup-????????' | Where-Object { $_.CreationTime -gt (Get-Date).AddMinutes(-60) }).Count)
if ($p.ExitCode -eq 0) {
    $s = [IO.File]::ReadAllText("$Ordner\state\server.json") | ConvertFrom-Json
    $q = @{ messages = @(@{ role = 'user'; content = 'Antworte nur mit dem Wort Hallo.' }); max_tokens = 300 } | ConvertTo-Json -Depth 5
    $r = Invoke-RestMethod "http://127.0.0.1:$($s.port)/v1/chat/completions" -Method Post -ContentType 'application/json' -Body $q -TimeoutSec 300
    Check "Modell antwortet: $("$($r.choices[0].message.content)".Trim())" ($r.usage.completion_tokens -gt 0)
    $x = Start-Process "$Ordner\Kolk.exe" -ArgumentList 'stop' -PassThru; $null = $x.Handle; $x.WaitForExit(); Check 'Kolk.exe stoppt den Dienst' ($x.ExitCode -eq 0 -and -not @(Get-Process llama-server -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$Ordner*" }).Count)
    Start-Process "$Ordner\Kolk.exe" -ArgumentList 'deinstallieren', '-Ja', '-OhneVerknuepfungen'
    foreach ($i in 1..60) { if (-not (Test-Path $Ordner)) { break }; Start-Sleep 1 }; Check 'Deinstallation entfernt alles' (-not (Test-Path $Ordner))
}
if ($bad) { exit 1 }
