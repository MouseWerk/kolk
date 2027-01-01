# Nur für das Update von Installationen bis 2027.1.4: holt die neue Kolk-Setup.exe, prüft sie und startet sie.
function Install-Kolk([string]$Root, [string]$SourceDir, [string]$ProfileId = '', [bool]$Online = $true, [bool]$Shortcuts = $true) {
    $v = (Read-Json (Join-Path $SourceDir 'manifest.json')).version; $exe = Join-Path $SourceDir 'Kolk-Setup.exe'; $log = Join-Path ([IO.Path]::GetTempPath()) 'Kolk-Setup.log'
    if (-not (Test-Path -LiteralPath $exe)) {
        $url = "https://github.com/MouseWerk/kolk/releases/download/v$v"; $sums = Join-Path $SourceDir 'Pruefsummen.txt'
        Invoke-Download "$url/Pruefsummen.txt" $sums 0 'Prüfsummen'; Invoke-Download "$url/Kolk-Setup.exe" "$exe.part" 0 "Kolk $v"
        $hash = (Get-FileHash -LiteralPath "$exe.part" -Algorithm SHA256).Hash
        if (-not (Select-String -LiteralPath $sums -Pattern "^$hash\s+\*?Kolk-Setup\.exe\s*$" -Quiet)) { throw 'Das Update ist beschädigt angekommen. Bitte später noch einmal versuchen.' }
        Move-Item -LiteralPath "$exe.part" $exe -Force
    }
    if (Test-Path -LiteralPath $log) { Remove-Item -LiteralPath $log -Force }
    $a = "/S -Modell $ProfileId -Root `"$Root`""; if (-not $Online) { $a += ' -Offline' }; if (-not $Shortcuts) { $a += ' -OhneVerknuepfungen' }
    $p = Start-Process -FilePath $exe -ArgumentList $a -PassThru; $null = $p.Handle
    while (-not $p.WaitForExit(500)) { try { $global:KI.Text = ([string](Get-Content -LiteralPath $log -Tail 1 -Encoding UTF8 -ErrorAction Stop)).TrimStart('> ') } catch { } }
    if ($p.ExitCode) { throw "Die bisherige Version bleibt aktiv. $(Get-Content -LiteralPath $log -Tail 1 -Encoding UTF8)" }
    # Das alte Fenster gehört zur alten Version. Weiter geht es im neuen Programm.
    if (-not $KolkKonsole) { Start-Process -FilePath (Join-Path $Root 'Kolk.exe'); [Environment]::Exit(0) }
    $i = Read-Json (Join-Path $Root "app\$v\install.json"); return [pscustomobject]@{ Root = $Root; Version = $v; Model = $i.profile.title; Speed = $i.speed; Ctx = $i.ctx; Runtime = $i.runtime }
}
