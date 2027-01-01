# Installation und Update. Alles landet in einem Ordner im Benutzerprofil.
function Add-Msvc([string]$Whl, [string]$Dir) {
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $a = [IO.Compression.ZipFile]::OpenRead($Whl)
    try { foreach ($n in 'msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll') {
            $e = @($a.Entries | Where-Object { $_.Name -eq $n })[0]
            [IO.Compression.ZipFileExtensions]::ExtractToFile($e, (Join-Path $Dir $n), $true) } } finally { $a.Dispose() }
}
function Install-Unpacked([string]$Target, [string]$Exe, $Files, [string]$Cache, [string]$Pkg, $M, [bool]$Online, [string]$Label) {
    $mark = Join-Path $Target '.fertig'; $want = ($Files | ForEach-Object { $_.sha256 }) -join ','
    if ((Test-Path $mark) -and [IO.File]::ReadAllText($mark) -eq $want -and (Test-Path (Join-Path $Target $Exe))) { return }
    if (Test-Path $Target) { Remove-Item -LiteralPath $Target -Recurse -Force }
    $zips = @($Files | ForEach-Object { Get-Asset $_ $Cache $Pkg $M $Online })
    # Die Microsoft-Laufzeit liegt bei PyPI. Ist das gesperrt, reicht meist die Fassung, die Windows schon hat.
    $msvc = $null
    try { $msvc = Get-Asset $M.msvc $Cache $Pkg $M $Online }
    catch { if ($global:KI.Cancel -or @('msvcp140.dll', 'vcruntime140.dll', 'vcruntime140_1.dll' | Where-Object { -not (Test-Path (Join-Path $env:SystemRoot "System32\$_")) }).Count) { throw } }
    Report "$Label wird entpackt"
    $null = New-Item -ItemType Directory -Force $Target
    foreach ($z in $zips) { Expand-Zip $z $Target }
    if ($msvc) { Add-Msvc $msvc $Target }; Write-Text $mark $want
    foreach ($z in $zips) { Remove-Item -LiteralPath $z, "$z.ok" }
}
function Test-Exe([string]$Exe, [string]$Arg) {
    try { $o = & $Exe $Arg 2>&1 | Out-String; return @{ ok = ($LASTEXITCODE -eq 0); out = $o } } catch { return @{ ok = $false; out = "$($_.Exception.Message)" } }
}
function New-Shortcuts([string]$Root) {
    $sh = New-Object -ComObject WScript.Shell
    $menu = Join-Path ([Environment]::GetFolderPath('Programs')) 'Kolk'; $null = New-Item -ItemType Directory -Force $menu
    $desk = [Environment]::GetFolderPath('Desktop')
    $items = @(@('Kolk Chat', 'chat', 'shell32.dll,13'), @('Kolk Code', 'code', 'shell32.dll,2'), @('Kolk', '', ''))
    foreach ($i in $items) { foreach ($d in $menu, $desk) {
            $l = $sh.CreateShortcut((Join-Path $d "$($i[0]).lnk")); $l.TargetPath = Join-Path $Root 'Kolk.exe'; $l.Arguments = $i[1]; $l.WorkingDirectory = $Root; $l.WindowStyle = 1
            $l.IconLocation = if ($i[2]) { "$env:SystemRoot\System32\$($i[2])" } else { Join-Path $Root 'kolk.ico' }; $l.Save() } }
}
# Eintrag unter Windows-Einstellungen > Apps, nur für diesen Benutzer.
$script:AppKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Kolk'
function Register-App([string]$Root, [string]$Version) {
    $kb = [int]((Get-ChildItem -LiteralPath $Root -Recurse -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum / 1KB); $exe = Join-Path $Root 'Kolk.exe'
    $null = New-Item $AppKey -Force
    $v = @{ DisplayName = 'Kolk'; DisplayVersion = $Version; Publisher = 'MouseWerk'; DisplayIcon = (Join-Path $Root 'kolk.ico'); InstallLocation = $Root; URLInfoAbout = 'https://github.com/MouseWerk/kolk'
        UninstallString = "`"$exe`" deinstallieren"; QuietUninstallString = "`"$exe`" deinstallieren -Ja" }
    foreach ($k in $v.Keys) { Set-ItemProperty $AppKey $k $v[$k] }
    foreach ($k in 'NoModify', 'NoRepair') { Set-ItemProperty $AppKey $k 1 -Type DWord }; Set-ItemProperty $AppKey 'EstimatedSize' $kb -Type DWord
}
function Uninstall-Kolk([string]$Root, [bool]$Shortcuts) {
    Stop-AgentWindow $Root; Stop-Server $Root; Set-Location $env:TEMP
    if ($Shortcuts) {
        $m = Join-Path ([Environment]::GetFolderPath('Programs')) 'Kolk'; if (Test-Path $m) { Remove-Item -LiteralPath $m -Recurse }
        foreach ($n in 'Kolk', 'Kolk Chat', 'Kolk Code') { $l = Join-Path ([Environment]::GetFolderPath('Desktop')) "$n.lnk"; if (Test-Path $l) { Remove-Item -LiteralPath $l } }
        if ((Get-ItemProperty $AppKey -ErrorAction SilentlyContinue).InstallLocation -eq $Root) { Remove-Item $AppKey -Recurse }
    }
    # Kolk.exe und der Server geben ihre Dateien erst einen Moment nach dem Ende frei.
    foreach ($i in 1..10) { try { Remove-Item -LiteralPath $Root -Recurse -Force; return } catch { if ($i -eq 10) { throw }; Start-Sleep -Seconds 1 } }
}
function Write-Launchers([string]$Root, [string]$SourceScripts) {
    Copy-Item -LiteralPath (Join-Path $SourceScripts 'kolk.ico') -Destination $Root -Force
    # Kolk.exe kann gerade laufen. Überschreiben geht dann nicht, umbenennen schon.
    $exe = Join-Path $Root 'Kolk.exe'; $new = Join-Path $SourceScripts 'Kolk.exe'; Get-ChildItem -LiteralPath $Root -Filter 'Kolk.exe.alt*' | Remove-Item -ErrorAction SilentlyContinue
    if (-not (Test-Path $exe) -or (Get-FileHash $exe).Hash -ne (Get-FileHash $new).Hash) { if (Test-Path $exe) { Move-Item $exe "$exe.alt$PID" -Force }; Copy-Item -LiteralPath $new $exe; Unblock-File $exe }
    foreach ($n in 'Kolk', 'Kolk Chat', 'Kolk Code') { $f = Join-Path $Root "$n.cmd"; if (Test-Path $f) { Remove-Item -LiteralPath $f } }
    foreach ($x in @(@('Kolk Code im Terminal', 'terminal'), @('Kolk stoppen', 'stop'), @('Kolk aktualisieren', 'update'), @('Kolk deinstallieren', 'deinstallieren'))) {
        $c = "@echo off`r`nsetlocal`r`nset /p V=<`"%~dp0app\aktuell.txt`"`r`n`"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe`" -NoProfile -ExecutionPolicy Bypass -File `"%~dp0app\%V%\scripts\ki.ps1`" $($x[1]) %*`r`n"
        [IO.File]::WriteAllText((Join-Path $Root "$($x[0]).cmd"), $c, [Text.Encoding]::ASCII)
    }
}
function Remove-Unused([string]$Root, [string[]]$KeepVersions) {
    $dirs = @{ runtime = @(); agent = @(); models = @() }
    foreach ($v in $KeepVersions) {
        $f = Join-Path $Root "app\$v\install.json"; if (-not (Test-Path $f)) { continue }; $i = Read-Json $f
        $dirs.runtime += $i.runtimeDir; $dirs.agent += $i.agentDir; $dirs.models += @($i.profile.files | ForEach-Object { $_.name; "$($_.name).ok" })
        if ($i.profile.draft) { $dirs.models += $i.profile.draft.name, "$($i.profile.draft.name).ok" }
    }
    foreach ($k in $dirs.Keys) { foreach ($e in @(Get-ChildItem (Join-Path $Root $k) -ErrorAction SilentlyContinue)) { if ($dirs[$k] -notcontains $e.Name -and $e.Name -notlike '*.part') { Remove-Item -LiteralPath $e.FullName -Recurse -Force } } }
    foreach ($e in @(Get-ChildItem (Join-Path $Root 'app') -Directory)) { if ($KeepVersions -notcontains $e.Name) { Remove-Item -LiteralPath $e.FullName -Recurse -Force } }
}
function Install-Kolk([string]$Root, [string]$SourceDir, [string]$ProfileId = '', [bool]$Online = $true, [bool]$Shortcuts = $true) {
    $m = Read-Json (Join-Path $SourceDir 'manifest.json'); $pkg = Join-Path $SourceDir 'payload'; $Root = [IO.Path]::GetFullPath($Root)
    if ($env:PROCESSOR_ARCHITECTURE -ne 'AMD64') { throw "Dieser PC hat einen $($env:PROCESSOR_ARCHITECTURE)-Prozessor. Unterstützt wird bisher nur x64 (Intel/AMD)." }
    Report 'Hardware wird geprüft'; $hw = Get-Hardware
    $prof = if ($ProfileId) { @($m.profiles | Where-Object { $_.id -eq $ProfileId })[0] } else { Select-Profile $m $hw }
    if (-not $prof) { throw 'Dieser PC hat zu wenig Arbeitsspeicher. Nötig sind mindestens 8 GB RAM.' }
    foreach ($d in 'app', 'runtime', 'agent', 'models', 'state', 'logs', 'cache') { $null = New-Item -ItemType Directory -Force (Join-Path $Root $d) }
    Restore-Proxy $Root; Save-Proxy $Root
    Stop-AgentWindow $Root; Stop-Server $Root
    $cache = Join-Path $Root 'cache'

    $global:KI.Phase = 1; $rt = $null; $why = @(); $load = ''; $ran = $false
    foreach ($name in (Get-RuntimeOrder $hw)) {
        $r = $m.runtimes.$name; $dir = Join-Path $Root "runtime\$($r.dir)"
        try { Install-Unpacked $dir 'llama-server.exe' @($r.files) $cache (Join-Path $pkg 'runtime') $m $Online $r.title }
        catch { if ($global:KI.Cancel) { throw }; $load = $_.Exception.Message; $why += "${name}: $load"; continue }
        $ran = $true
        $t = Test-Exe (Join-Path $dir 'llama-server.exe') '--list-devices'
        if ($t.ok -and ($name -eq 'cpu' -or $t.out -match 'MiB free')) { $rt = @{ name = $name; dir = $r.dir }; break }
        $why += "${name}: startet nicht oder findet keine Grafikkarte. $($t.out.Trim())"
    }
    if (-not $rt -and -not $ran) { throw "Das KI-Programm ließ sich nicht laden.`n$load" }
    if (-not $rt) { throw "Kein KI-Programm ließ sich starten. Häufigster Grund: Die Firma erlaubt keine Programme aus dem Benutzerordner (AppLocker). Dann muss die IT den Ordner $Root freigeben.`n$($why -join "`n")" }

    $agentDir = $null; $ran = $false
    foreach ($v in 'standard', 'baseline') {
        $a = $m.agent.$v; $dir = Join-Path $Root "agent\$($a.dir)"
        try { Install-Unpacked $dir 'opencode.exe' @($a) $cache (Join-Path $pkg 'runtime') $m $Online $m.agent.title } catch { if ($global:KI.Cancel) { throw }; $load = $_.Exception.Message; $why += "$v`: $load"; continue }
        $ran = $true
        Set-AgentEnv $Root; $t = Test-Exe (Join-Path $dir 'opencode.exe') '--version'; if ($t.ok) { $agentDir = $a.dir; break }; $why += "OpenCode ${v}: $($t.out.Trim())"
    }
    if (-not $agentDir -and -not $ran) { throw "Der Coding-Agent ließ sich nicht laden.`n$load" }
    if (-not $agentDir) { throw "Der Coding-Agent ließ sich nicht starten.`n$($why -join "`n")" }

    $global:KI.Phase = 2; $prof = Resolve-Profile $prof @((Join-Path $Root 'models'), (Join-Path $pkg 'models')) $m $Online
    foreach ($f in @($prof.files) + @($prof.draft)) { if ($f) { $null = Get-Asset $f (Join-Path $Root 'models') (Join-Path $pkg 'models') $m $Online } }

    $global:KI.Phase = 3; Report 'Programmdateien werden eingerichtet'
    $ver = $m.version; $app = Join-Path $Root "app\$ver"; $cur = Join-Path $Root 'app\aktuell.txt'
    $prev = if (Test-Path $cur) { [IO.File]::ReadAllText($cur).Trim() } else { '' }
    if ([IO.Path]::GetFullPath($SourceDir).TrimEnd('\') -ne $app) {
        $null = New-Item -ItemType Directory -Force (Join-Path $app 'scripts')
        Copy-Item (Join-Path $SourceDir 'manifest.json') $app -Force; Copy-Item (Join-Path $SourceDir 'scripts\*') (Join-Path $app 'scripts') -Force; Copy-Item (Join-Path $SourceDir 'opencode') $app -Recurse -Force
        Get-ChildItem $app -Recurse -File | Unblock-File
    }
    $backup = if (Test-Path "$app\install.json") { [IO.File]::ReadAllText("$app\install.json") } else { $null }
    $info = [ordered]@{ version = $ver; installed = (Get-Date).ToString('s'); runtime = $rt.name; runtimeDir = $rt.dir; agentDir = $agentDir; profile = $prof; hardware = $hw; notes = $why }
    Write-Json "$app\install.json" $info
    $tune = Join-Path $Root 'state\tuning.json'; if (Test-Path $tune) { Remove-Item $tune }

    try {
        Report 'Modell wird zum ersten Mal gestartet'
        $s = Confirm-Server $Root $app; Report 'Geschwindigkeit wird gemessen'; $tps = Measure-Speed $s.port
        if ($s.draft) {
            # Das Turbo-Modell hilft nicht auf jedem PC. Nur behalten, wenn es wirklich schneller ist.
            Stop-Server $Root; Write-Json $tune @{ level = 0; draft = $false; profile = $prof.id }
            Report 'Vergleich ohne Turbo-Modell'; $s2 = Confirm-Server $Root $app; $tps2 = Measure-Speed $s2.port
            if ($tps -gt $tps2 * 1.1) { Stop-Server $Root; Write-Json $tune @{ level = 0; draft = $true; profile = $prof.id }; $s = Confirm-Server $Root $app } else { $tps = $tps2; $s = $s2 }
        }
    } catch { Stop-Server $Root; if ($backup) { Write-Text "$app\install.json" $backup }; throw }
    $info.speed = $tps; $info.ctx = $s.ctx; Write-Json "$app\install.json" $info

    if ($prev -and $prev -ne $ver) { Write-Text (Join-Path $Root 'app\vorher.txt') $prev }
    Write-Text $cur $ver; Write-Launchers $Root (Join-Path $app 'scripts')
    if ($Shortcuts) { New-Shortcuts $Root }
    $before = Join-Path $Root 'app\vorher.txt'; $keep = @($ver); if (Test-Path $before) { $keep += [IO.File]::ReadAllText($before).Trim() }
    Remove-Unused $Root $keep
    if ($Shortcuts) { Register-App $Root $ver }
    Report 'Fertig' 100
    return [pscustomobject]@{ Version = $ver; Model = $prof.title; Runtime = $rt.name; Ctx = $s.ctx; Speed = $tps; Port = $s.port; Root = $Root; Draft = $s.draft }
}
function Get-Update([string]$Root, [string]$AppDir) {
    $m = Read-Json (Join-Path $AppDir 'manifest.json'); $tmp = Join-Path $Root 'cache\update'
    if (Test-Path $tmp) { Remove-Item -LiteralPath $tmp -Recurse -Force }; $null = New-Item -ItemType Directory -Force $tmp
    Restore-Proxy $Root; Report 'Suche nach Updates'
    Invoke-Download "https://raw.githubusercontent.com/$($m.repo)/$($m.branch)/manifest.json" "$tmp\manifest.json" 0 'Versionsliste'
    $new = Read-Json "$tmp\manifest.json"
    if ([version]$new.version -le [version]$m.version) { return $null }
    Invoke-Download "https://codeload.github.com/$($m.repo)/zip/refs/tags/v$($new.version)" "$tmp\repo.zip" 0 "Version $($new.version)"
    Expand-Zip "$tmp\repo.zip" "$tmp\neu"
    $dir = @(Get-ChildItem "$tmp\neu" -Directory)[0].FullName
    if ((Read-Json "$dir\manifest.json").version -ne $new.version) { throw 'Das Update-Paket passt nicht zur angekündigten Version.' }
    return [pscustomobject]@{ Version = $new.version; Dir = $dir }
}

# Offline-Paket für einen anderen PC: Setup-Datei oder Skripte, dazu alle Programme und die gewählten Modelle.
function New-Package([string]$Ziel, $Profiles) {
    $m = Get-Manifest; $rtDir = Join-Path $Ziel 'payload\runtime'; $mDir = Join-Path $Ziel 'payload\models'; $null = New-Item -ItemType Directory -Force $rtDir, $mDir
    $setup = $env:KOLK_SETUP; $global:KI.Phase = 1
    if ($setup -and (Test-Path -LiteralPath $setup)) { if ((Split-Path $setup) -ne $Ziel.TrimEnd('\')) { Report 'Setup-Datei wird kopiert'; Copy-Item -LiteralPath $setup $Ziel -Force }; $start = Split-Path -Leaf $setup }
    else { $start = 'Installieren.cmd'; if ($Ziel.TrimEnd('\') -ne $AppDir) { foreach ($f in 'scripts', 'opencode', 'manifest.json', 'Installieren.cmd', 'README.md', 'LICENSE', 'LIZENZEN.md') { Copy-Item (Join-Path $AppDir $f) $Ziel -Recurse -Force } } }
    foreach ($f in @($m.runtimes.PSObject.Properties | ForEach-Object { $_.Value.files }) + @($m.msvc, $m.agent.standard, $m.agent.baseline)) { $null = Get-Asset $f $rtDir (Join-Path $AppDir 'payload\runtime') $m }
    $root = [IO.Path]::GetPathRoot($Ziel); $fat = $root -notlike '\\*' -and (New-Object IO.DriveInfo $root).DriveFormat -eq 'FAT32'; $seen = @{}; $global:KI.Phase = 2
    foreach ($p in $Profiles) { $p = Resolve-Profile $p @($mDir, (Join-Path $AppDir 'payload\models')) $m $true; foreach ($f in @($p.files) + @($p.draft)) {
            if (-not $f -or $seen[$f.name]) { continue }; $seen[$f.name] = 1
            if ($fat -and $f.size -ge 4GB) {
                # FAT32 kann keine Dateien ab 4 GB: erst lokal laden, dann in Teilen ablegen.
                $src = Get-Asset $f (Join-Path $AppDir 'payload\models') '' $m; Split-Asset $src $f $mDir $m.partSize
            } else { $null = Get-Asset $f $mDir (Join-Path $AppDir 'payload\models') $m }
        } }
    return $start
}
