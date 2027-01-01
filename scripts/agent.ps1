# Richtet OpenCode so ein, dass es nur das lokale Modell benutzt, und startet es.
function Write-AgentConfig([string]$Root, $State, $Profile) {
    $ctx = [int]$State.ctx; $out = [int][math]::Min(16384, $ctx / 4)
    $cfg = [ordered]@{
        '$schema' = 'https://opencode.ai/config.json'
        model = 'lokal/ki'
        update = 'disable'
        websearch = $false
        share = 'disabled'
        automations = $false
        warming = $false
        experimental = @{ subagent_depth = 1 }
        providers = @{ lokal = [ordered]@{
                name = 'Lokale KI'; package = '@opencode/ai/providers/openai-compatible'
                # Ohne Grafikkarte kann das Einlesen großer Dateien lange dauern. Zu kurze Grenzen würden die Anfrage doppelt stellen.
                settings = @{ baseURL = "http://127.0.0.1:$($State.port)/v1"; apiKey = 'lokal'; headerTimeout = 3600000; chunkTimeout = 3600000 }
                models = @{ ki = [ordered]@{
                        name = $Profile.title; modelID = 'ki'
                        capabilities = @{ tools = $true; input = @('text'); output = @('text') }
                        limit = @{ context = $ctx; input = $ctx - $out; output = $out } } } } }
        # Der automatische Sitzungstitel würde ein großes Modell lange blockieren, bevor die eigentliche Arbeit beginnt.
        agents = @{ title = @{ disabled = $true } }
        policies = @(
            @{ action = 'provider.use'; resource = '*'; effect = 'deny' }, @{ action = 'provider.use'; resource = 'lokal'; effect = 'allow' },
            @{ action = 'websearch.use'; resource = '*'; effect = 'deny' }, @{ action = 'experimental.server.pair'; resource = '*'; effect = 'deny' })
        permissions = @(
            @{ action = 'edit'; resource = '*'; effect = 'ask' }, @{ action = 'shell'; resource = '*'; effect = 'ask' },
            @{ action = 'shell'; resource = 'git status *'; effect = 'allow' }, @{ action = 'shell'; resource = 'git diff *'; effect = 'allow' }, @{ action = 'shell'; resource = 'git log *'; effect = 'allow' },
            @{ action = 'external_directory'; resource = '*'; effect = 'ask' }, @{ action = 'webfetch'; resource = '*'; effect = 'deny' })
        compaction = @{ auto = $true; background = $false; keep = @{ tokens = [int][math]::Min(15000, $ctx / 8) }; buffer = '20%' }
        tool_output = @{ max_lines = 1500; max_bytes = [int][math]::Min(51200, $ctx * 0.6) }
    }
    # Helfer-Agenten brauchen ein eigenes Gedächtnis. Bei wenig Platz bremsen sie nur.
    if ($ctx -lt 65536) { $cfg.permissions += @{ action = 'subagent'; resource = '*'; effect = 'deny' } }
    if ($Profile.efforts) {
        $cfg.providers.lokal.models.ki.variants = @($Profile.efforts | ForEach-Object { @{ id = $_; body = @{ reasoning_effort = $_ } } })
        $cfg.agents.compaction = @{ model = 'lokal/ki#low' }
    }
    $dir = Join-Path $Root 'agent-daten\config\opencode'; $null = New-Item -ItemType Directory -Force $dir
    Write-Json (Join-Path $dir 'opencode.json') $cfg
    # Farbschema und Befehle kommen mit. Eine eigene cli.json bleibt unangetastet.
    $src = Join-Path (Split-Path $PSScriptRoot) 'opencode'
    foreach ($sub in 'themes', 'commands') {
        $to = Join-Path $dir $sub; $null = New-Item -ItemType Directory -Force $to
        foreach ($f in Get-ChildItem -LiteralPath (Join-Path $src $sub) -File) { Copy-Item -LiteralPath $f.FullName -Destination $to -Force }
    }
    $cli = Join-Path $dir 'cli.json'; if (-not (Test-Path $cli)) { Copy-Item -LiteralPath (Join-Path $src 'cli.json') -Destination $cli }
    $md = Join-Path $dir 'AGENTS.md'
    if (-not (Test-Path $md)) { Write-Text $md "Antworte auf Deutsch, außer der Nutzer schreibt in einer anderen Sprache.`nDer Rechner ist offline: keine Downloads und keine Paketinstallation aus dem Internet einplanen.`nLies große Dateien abschnittsweise und suche gezielt, statt alles auf einmal zu laden.`n" }
}
function Set-AgentEnv([string]$Root) {
    $d = Join-Path $Root 'agent-daten'
    $env:XDG_CONFIG_HOME = "$d\config"; $env:XDG_DATA_HOME = "$d\data"; $env:XDG_CACHE_HOME = "$d\cache"; $env:XDG_STATE_HOME = "$d\state"
    $env:OPENCODE_DISABLE_MODELS_FETCH = '1'; $env:OPENCODE_DISABLE_AUTOUPDATE = '1'; $env:OPENCODE_DISABLE_FREE_MODELS = '1'
    $env:OPENCODE_DISABLE_CLAUDE_CODE = '1'; $env:NO_PROXY = (@('127.0.0.1', 'localhost') + @("$env:NO_PROXY" -split ',' | Where-Object { $_ -and $_ -notin '127.0.0.1', 'localhost' })) -join ','
}
function Start-Agent([string]$Root, [string]$AppDir, [string]$Folder, [string[]]$Rest) {
    $inst = Get-Install $AppDir; $state = Confirm-Server $Root $AppDir
    Write-AgentConfig $Root $state $inst.profile; Set-AgentEnv $Root
    $exe = Join-Path $Root "agent\$($inst.agentDir)\opencode.exe"
    if ($Folder) { Set-Location -LiteralPath $Folder }
    if ($global:KI.Last -eq 'p') { Write-Host '' }
    if ($Rest) { & $exe @Rest } else { & $exe --standalone }
}
# ---------------------------------------------------------------- Fenster statt Terminal
# OpenCode bringt seine Oberfläche mit. Sie läuft nur auf 127.0.0.1 und ist mit einem zufälligen Passwort geschützt.
function Get-AgentWindow([string]$Root) {
    $f = Join-Path $Root 'state\fenster.json'; if (-not (Test-Path $f)) { return $null }
    try { $j = Read-Json $f } catch { return $null }
    $p = Get-Process -Id $j.pid -ErrorAction SilentlyContinue
    if ($p -and $p.ProcessName -eq 'opencode' -and "$($p.Path)".StartsWith($Root, 'OrdinalIgnoreCase')) { return $j }
    return $null
}
function Stop-AgentWindow([string]$Root) {
    $w = Get-AgentWindow $Root; if ($w) { Stop-Proc (Get-Process -Id $w.pid -ErrorAction SilentlyContinue) }
    $f = Join-Path $Root 'state\fenster.json'; if (Test-Path $f) { Remove-Item $f }
}
function Test-Page([int]$Port) {
    try { $r = [Net.WebRequest]::Create("http://127.0.0.1:$Port/"); $r.Proxy = $null; $r.Timeout = 2500; $x = $r.GetResponse(); $c = [int]$x.StatusCode; $x.Close(); return $c -eq 200 } catch { return $false }
}
function Find-AppBrowser {
    foreach ($exe in 'msedge.exe', 'chrome.exe') { foreach ($h in 'HKCU:', 'HKLM:') {
            $k = "$h\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\$exe"
            if (Test-Path $k) { $p = "$((Get-Item $k).GetValue(''))".Trim('"'); if ($p -and (Test-Path -LiteralPath $p)) { return $p } } } }
    return $null
}
function Start-AgentWindow([string]$Root, [string]$AppDir, [string]$Folder, [bool]$Open = $true) {
    $inst = Get-Install $AppDir; $state = Confirm-Server $Root $AppDir; $w = Get-AgentWindow $Root
    if ($w -and ($w.llm -ne $state.port -or $w.ctx -ne $state.ctx -or $w.folder -ne $Folder)) { Stop-AgentWindow $Root; $w = $null }
    if (-not $w) {
        Report 'Oberfläche wird gestartet'
        Write-AgentConfig $Root $state $inst.profile; Set-AgentEnv $Root
        $b = New-Object byte[] 24; $rng = [Security.Cryptography.RandomNumberGenerator]::Create(); $rng.GetBytes($b); $pw = [BitConverter]::ToString($b).Replace('-', '').ToLower()
        $port = Get-FreePort 18140 18159; $env:OPENCODE_SERVER_PASSWORD = $pw
        try { $p = Start-Process (Join-Path $Root "agent\$($inst.agentDir)\opencode.exe") -ArgumentList 'serve', '--hostname', '127.0.0.1', '--port', $port -WorkingDirectory $Folder -WindowStyle Hidden -PassThru } finally { $env:OPENCODE_SERVER_PASSWORD = $null }
        $null = $p.Handle; $end = (Get-Date).AddSeconds(90)
        while (-not (Test-Page $port)) {
            if ($p.HasExited -or (Get-Date) -gt $end) { Stop-Proc $p; throw 'Die Oberfläche des Coding-Agenten startet nicht. "KI Code im Terminal" geht trotzdem.' }
            Start-Sleep -Milliseconds 300
        }
        $w = [pscustomobject]@{ pid = $p.Id; port = $port; password = $pw; llm = $state.port; ctx = $state.ctx; folder = $Folder }
        Write-Json (Join-Path $Root 'state\fenster.json') $w
    }
    if ($global:KI.Last -eq 'p') { Write-Host '' }
    if (-not $Open) { return $w }
    $url = "http://127.0.0.1:$($w.port)/#token=$($w.password)"; $exe = Find-AppBrowser
    if (-not $exe) { Start-Process $url; return }
    $data = Join-Path $Root 'agent-daten\fenster'
    # Neues Browserprofil: das dunkelblaue Thema ist schon gewählt. In den Einstellungen lässt es sich ändern.
    $ls = Join-Path $data 'Default\Local Storage\leveldb'; $seed = Join-Path $AppDir 'opencode\fenster'
    if (-not (Test-Path -LiteralPath $ls) -and (Test-Path -LiteralPath $seed)) { $null = New-Item -ItemType Directory -Force $ls; Get-ChildItem -LiteralPath $seed -File | Copy-Item -Destination $ls }
    $e = Start-Process $exe -ArgumentList "--app=`"$url`"", "--user-data-dir=`"$data`"", '--no-first-run', '--no-default-browser-check', '--disable-background-mode', '--window-size=1280,860' -PassThru
    # Ein unsichtbarer Wächter beendet den Dienst, sobald das Fenster zu ist.
    Start-Process (Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe') -WindowStyle Hidden -ArgumentList '-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$(Join-Path $AppDir 'scripts\ki.ps1')`"", 'waechter', '-Root', "`"$Root`"", '-Fenster', $e.Id, '-Dienst', $w.pid
}
function Watch-AgentWindow([string]$Root, [int]$WindowId, [int]$ServiceId) {
    $t = Get-Date; $p = Get-Process -Id $WindowId -ErrorAction SilentlyContinue
    if ($p) { $p.WaitForExit() }
    # Sofort beendet heißt: Es war schon ein Fenster offen, das den Aufruf übernommen hat. Dessen Wächter läuft noch.
    if (((Get-Date) - $t).TotalSeconds -lt 8) { return }
    $w = Get-AgentWindow $Root; if ($w -and $w.pid -eq $ServiceId) { Stop-AgentWindow $Root }
}
function Get-LastFolder([string]$Root) {
    $f = Join-Path $Root 'state\ordner.txt'; if (Test-Path $f) { $d = [IO.File]::ReadAllText($f).Trim(); if ($d -and (Test-Path -LiteralPath $d)) { return $d } }
    return $null
}
function Select-Folder {
    Add-Type -AssemblyName System.Windows.Forms
    $d = New-Object Windows.Forms.FolderBrowserDialog; $d.Description = 'In welchem Projektordner soll die KI arbeiten?'
    if ($d.ShowDialog() -eq 'OK') { return $d.SelectedPath }
    return $null
}
