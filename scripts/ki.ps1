param([Parameter(Position = 0)][string]$Cmd = 'hilfe', [string]$Root = '', [string]$Ordner = '', [string]$Modell = '', [switch]$Offline, [switch]$Konsole, [switch]$OhneVerknuepfungen, [int]$Fenster, [int]$Dienst, [string]$Proxy = '', [string]$Start = '', [switch]$Ja,
    [Parameter(ValueFromRemainingArguments)][string[]]$Rest)
foreach ($f in 'lib', 'server', 'agent', 'install') { . (Join-Path $PSScriptRoot "$f.ps1") }
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch { }
if (-not $Root) { $Root = if (Test-Path (Join-Path $AppDir '..\aktuell.txt')) { Split-Path -Parent (Split-Path -Parent $AppDir) } else { Get-DefaultRoot } }
$Root = [IO.Path]::GetFullPath($Root).TrimEnd('\')
function Show-Result($r) {
    Write-Host ''; Write-Host "Fertig: $($r.Model)" -ForegroundColor Cyan
    Write-Host "  Kontext $($r.Ctx) Token, $($r.Speed) Token/s, Laufzeit $($r.Runtime)"; Write-Host "  Ordner: $($r.Root)"; Write-Host '  Start über "Kolk Chat" oder "Kolk Code" auf dem Desktop.'
}
try {
    Set-Proxy $Proxy
    switch ($Cmd) {
        'serve' { $global:KI.Console = $false; Start-Supervisor $Root $AppDir }
        'installieren' {
            if (-not $Konsole) {
                try { & (Join-Path $PSScriptRoot 'assistent.ps1') -Mode install -Root $Root -SourceDir $AppDir -Offline:$Offline; return }
                catch { if ($env:KOLK_GUI) { throw }; Write-Host "Das Fenster lässt sich hier nicht öffnen, weiter im Textmodus. ($($_.Exception.Message))" -ForegroundColor Yellow }
            }
            Show-Result (Install-Kolk $Root $AppDir $Modell (-not $Offline) (-not $OhneVerknuepfungen))
        }
        'verwaltung' { & (Join-Path $PSScriptRoot 'assistent.ps1') -Mode manage -Root $Root -SourceDir $AppDir -Start $Start }
        'chat' { $s = Confirm-Server $Root $AppDir; Start-Process "http://127.0.0.1:$($s.port)/" }
        'code' {
            # Beim ersten Mal nach dem Ordner fragen, danach den letzten nehmen. Wechseln geht im Fenster über "Projekt wählen".
            if (-not $Ordner) { $Ordner = Get-LastFolder $Root }
            if (-not $Ordner) { $Ordner = Select-Folder; if (-not $Ordner) { return } }
            $Ordner = (Resolve-Path -LiteralPath $Ordner).ProviderPath; Write-Text (Join-Path $Root 'state\ordner.txt') $Ordner
            Start-AgentWindow $Root $AppDir $Ordner
        }
        'waechter' { Watch-AgentWindow $Root $Fenster $Dienst }
        'terminal' {
            if (-not $Ordner -and -not $Rest) { $Ordner = Select-Folder; if (-not $Ordner) { return } }
            Start-Agent $Root $AppDir $Ordner $Rest
        }
        'stop' { Stop-AgentWindow $Root; Stop-Server $Root; Write-Host 'Gestoppt. Grafik- und Arbeitsspeicher sind wieder frei.' }
        'status' { $s = Get-State $Root; if ($s) { $s | Format-List } else { 'Server läuft nicht.' }; $i = Get-Install $AppDir; "Version $($i.version), Modell $($i.profile.title), Laufzeit $($i.runtime), gemessen $($i.speed) Token/s" }
        'hardware' { $h = Get-Hardware; $h | Format-List Cpu, Cores, RamGiB, Arch; $h.Gpus | Format-Table; "Empfehlung: $((Select-Profile (Get-Manifest) $h).title)" }
        'anpassen' { Stop-Server $Root; $t = Join-Path $Root 'state\tuning.json'; if (Test-Path $t) { Remove-Item $t }; $s = Confirm-Server $Root $AppDir; Write-Host "`nNeu eingestellt: Kontext $($s.ctx), $(Measure-Speed $s.port) Token/s" }
        'update' {
            $u = Get-Update $Root $AppDir; if (-not $u) { Write-Host 'Alles ist aktuell.'; return }
            $same = (Get-Install $AppDir).profile.id; $global:KI.Last = ''
            & (Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe') -NoProfile -ExecutionPolicy Bypass -File "$($u.Dir)\scripts\ki.ps1" installieren -Konsole -Root $Root -Modell $same
            if ($LASTEXITCODE) { throw 'Das Update hat nicht geklappt. Die bisherige Version bleibt aktiv.' }
        }
        'zurueck' {
            $f = Join-Path $Root 'app\vorher.txt'; if (-not (Test-Path $f)) { Write-Host 'Es gibt keine frühere Version.'; return }
            $v = [IO.File]::ReadAllText($f).Trim(); $c = [IO.File]::ReadAllText((Join-Path $Root 'app\aktuell.txt')).Trim()
            Stop-AgentWindow $Root; Stop-Server $Root; Write-Text (Join-Path $Root 'app\aktuell.txt') $v; Write-Text $f $c; Write-Host "Version $v ist wieder aktiv."
        }
        'deinstallieren' {
            if (-not (Test-Path (Join-Path $Root 'app\aktuell.txt'))) { throw "Keine Installation in $Root." }
            $frage = "Gelöscht wird der ganze Ordner $Root samt Modellen und Chatverläufen des Coding-Agenten. Deine Projektordner bleiben."
            if ($env:KOLK_GUI) {
                Add-Type -AssemblyName System.Windows.Forms
                if (-not $Ja -and [Windows.Forms.MessageBox]::Show("$frage`n`nKolk wirklich entfernen?", 'Kolk entfernen', 'YesNo', 'Warning', 'Button2') -ne 'Yes') { return }
                try { Uninstall-Kolk $Root (-not $OhneVerknuepfungen) } catch { if ($Ja) { throw }; $null = [Windows.Forms.MessageBox]::Show("Nicht alles ließ sich entfernen. $($_.Exception.Message)", 'Kolk entfernen', 'OK', 'Error'); return }
                if (-not $Ja) { $null = [Windows.Forms.MessageBox]::Show('Kolk ist entfernt.', 'Kolk', 'OK', 'Information') }
                return
            }
            Write-Host $frage
            if (-not $Ja -and (Read-Host 'Zum Löschen LOESCHEN eingeben') -ne 'LOESCHEN') { return }
            Uninstall-Kolk $Root (-not $OhneVerknuepfungen); Write-Host 'Entfernt.'
        }
        default { 'Befehle: chat, code [-Ordner Pfad], terminal [-Ordner Pfad], stop, status, hardware, anpassen, update, zurueck, verwaltung, deinstallieren' }
    }
} catch {
    Write-Host ''; Write-Host "Fehler: $($_.Exception.Message)" -ForegroundColor Red
    if (-not $env:KOLK_GUI -and $Cmd -in 'chat', 'code', 'terminal', 'update' -and [Environment]::UserInteractive -and -not $Rest -and -not [Console]::IsInputRedirected) { $null = Read-Host 'Enter zum Schließen' }
    exit 1
}
