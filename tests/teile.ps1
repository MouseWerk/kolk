# Prüft Zerlegen, Zusammensetzen, Beschädigung und fehlende Dateien mit kleinen Testdateien.
. (Join-Path $PSScriptRoot '..\scripts\lib.ps1')
$global:KI.Console = $false; $t = Join-Path $env:TEMP "ki-test-$PID"; $bad = 0
function Check($n, $ok) { if (-not $ok) { $script:bad++ }; "$(if ($ok) { 'OK    ' } else { 'FEHLER' }) $n" }
try {
    $null = New-Item -ItemType Directory "$t\a", "$t\b", "$t\c"; $b = New-Object byte[] 25MB; (New-Object Random 7).NextBytes($b); [IO.File]::WriteAllBytes("$t\a\m.bin", $b)
    $f = [pscustomobject]@{ name = 'm.bin'; size = $b.Length; sha256 = (Get-FileHash "$t\a\m.bin").Hash.ToLower(); url = 'https://127.0.0.1:9/x' }; $m = [pscustomobject]@{ partSize = 10MB; repo = ''; mirrorTag = '' }
    Split-Asset "$t\a\m.bin" $f "$t\b" 10MB; Check 'drei Teile' (@(Get-ChildItem "$t\b").Count -eq 3)
    $r = Get-Asset $f "$t\c" "$t\b" $m $false; Check 'aus Teilen zusammengesetzt' ((Get-FileHash $r).Hash -eq $f.sha256)
    Remove-Item "$t\c\*"; $r = Get-Asset $f "$t\c" "$t\a" $m $false; Check 'aus ganzer Datei' ((Get-FileHash $r).Hash -eq $f.sha256)
    Remove-Item "$t\c\*"; $x = [IO.File]::ReadAllBytes((Get-ChildItem "$t\b")[1].FullName); $x[99] = $x[99] -bxor 1; [IO.File]::WriteAllBytes((Get-ChildItem "$t\b")[1].FullName, $x)
    $e = ''; try { $null = Get-Asset $f "$t\c" "$t\b" $m $false } catch { $e = "$_" }; Check 'beschädigtes Paket erkannt' ($e -match 'beschädigt' -and -not (Test-Path "$t\c\m.bin"))
    $e = ''; try { $null = Get-Asset $f "$t\c" "$t\leer" $m $false } catch { $e = "$_" }; Check 'fehlende Datei gemeldet' ($e -match 'Fehlt')
    Check 'Größen über 2 GB' ((Get-Rest 12627774976 0) -eq 12627774976 -and (Get-Rest 12627774976 11400000000 1900000000) -eq 1227774976 -and (Get-Rest 12627774976 1900000000 1900000000) -eq 1900000000)
    $t0 = Get-Date; $e = ''; try { $null = Get-Asset $f "$t\c" '' $m $true } catch { $e = "$_" }; Check 'gesperrte Seite wird schnell gemeldet' ($e -match 'konnte nicht geladen' -and ((Get-Date) - $t0).TotalSeconds -lt 40)
} finally { Remove-Item -LiteralPath $t -Recurse -Force }
if ($bad) { exit 1 }
