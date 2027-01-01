# Richtet OpenCode so ein, dass es nur das lokale Modell benutzt, und startet es.
function Write-AgentConfig([string]$Root, $State, $Profile) {
    $ctx = [int]$State.ctx; $out = [int][math]::Min(16384, $ctx / 4)
    $cfg = [ordered]@{
        '$schema' = 'https://opencode.ai/config.json'
        model = 'lokal/ki'
        update = 'disable'
        websearch = $false
        providers = @{ lokal = [ordered]@{
                name = 'Lokale KI'; package = '@opencode/ai/providers/openai-compatible'
                settings = @{ baseURL = "http://127.0.0.1:$($State.port)/v1"; apiKey = 'lokal' }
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
    if ($Profile.efforts) {
        $cfg.providers.lokal.models.ki.variants = @($Profile.efforts | ForEach-Object { @{ id = $_; body = @{ reasoning_effort = $_ } } })
        $cfg.agents.compaction = @{ model = 'lokal/ki#low' }
    }
    $dir = Join-Path $Root 'agent-daten\config\opencode'; $null = New-Item -ItemType Directory -Force $dir
    Write-Json (Join-Path $dir 'opencode.json') $cfg
    $md = Join-Path $dir 'AGENTS.md'
    if (-not (Test-Path $md)) { Write-Text $md "Antworte auf Deutsch, außer der Nutzer schreibt in einer anderen Sprache.`nDer Rechner ist offline: keine Downloads und keine Paketinstallation aus dem Internet einplanen.`nLies große Dateien abschnittsweise und suche gezielt, statt alles auf einmal zu laden.`n" }
}
function Set-AgentEnv([string]$Root) {
    $d = Join-Path $Root 'agent-daten'
    $env:XDG_CONFIG_HOME = "$d\config"; $env:XDG_DATA_HOME = "$d\data"; $env:XDG_CACHE_HOME = "$d\cache"; $env:XDG_STATE_HOME = "$d\state"
    $env:OPENCODE_DISABLE_MODELS_FETCH = '1'; $env:OPENCODE_DISABLE_AUTOUPDATE = '1'; $env:OPENCODE_DISABLE_FREE_MODELS = '1'
    $env:OPENCODE_DISABLE_CLAUDE_CODE = '1'; $env:NO_PROXY = '127.0.0.1,localhost'
}
function Start-Agent([string]$Root, [string]$AppDir, [string]$Folder, [string[]]$Rest) {
    $inst = Get-Install $AppDir; $state = Confirm-Server $Root $AppDir
    Write-AgentConfig $Root $state $inst.profile; Set-AgentEnv $Root
    $exe = Join-Path $Root "agent\$($inst.agentDir)\opencode.exe"
    if ($Folder) { Set-Location -LiteralPath $Folder }
    if ($global:KI.Last -eq 'p') { Write-Host '' }
    if ($Rest) { & $exe @Rest } else { & $exe --standalone }
}
function Select-Folder {
    Add-Type -AssemblyName System.Windows.Forms
    $d = New-Object Windows.Forms.FolderBrowserDialog; $d.Description = 'In welchem Projektordner soll die KI arbeiten?'
    if ($d.ShowDialog() -eq 'OK') { return $d.SelectedPath }
    return $null
}
