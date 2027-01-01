# Startet und überwacht den lokalen KI-Server.
function Get-State([string]$Root) { $f = Join-Path $Root 'state\server.json'; if (Test-Path $f) { try { return Read-Json $f } catch { } }; return $null }
function Get-Tuning([string]$Root) {
    $f = Join-Path $Root 'state\tuning.json'; $t = @{ level = 0; draft = $true; profile = '' }
    if (Test-Path $f) { try { $j = Read-Json $f; $t.level = [int]$j.level; $t.draft = [bool]$j.draft; $t.profile = "$($j.profile)" } catch { } }
    return $t
}
function Test-Health([int]$Port) {
    try { $r = [Net.WebRequest]::Create("http://127.0.0.1:$Port/health"); $r.Proxy = $null; $r.Timeout = 2500; $x = $r.GetResponse(); $c = [int]$x.StatusCode; $x.Close(); return $c -eq 200 } catch { return $false }
}
function Invoke-Local([int]$Port, [string]$Path, $Body = $null, [int]$TimeoutSec = 600) {
    $r = [Net.WebRequest]::Create("http://127.0.0.1:$Port$Path"); $r.Proxy = $null; $r.Timeout = $TimeoutSec * 1000; $r.ReadWriteTimeout = $TimeoutSec * 1000
    if ($Body) {
        $r.Method = 'POST'; $r.ContentType = 'application/json'; $b = [Text.Encoding]::UTF8.GetBytes(($Body | ConvertTo-Json -Depth 20 -Compress))
        $s = $r.GetRequestStream(); $s.Write($b, 0, $b.Length); $s.Close()
    }
    $x = $r.GetResponse(); $sr = New-Object IO.StreamReader($x.GetResponseStream(), [Text.Encoding]::UTF8)
    try { $sr.ReadToEnd() | ConvertFrom-Json } finally { $sr.Close(); $x.Close() }
}
function Get-OurProcess([string]$Root, [int]$Id) {
    if (-not $Id) { return $null }
    $p = Get-Process -Id $Id -ErrorAction SilentlyContinue
    if ($p -and $p.ProcessName -eq 'llama-server' -and "$($p.Path)".StartsWith($Root, 'OrdinalIgnoreCase')) { return $p }
    return $null
}
# Ein Prozess kann sich im selben Moment selbst beenden, dann meldet Windows "Zugriff verweigert".
function Stop-Proc($P) {
    if (-not $P) { return }
    try { $P.Kill() } catch { }
    try { if (-not $P.WaitForExit(15000)) { throw 'Der KI-Server lässt sich nicht beenden. Bitte den PC neu starten.' } } catch [InvalidOperationException] { } catch [ComponentModel.Win32Exception] { }
}
function Get-FreePort([int]$From = 18080, [int]$To = 18099) {
    foreach ($p in $From..$To) { try { $l = New-Object Net.Sockets.TcpListener([Net.IPAddress]::Loopback, $p); $l.Start(); $l.Stop(); return $p } catch { } }
    throw "Kein freier Port zwischen $From und $To."
}
function Get-Install([string]$AppDir) {
    $f = Join-Path $AppDir 'install.json'; if (-not (Test-Path $f)) { throw 'Noch nicht installiert. Bitte zuerst "Installieren.cmd" starten.' }
    Read-Json $f
}
function Start-Llama([string]$Root, $Install, $Plan, [int]$Port, [int]$RamGiB, [string]$LogName, [int]$Reserve = 700) {
    # Relative Pfade: so stören weder Leerzeichen noch Umlaute im Benutzernamen.
    $a = @('-m', "models/$($Install.profile.files[0].name)", '--alias', 'ki', '--host', '127.0.0.1', '--port', $Port, '-c', $Plan.Ctx, '-np', 1,
        '--fit', 'on', '--fit-target', $Reserve, '--cache-ram', [int][math]::Min(4096, $RamGiB * 1024 / 8), '--ctx-checkpoints', 8,
        '--cors-origins', 'localhost', '--sleep-idle-seconds', 1200, '--offline', '--log-file', "logs/$LogName")
    if ($Plan.CpuOnly) { $a += '--device', 'none' }
    if ($Plan.Draft) { $a += '--model-draft', "models/$($Install.profile.draft.name)", '-ngld', 99, '--spec-type', 'draft-dflash', '--spec-draft-n-max', 8 }
    if ($Install.profile.effort) { $a += '--reasoning-effort', $Install.profile.effort }
    $log = Join-Path $Root "logs\$LogName"; if (Test-Path $log) { Move-Item $log "$log.alt" -Force }
    $p = Start-Process (Join-Path $Root "runtime\$($Install.runtimeDir)\llama-server.exe") -ArgumentList $a -WorkingDirectory $Root -WindowStyle Hidden -PassThru
    $null = $p.Handle; return $p
}
function Wait-Healthy($Proc, [int]$Port, [string]$StopFile, [int]$Seconds = 900) {
    $t = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $t -and -not (Test-Path $StopFile)) { if ($Proc.HasExited) { return $false }; if (Test-Health $Port) { return $true }; Start-Sleep -Milliseconds 700 }
    Stop-Proc $Proc; return $false
}
# Läuft unsichtbar im Hintergrund. Stürzt der Server ab, startet er mit kleineren Werten neu.
function Start-Supervisor([string]$Root, [string]$AppDir) {
    $id = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash([Text.Encoding]::UTF8.GetBytes($Root.ToLower()))).Replace('-', '').Substring(0, 12)
    $mutex = New-Object Threading.Mutex($false, "Local\Kolk-$id")
    try { if (-not $mutex.WaitOne(0)) { return } } catch [Threading.AbandonedMutexException] { }
    $stateFile = Join-Path $Root 'state\server.json'; $tuneFile = Join-Path $Root 'state\tuning.json'; $stop = Join-Path $Root 'state\stop'
    try {
        if (Test-Path $stop) { Remove-Item $stop }
        $inst = Get-Install $AppDir; $hw = Get-Hardware; $tune = Get-Tuning $Root
        if ($tune.profile -ne $inst.profile.id) { $tune.level = 0; $tune.profile = $inst.profile.id }
        $old = Get-State $Root; if ($old) { $op = Get-OurProcess $Root $old.pid; Stop-Proc $op }
        $port = Get-FreePort; $crashes = 0
        while (-not (Test-Path $stop)) {
            $vram = if ($inst.runtime -eq 'cpu') { [pscustomobject]@{ Free = 0; Hidden = 0; Total = 0 } } else { Get-FreeVram (Join-Path $Root "runtime\$($inst.runtimeDir)") }
            $plan = Get-LaunchPlan $inst.profile $vram.Free (Get-FreeRamMiB) $tune.level $tune.draft
            if ($plan.GiveUp -or $crashes -ge 10) {
                Write-Json $stateFile @{ status = 'fehler'; supervisor = $PID; message = 'Das Modell passt nicht in den freien Speicher. Bitte andere Programme schließen oder im Assistenten ein kleineres Modell wählen.' }; return
            }
            Write-Json $stateFile @{ status = 'laedt'; supervisor = $PID; port = $port; ctx = $plan.Ctx }
            $p = Start-Llama $Root $inst $plan $port $hw.RamGiB 'server.log' (700 + $vram.Hidden)
            if (Wait-Healthy $p $port $stop) {
                $ctx = $plan.Ctx; try { $ctx = [int](Invoke-Local $port '/props' $null 20).default_generation_settings.n_ctx } catch { }
                Write-Json $tuneFile $tune
                Write-Json $stateFile @{ status = 'bereit'; supervisor = $PID; pid = $p.Id; port = $port; ctx = $ctx; level = $tune.level; draft = $plan.Draft; knapp = (-not $plan.OnGpu -and $vram.Total -ge $inst.profile.gpuMiB + 1200); model = $inst.profile.title; since = (Get-Date).ToString('s') }
                $up = Get-Date
                while (-not $p.WaitForExit(1000)) { if (Test-Path $stop) { Stop-Proc $p; break } }
                if (Test-Path $stop) { break }
                if (((Get-Date) - $up).TotalMinutes -gt 60) { $crashes = 0 }
            }
            if (Test-Path $stop) { break }
            $crashes++; $tune.level++; Write-Json $tuneFile $tune
            Add-Content (Join-Path $Root 'logs\ueberwachung.log') ("{0:s} Server beendet (Code {1}), neuer Versuch mit Stufe {2}" -f (Get-Date), $p.ExitCode, $tune.level) -Encoding UTF8
            Start-Sleep -Seconds 2
        }
        if (Test-Path $stateFile) { Remove-Item $stateFile }
    } catch {
        Write-Json $stateFile @{ status = 'fehler'; supervisor = $PID; message = "$($_.Exception.Message)" }
    } finally { if (Test-Path $stop) { Remove-Item $stop -ErrorAction SilentlyContinue }; $mutex.ReleaseMutex() }
}
function Start-Background([string]$Root, [string]$AppDir) {
    $ps = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
    Start-Process $ps -WindowStyle Hidden -WorkingDirectory $Root -ArgumentList @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$(Join-Path $AppDir 'scripts\ki.ps1')`"", 'serve', '-Root', "`"$Root`"")
}
function Confirm-Server([string]$Root, [string]$AppDir) {
    $s = Get-State $Root
    if ($s -and $s.status -eq 'bereit' -and (Get-OurProcess $Root $s.pid) -and (Test-Health $s.port)) { return $s }
    if ($s -and $s.status -eq 'fehler') { Remove-Item (Join-Path $Root 'state\server.json') }
    Start-Background $Root $AppDir
    $end = (Get-Date).AddMinutes(20); $seen = $false; $t0 = Get-Date
    while ((Get-Date) -lt $end) {
        Start-Sleep -Milliseconds 800; $s = Get-State $Root
        if ($s) { $seen = $true }
        if ($s -and $s.status -eq 'fehler') { throw $s.message }
        if ($s -and $s.status -eq 'bereit' -and (Get-OurProcess $Root $s.pid) -and (Test-Health $s.port)) { return $s }
        if (-not $seen -and ((Get-Date) - $t0).TotalSeconds -gt 60) { throw 'Der Hintergrunddienst startet nicht. Möglicherweise blockiert eine Firmenrichtlinie PowerShell-Skripte.' }
        Report ("Modell wird geladen ({0:N0} s)" -f ((Get-Date) - $t0).TotalSeconds) ([math]::Min(95, ((Get-Date) - $t0).TotalSeconds * 2))
    }
    throw 'Der KI-Server wurde nicht rechtzeitig bereit. Details: logs\server.log'
}
function Stop-Server([string]$Root) {
    $s = Get-State $Root; if (-not $s) { return }
    Write-Text (Join-Path $Root 'state\stop') '1'
    for ($i = 0; $i -lt 40 -and (Get-State $Root); $i++) { Start-Sleep -Milliseconds 500 }
    Stop-Proc (Get-OurProcess $Root $s.pid)
    foreach ($f in 'stop', 'server.json') { $f = Join-Path $Root "state\$f"; if (Test-Path $f) { Remove-Item $f } }
}
function Measure-Speed([int]$Port) {
    # Erst ein kurzer Probelauf. Nur wenn der PC schnell genug ist, folgt die genauere Messung.
    foreach ($n in 30, 300) {
        $r = Invoke-Local $Port '/v1/chat/completions' @{ model = 'ki'; max_tokens = $n; messages = @(@{ role = 'user'; content = 'Schreibe eine Python-Klasse LRUCache mit get und put und erkläre sie danach in zwei Sätzen auf Deutsch.' }) }
        $v = [math]::Round([double]$r.timings.predicted_per_second, 1); if ($v -lt 10) { break }
    }
    return $v
}
