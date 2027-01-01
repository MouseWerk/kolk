# Nur für "Kolk aktualisieren" in Installationen bis 2027.1.4.
param([string]$Cmd = '', [string]$Root = '', [string]$Modell = '', [switch]$Konsole)
try {
    . (Join-Path $Root "app\$([IO.File]::ReadAllText((Join-Path $Root 'app\aktuell.txt')).Trim())\scripts\lib.ps1"); . (Join-Path $PSScriptRoot 'install.ps1')
    $KolkKonsole = $true; $r = Install-Kolk $Root (Split-Path -Parent $PSScriptRoot) $Modell; Write-Host "Fertig: Kolk $($r.Version) mit $($r.Model)"
} catch { Write-Host $_.Exception.Message -ForegroundColor Red; exit 1 }
