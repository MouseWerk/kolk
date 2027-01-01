# Baut das Offline-Paket: Repo-Dateien plus Programme und Modelle in einem Ordner, z. B. auf einem USB-Stick.
param([string]$Ziel = '', [string]$Modelle = '', [string]$Proxy = '')
. (Join-Path $PSScriptRoot 'lib.ps1'); . (Join-Path $PSScriptRoot 'install.ps1')
try {
    Set-Proxy $Proxy; $m = Get-Manifest
    if (-not $Ziel) { $Ziel = Read-Host "Zielordner (leer = hier im Projektordner)" }
    $Ziel = if ($Ziel) { [IO.Path]::GetFullPath($Ziel.Trim('"')) } else { $AppDir }
    if (-not $Modelle) {
        Write-Host "`nWelche Modelle sollen mit?`n"
        $n = 0; foreach ($p in $m.profiles) { $n++; $gb = [math]::Round((@($p.files) + @($p.draft) | Where-Object { $_ } | Measure-Object size -Sum).Sum / 1e9); Write-Host ("  {0}  {1}, {2} GB ({3})" -f $n, $p.title, $gb, $p.hint) }
        Write-Host "`nUnbekannter Firmen-PC: am besten 2, 4 und 6. Damit läuft es auf fast jedem Rechner."
        $Modelle = Read-Host 'Nummern mit Komma, oder "alle"'
    }
    $pick = @(if ($Modelle -eq 'alle') { $m.profiles } else { $Modelle -split '[,\s]+' | Where-Object { $_ } | ForEach-Object { $x = $_; if ($x -match '^\d+$') { $m.profiles[[int]$x - 1] } else { $m.profiles | Where-Object { $_.id -eq $x } } } })
    if (-not $pick.Count) { throw 'Kein gültiges Modell gewählt.' }
    $start = New-Package $Ziel $pick
    Write-Host "`n`nFertig: $Ziel" -ForegroundColor Cyan; Write-Host "Auf dem anderen PC in diesem Ordner $start starten. Internet ist dort nicht nötig."
} catch { Write-Host "`nFehler: $($_.Exception.Message)" -ForegroundColor Red; exit 1 }
