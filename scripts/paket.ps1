# Baut das Offline-Paket: Repo-Dateien plus Programme und Modelle in einem Ordner, z. B. auf einem USB-Stick.
param([string]$Ziel = '', [string]$Modelle = '', [string]$Proxy = '')
. (Join-Path $PSScriptRoot 'lib.ps1')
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
    $null = New-Item -ItemType Directory -Force "$Ziel\payload\runtime", "$Ziel\payload\models"
    if ($Ziel.TrimEnd('\') -ne $AppDir) { foreach ($f in 'scripts', 'opencode', 'manifest.json', 'Installieren.cmd', 'README.md', 'LIZENZEN.md') { Copy-Item (Join-Path $AppDir $f) $Ziel -Recurse -Force } }
    $rt = @($m.runtimes.PSObject.Properties | ForEach-Object { $_.Value.files }) + @($m.msvc, $m.agent.standard, $m.agent.baseline)
    $root = [IO.Path]::GetPathRoot($Ziel); $fat = $root -notlike '\\*' -and (New-Object IO.DriveInfo $root).DriveFormat -eq 'FAT32'
    foreach ($f in $rt) { $null = Get-Asset $f "$Ziel\payload\runtime" (Join-Path $AppDir 'payload\runtime') $m }
    $seen = @{}
    foreach ($p in $pick) { $p = Resolve-Profile $p @("$Ziel\payload\models", (Join-Path $AppDir 'payload\models')) $m $true; foreach ($f in @($p.files) + @($p.draft)) {
            if (-not $f -or $seen[$f.name]) { continue }; $seen[$f.name] = 1
            if ($fat -and $f.size -ge 4GB) {
                # FAT32 kann keine Dateien ab 4 GB: erst lokal laden, dann in Teilen ablegen.
                $src = Get-Asset $f (Join-Path $AppDir 'payload\models') '' $m; Split-Asset $src $f "$Ziel\payload\models" $m.partSize
            } else { $null = Get-Asset $f "$Ziel\payload\models" (Join-Path $AppDir 'payload\models') $m }
        } }
    Write-Host "`n`nFertig: $Ziel" -ForegroundColor Cyan; Write-Host 'Auf dem Firmen-PC in diesem Ordner "Installieren.cmd" starten. Internet ist dort nicht nötig.'
} catch { Write-Host "`nFehler: $($_.Exception.Message)" -ForegroundColor Red; exit 1 }
