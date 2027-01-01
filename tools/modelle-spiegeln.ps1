# Legt Modelle in Teilen als GitHub-Release ab. Hilft, wenn die Firma Hugging Face und Ollama sperrt, GitHub aber erlaubt.
# Aufruf: powershell -ExecutionPolicy Bypass -File tools\modelle-spiegeln.ps1 -Modell glimmer
param([Parameter(Mandatory)][string]$Modell)
. (Join-Path $PSScriptRoot '..\scripts\lib.ps1')
$m = Get-Manifest; $p = @($m.profiles | Where-Object { $_.id -eq $Modell })[0]; if (-not $p) { throw "Unbekannt: $Modell. Möglich: $($m.profiles.id -join ', ')" }
$ErrorActionPreference = 'Continue'
& gh release view $m.mirrorTag --repo $m.repo *> $null
if ($LASTEXITCODE) { & gh release create $m.mirrorTag --repo $m.repo --prerelease --title 'Modelldateien' --notes 'Teile für den Installer. Nicht einzeln herunterladen. Lizenzen siehe LIZENZEN.md.'; if ($LASTEXITCODE) { exit 1 } }
$have = @(& gh release view $m.mirrorTag --repo $m.repo --json assets --jq '.assets[] | select(.state=="uploaded") | .name')
$dir = Join-Path $AppDir 'payload\models'; $tmp = Join-Path $AppDir 'payload\teile'
foreach ($f in @($p.files) + @($p.draft)) {
    if (-not $f) { continue }
    $names = @(Get-PartNames $f $m.partSize); $open = @($names | Where-Object { $have -notcontains $_ }); if (-not $open.Count) { "$($f.name): schon da"; continue }
    $src = Get-Asset $f $dir '' $m; Split-Asset $src $f $tmp $m.partSize
    foreach ($n in $open) { "`n$($f.name): $n wird hochgeladen"; & gh release upload $m.mirrorTag (Join-Path $tmp $n) --repo $m.repo --clobber; if ($LASTEXITCODE) { exit 1 } }
    foreach ($n in $names) { Remove-Item -LiteralPath (Join-Path $tmp $n) }
}
'Fertig.'
