# Gemeinsame Funktionen. Läuft mit Windows PowerShell 5.1, ohne Admin-Rechte.
# Aus PowerShell 7 heraus gestartet, zeigt der Modulpfad auf dessen Module. Windows PowerShell fände dann eigene Befehle nicht.
if ($PSVersionTable.PSEdition -ne 'Core') { $env:PSModulePath = (@("$PSHOME\Modules") + @("$env:PSModulePath" -split ';' | Where-Object { $_ -and $_ -notmatch '\\PowerShell\\(7|Modules)' -and $_ -ne "$PSHOME\Modules" })) -join ';' }
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$script:AppDir = Split-Path -Parent $PSScriptRoot
if (-not $global:KI) { $global:KI = [hashtable]::Synchronized(@{ Text = ''; Pct = -1; Console = $true; Last = ''; Cancel = $false }) }

function Report([string]$Text, [double]$Pct = -1, $Load = $null) {
    $global:KI.Text = $Text; $global:KI.Pct = $Pct; $global:KI.Load = $Load
    if ($global:KI.Cancel) { throw 'Vom Benutzer abgebrochen.' }
    if ($global:KI.Console) {
        if ($Pct -ge 0) { Write-Host ("`r  {0,3:N0} %  {1}" -f $Pct, $Text).PadRight(100) -NoNewline; $global:KI.Last = 'p' }
        elseif ($Text -ne $global:KI.Last) { if ($global:KI.Last -eq 'p') { Write-Host '' }; Write-Host "> $Text"; $global:KI.Last = $Text }
    }
}

function Read-Json([string]$Path) { [IO.File]::ReadAllText($Path, [Text.Encoding]::UTF8) | ConvertFrom-Json }
function Write-Text([string]$Path, [string]$Text) {
    $tmp = "$Path.tmp"; [IO.File]::WriteAllText($tmp, $Text, (New-Object Text.UTF8Encoding $false))
    Move-Item -LiteralPath $tmp -Destination $Path -Force
}
function Write-Json([string]$Path, $Object) { Write-Text $Path ($Object | ConvertTo-Json -Depth 20) }
function Get-Manifest { Read-Json (Join-Path $script:AppDir 'manifest.json') }
function Get-DefaultRoot { Join-Path $env:LOCALAPPDATA 'Kolk' }

# ---------------------------------------------------------------- Hardware
function Get-Hardware {
    $gpus = @()
    $class = 'HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}'
    foreach ($k in @(Get-ChildItem $class -ErrorAction SilentlyContinue)) {
        $p = Get-ItemProperty $k.PSPath -ErrorAction SilentlyContinue
        if (-not $p.DriverDesc -or "$($p.MatchingDeviceId)" -notmatch '^pci\\ven_([0-9a-f]{4})') { continue }
        $vendor = switch ($Matches[1]) { '10de' { 'NVIDIA' } '1002' { 'AMD' } '8086' { 'Intel' } default { 'Andere' } }
        $mem = $p.'HardwareInformation.qwMemorySize'
        if ($mem -is [byte[]]) { $mem = [BitConverter]::ToInt64($mem, 0) }
        $gpus += [pscustomobject]@{ Name = $p.DriverDesc; Vendor = $vendor; VramMiB = [int]([double]$mem / 1MB) }
    }
    $smi = Join-Path $env:SystemRoot 'System32\nvidia-smi.exe'
    if (Test-Path $smi) {
        try {
            $rows = @(& $smi --query-gpu=name,memory.total --format=csv,noheader,nounits 2>$null)
            if ($LASTEXITCODE -eq 0 -and $rows.Count) {
                $gpus = @($gpus | Where-Object { $_.Vendor -ne 'NVIDIA' })
                foreach ($r in $rows) { $c = $r -split ','; $gpus += [pscustomobject]@{ Name = $c[0].Trim(); Vendor = 'NVIDIA'; VramMiB = [int]$c[1].Trim() } }
            }
        } catch { }
    }
    $os = Get-CimInstance Win32_OperatingSystem
    $cpu = @(Get-CimInstance Win32_Processor)[0]
    [pscustomobject]@{
        Gpus = @($gpus | Sort-Object VramMiB -Descending)
        RamGiB = [math]::Round($os.TotalVisibleMemorySize / 1MB, 1)
        Cpu = $cpu.Name.Trim(); Cores = [int]$cpu.NumberOfCores
        Arch = $env:PROCESSOR_ARCHITECTURE
    }
}
function Get-FreeRamMiB { [int]((Get-CimInstance Win32_OperatingSystem).FreePhysicalMemory / 1KB) }
# Ab 3,5 GB eigenem Speicher zählt eine Karte; kleinere Chips (Office-Grafik) bremsen eher.
function Get-MainGpu($Hw) { @($Hw.Gpus | Where-Object { $_.VramMiB -ge 3500 })[0] }

function Select-Profile($Manifest, $Hw) {
    $gpu = Get-MainGpu $Hw
    $vram = if ($gpu) { $gpu.VramMiB } else { 0 }
    foreach ($p in $Manifest.profiles) {
        if ($p.minVramMiB -le $vram -and $p.minRamGiB -le $Hw.RamGiB) { return $p }
    }
    return $null
}
# ---------------------------------------------------------------- Modellquelle
function Test-InDir($File, [string[]]$Dirs, [long]$PartSize) {
    foreach ($d in @($Dirs) + @(Get-PackageDirs '')) {
        if (-not $d) { continue }
        if (Test-Path -LiteralPath (Join-Path $d $File.name)) { return $true }
        if (@(Get-PartNames $File $PartSize | Where-Object { -not (Test-Path -LiteralPath (Join-Path $d $_)) }).Count -eq 0) { return $true }
    }
    return $false
}
function Test-ProfileReady($Profile, [string[]]$Dirs, $Manifest) {
    foreach ($f in @($Profile.files) + @($Profile.draft)) { if ($f -and -not (Test-InDir $f $Dirs $Manifest.partSize)) { return $false } }
    return $true
}
# Holt nur die ersten vier Bytes. Eine Sperrseite der Firma fällt so auch dann auf, wenn sie als normale Seite ankommt.
function Test-ModelUrl([string]$Url) {
    $t = [IO.Path]::GetTempFileName()
    try {
        $argv = @('-sL', '--fail', '--ssl-revoke-best-effort', '--connect-timeout', '8', '--max-time', '20', '--max-filesize', '100000', '-r', '0-3', '-o', "`"$t`"") + (Get-ProxyArgs $Url) + @("`"$Url`"")
        $p = Start-Process (Join-Path $env:SystemRoot 'System32\curl.exe') -ArgumentList $argv -PassThru -WindowStyle Hidden; $null = $p.Handle; $p.WaitForExit()
        $b = [IO.File]::ReadAllBytes($t); return $p.ExitCode -eq 0 -and $b.Length -ge 4 -and [Text.Encoding]::ASCII.GetString($b, 0, 4) -eq 'GGUF'
    } catch { return $false } finally { Remove-Item -LiteralPath $t -ErrorAction SilentlyContinue }
}
function Get-OllamaProfile($Profile) {
    if (-not $Profile.ollama) { return $null }
    $v = $Profile | ConvertTo-Json -Depth 20 | ConvertFrom-Json
    foreach ($x in $Profile.ollama.PSObject.Properties) { $v | Add-Member $x.Name $x.Value -Force }
    $v.PSObject.Properties.Remove('ollama'); return $v
}
# Erst nehmen, was schon da ist. Sonst Hugging Face, und wenn das gesperrt ist, die passende Fassung von Ollama.
function Resolve-Profile($Profile, [string[]]$Dirs, $Manifest, [bool]$Online) {
    $alt = Get-OllamaProfile $Profile
    if (-not $alt -or (Test-ProfileReady $Profile $Dirs $Manifest)) { return $Profile }
    if (Test-ProfileReady $alt $Dirs $Manifest) { return $alt }
    if (-not $Online) { return $Profile }
    Report 'Modellquelle wird geprüft'
    if (Test-ModelUrl $Profile.files[0].url) { return $Profile }
    Report 'Hugging Face ist nicht erreichbar, das Modell kommt von Ollama'
    return $alt
}
function Get-RuntimeOrder($Hw) {
    $gpu = Get-MainGpu $Hw
    if (-not $gpu) { return @('cpu') }
    if ($gpu.Vendor -eq 'NVIDIA') { return @('cuda', 'vulkan', 'cpu') }
    return @('vulkan', 'cpu')
}

# ---------------------------------------------------------------- Kontext und Speicher
# Stufe 0 = Bestwert. Jeder Speicherfehler erhöht die Stufe: erst ohne Turbo-Modell, dann weniger Kontext, zuletzt nur Prozessor.
function Get-LaunchPlan($Profile, [int]$FreeVramMiB, [int]$FreeRamMiB, [int]$Level = 0, [bool]$DraftWanted = $true) {
    $ladder = 131072, 98304, 65536, 49152, 32768, 24576, 16384
    $maxCtx = if ($Profile.maxCtx) { [int]$Profile.maxCtx } else { 131072 }
    $onGpu = $FreeVramMiB -ge ($Profile.gpuMiB + 1200)
    # Passt das Modell nicht ganz auf die Karte, teilen sich Grafik- und Arbeitsspeicher die Last.
    $avail = if ($onGpu) { $FreeVramMiB - $Profile.gpuMiB - 1200 } else { $FreeRamMiB - $Profile.ramMiB - 1500 + [math]::Max(0, $FreeVramMiB - 1200) }
    $draft = $false; $steps = $Level
    if ($onGpu -and $DraftWanted -and $Profile.draft -and ($avail - $Profile.draftMiB) * 1MB -ge 65536 * $Profile.kvBytes) {
        $avail -= $Profile.draftMiB; if ($Level -eq 0) { $draft = $true } else { $steps-- }
    }
    $i = 0
    while ($i -lt $ladder.Count - 1 -and ($ladder[$i] -gt $maxCtx -or [double]$ladder[$i] * $Profile.kvBytes -gt [double]$avail * 1MB)) { $i++ }
    $target = $i + $steps
    [pscustomobject]@{
        Ctx = $ladder[[math]::Min($target, $ladder.Count - 1)]
        Draft = $draft
        OnGpu = $onGpu
        CpuOnly = ($FreeVramMiB -le 0) -or ($target -gt $ladder.Count - 1)
        GiveUp = $target -gt $ladder.Count
    }
}
# Windows meldet den KI-Programmen auch Speicher als frei, den andere Programme gerade nutzen. Wird der belegt,
# lagert Windows aus und alles wird extrem langsam. Deshalb zählt der kleinere Wert aus Meldung und echter Belegung.
function Get-FreeVram([string]$RuntimeDir) {
    $out = & (Join-Path $RuntimeDir 'llama-server.exe') --list-devices 2>&1 | Out-String
    $seen = 0; $total = 0; $name = ''
    foreach ($m in [regex]::Matches($out, ':\s*(.+?) \((\d+) MiB, (\d+) MiB free\)')) { if ([int]$m.Groups[3].Value -gt $seen) { $name = $m.Groups[1].Value; $total = [int]$m.Groups[2].Value; $seen = [int]$m.Groups[3].Value } }
    $real = $seen; $smi = Join-Path $env:SystemRoot 'System32\nvidia-smi.exe'
    if ($name -match 'NVIDIA' -and (Test-Path $smi)) {
        try { $v = @(& $smi --query-gpu=memory.free --format=csv,noheader,nounits 2>$null | ForEach-Object { [int]$_ }); if ($v.Count) { $real = ($v | Measure-Object -Maximum).Maximum } } catch { }
    } elseif ($seen) {
        try { $used = (Get-CimInstance Win32_PerfFormattedData_GPUPerformanceCounters_GPUAdapterMemory | Measure-Object DedicatedUsage -Maximum).Maximum / 1MB; if ($used -lt $total) { $real = $total - $used } } catch { }
    }
    return [pscustomobject]@{ Free = [int][math]::Max(0, [math]::Min($seen, $real)); Hidden = [int][math]::Max(0, $seen - $real); Total = $total }
}

# ---------------------------------------------------------------- Dateien beschaffen
# Reihenfolge: eigene Angabe oder HTTPS_PROXY/ALL_PROXY, sonst die Windows-Einstellung (auch PAC-Skript und automatische Suche).
# Die Anmeldung läuft ohne Angabe über das Windows-Konto. Firmen-Zertifikate kennt curl.exe aus dem Windows-Speicher.
function Get-WindowsProxy([Uri]$Uri) {
    try { $p = [Net.WebRequest]::GetSystemWebProxy().GetProxy($Uri); if ($p -and $p.Authority -ne $Uri.Authority) { return $p.AbsoluteUri } } catch { }
    return $null
}
function Get-ProxyArgs([string]$Url) {
    $own = @($env:HTTPS_PROXY, $env:ALL_PROXY | Where-Object { $_ })[0]
    if ($own) {
        # Die Adresse liest curl selbst aus der Umgebung. So steht ein Passwort nicht in der Prozessliste.
        if ($own -match '^socks') { return @() }
        if ($own -match '@') { return @('--proxy-anyauth') }
        return @('--proxy-anyauth', '--proxy-user', ':')
    }
    $p = Get-WindowsProxy ([Uri]$Url)
    if ($p) { return @('--proxy', $p, '--proxy-anyauth', '--proxy-user', ':') }
    return @()
}
function Hide-ProxyLogin([string]$Text) { $Text -replace '(://)[^/@]*@', '$1' }
function Set-Proxy([string]$Text) {
    $t = "$Text".Trim(); if (-not $t) { return }
    if ($t -notmatch '^[a-zA-Z0-9]+://') { $t = "http://$t" }
    $u = $null; if ($t -match '\s|"' -or -not [Uri]::TryCreate($t, 'Absolute', [ref]$u) -or -not $u.Host -or $u.Scheme -notin 'http', 'https', 'socks4', 'socks4a', 'socks5', 'socks5h') { throw 'Der Proxy muss so aussehen: proxy.firma.de:8080' }
    $env:HTTPS_PROXY = $t.TrimEnd('/')
}
# Gemerkt wird nur die Adresse, nie ein Passwort.
function Save-Proxy([string]$Root) { if ($env:HTTPS_PROXY) { Write-Text (Join-Path $Root 'state\proxy.txt') (Hide-ProxyLogin $env:HTTPS_PROXY) } }
function Restore-Proxy([string]$Root) {
    $f = Join-Path $Root 'state\proxy.txt'
    if (-not $env:HTTPS_PROXY -and (Test-Path -LiteralPath $f)) { try { Set-Proxy ([IO.File]::ReadAllText($f)) } catch { } }
}
function Get-CurlHint([int]$Code, [string]$Detail) {
    if ($Detail -match '\b407\b') { return 'Der Firmen-Proxy verlangt eine Anmeldung und lehnt das Windows-Konto ab. Trage ihn im Feld "Proxy" so ein: http://name:passwort@proxy.firma.de:8080' }
    switch ($Code) {
        5 { return 'Der eingetragene Proxy wurde nicht gefunden.' }
        6 { return 'Die Adresse wurde nicht gefunden. Kein Internet, gesperrt, oder es fehlt ein Proxy.' }
        7 { return 'Keine Verbindung zum Server oder Proxy.' }
        28 { return 'Zeitüberschreitung. Gesperrt, oder es fehlt ein Proxy.' }
        { $_ -in 35, 60 } { return 'Die gesicherte Verbindung wurde abgelehnt. Prüft die Firma HTTPS, muss ihr Zertifikat in Windows installiert sein.' }
    }
    return "$Detail".Trim()
}
function Invoke-Download([string]$Url, [string]$Dest, [long]$Size, [string]$Label) {
    $curl = Join-Path $env:SystemRoot 'System32\curl.exe'
    if (-not (Test-Path $curl)) { throw 'curl.exe fehlt (Windows 10 Version 1803 oder neuer nötig).' }
    $errFile = [IO.Path]::GetTempFileName(); $hint = ''
    try { for ($try = 1; $try -le 8; $try++) {
        if ((Test-Path -LiteralPath $Dest) -and $Size -and (Get-Item -LiteralPath $Dest).Length -gt $Size) { Remove-Item -LiteralPath $Dest }
        if ((Test-Path -LiteralPath $Dest) -and $Size -and (Get-Item -LiteralPath $Dest).Length -eq $Size) { return }
        # Manche Verbindungen bleiben zäh hängen. Die ersten Versuche brechen dann ab und machen mit einer frischen Verbindung weiter.
        $slow = if ($try -le 3) { '1500000' } else { '1000' }
        $argv = @('-sSL', '--fail', '--ssl-revoke-best-effort', '--stderr', "`"$errFile`"", '--connect-timeout', '20', '--speed-limit', $slow, '--speed-time', '60', '-C', '-', '-o', "`"$Dest`"") + (Get-ProxyArgs $Url) + @("`"$Url`"")
        $p = Start-Process $curl -ArgumentList $argv -PassThru -WindowStyle Hidden
        $null = $p.Handle
        $t0 = Get-Date; $b0 = if (Test-Path -LiteralPath $Dest) { (Get-Item -LiteralPath $Dest).Length } else { 0 }
        try {
            while (-not $p.WaitForExit(700)) {
                if (Test-Path -LiteralPath $Dest) {
                    $b = (New-Object IO.FileInfo $Dest).Length
                    $mbs = ($b - $b0) / 1MB / [math]::Max(0.5, ((Get-Date) - $t0).TotalSeconds)
                    $pct = if ($Size) { 100 * $b / $Size } else { 0 }
                    Report ("{0}: {1:N1} von {2:N1} GB, {3:N1} MB/s" -f $Label, ($b / 1e9), ($Size / 1e9), $mbs) $pct $(if ($Size) { @{ Name = $Label; Done = $b; Size = $Size; Speed = $mbs } })
                }
            }
        } finally { if (-not $p.HasExited) { $p.Kill() } }
        if ($p.ExitCode -eq 0) { return }
        $hint = Get-CurlHint $p.ExitCode ([IO.File]::ReadAllText($errFile))
        if ($hint -match 'verlangt eine Anmeldung') { throw $hint }
        if ($p.ExitCode -eq 22) { throw "Nicht gefunden oder gesperrt: $Url" }
        # Kam noch gar nichts an, ist die Seite meist gesperrt. Dann schnell zur nächsten Quelle.
        $got = (Test-Path -LiteralPath $Dest) -and (Get-Item -LiteralPath $Dest).Length -gt 0
        if (-not $got -and $try -ge 2) { break }
        Start-Sleep -Seconds ([math]::Min(30, 3 * $try))
    }
    } finally { Remove-Item -LiteralPath $errFile -ErrorAction SilentlyContinue }
    throw "Download fehlgeschlagen (curl-Fehler $($p.ExitCode)). $hint`n$Url"
}
# Kopiert eine oder mehrere Quelldateien hintereinander und prüft dabei die SHA-256-Summe. Dest leer = nur prüfen.
function Copy-Verified([string[]]$Sources, [string]$Dest, [long]$Size, [string]$Sha, [string]$Label) {
    $hash = New-Object Security.Cryptography.SHA256CryptoServiceProvider; $buf = New-Object byte[] 8MB; $done = 0L; $n = 0
    $out = if ($Dest) { [IO.File]::Create($Dest) } else { $null }
    try {
        foreach ($s in $Sources) {
            $in = New-Object IO.FileStream($s, 'Open', 'Read', 'Read', 1MB, 'SequentialScan')
            try {
                while (($r = $in.Read($buf, 0, $buf.Length)) -gt 0) {
                    $null = $hash.TransformBlock($buf, 0, $r, $null, 0); if ($out) { $out.Write($buf, 0, $r) }
                    $done += $r; if (($n++ % 12) -eq 0 -and $Size) { Report "${Label}: $(if ($out) {'kopieren und prüfen'} else {'prüfen'})" (100 * $done / $Size) }
                }
            } finally { $in.Dispose() }
        }
        $null = $hash.TransformFinalBlock($buf, 0, 0)
    } finally { if ($out) { $out.Dispose() } }
    return ([BitConverter]::ToString($hash.Hash) -replace '-', '').ToLower() -eq $Sha
}
# Bewusst mit [long]: Bei Dateien über 2 GB laufen normale Zahlen in PowerShell über.
function Get-Rest([long]$Size, [long]$Done, [long]$Max = [long]::MaxValue) { [math]::Min($Max, [math]::Max(0L, $Size - $Done)) }
function Get-PartNames($File, [long]$PartSize) {
    $n = [int][math]::Ceiling($File.size / $PartSize)
    if ($File.paket) { 1..$n | ForEach-Object { '{0}-{1}-von-{2}.kolk' -f $File.paket, $_, $n } }
    else { 1..$n | ForEach-Object { '{0}.{1:000}' -f $File.sha256.Substring(0, 16), $_ } }
}
# Wo Dateien schon liegen können: im Offline-Paket und neben der Setup-Datei.
function Get-PackageDirs([string]$Dir) {
    if ($Dir) { $Dir }
    if ($env:KOLK_PAKET) { $env:KOLK_PAKET; Join-Path $env:KOLK_PAKET 'payload\models'; Join-Path $env:KOLK_PAKET 'payload\runtime' }
}
function Split-Asset([string]$Source, $File, [string]$DestDir, [long]$PartSize) {
    $null = New-Item -ItemType Directory -Force $DestDir; $buf = New-Object byte[] 8MB; $in = [IO.File]::OpenRead($Source); $done = 0L
    try { foreach ($n in (Get-PartNames $File $PartSize)) {
            $out = [IO.File]::Create((Join-Path $DestDir $n)); $left = $PartSize
            try { while ($left -gt 0 -and ($r = $in.Read($buf, 0, [int][math]::Min($buf.Length, $left))) -gt 0) { $out.Write($buf, 0, $r); $left -= $r; $done += $r; Report "$($File.name): in Teile zerlegen" (100 * $done / $File.size) } } finally { $out.Dispose() }
        } } finally { $in.Dispose() }
}
function Test-FreeSpace([string]$Dir, [long]$Need) {
    $root = [IO.Path]::GetPathRoot([IO.Path]::GetFullPath($Dir))
    if ($root -like '\\*') { return }
    $free = (New-Object IO.DriveInfo $root).AvailableFreeSpace
    if ($free -lt $Need + 2GB) { throw ("Zu wenig Platz auf {0}: {1:N1} GB nötig, {2:N1} GB frei." -f $root, (($Need + 2GB) / 1e9), ($free / 1e9)) }
}
# Reihenfolge: schon installiert, Offline-Paket (ganz oder geteilt), Original-Quelle, Ollama, GitHub-Spiegel.
function Get-Asset($File, [string]$DestDir, [string]$PackageDir, $Manifest, [bool]$Online = $true) {
    $null = New-Item -ItemType Directory -Force $DestDir
    $dest = Join-Path $DestDir $File.name; $ok = "$dest.ok"; $part = "$dest.part"
    if ((Test-Path -LiteralPath $dest) -and (Test-Path -LiteralPath $ok) -and ([IO.File]::ReadAllText($ok).Trim() -eq $File.sha256) -and (Get-Item -LiteralPath $dest).Length -eq $File.size) { return $dest }
    $label = $File.name
    if (Test-Path -LiteralPath $dest) {
        if ((Get-Item -LiteralPath $dest).Length -eq $File.size -and (Copy-Verified @($dest) '' $File.size $File.sha256 $label)) { Write-Text $ok $File.sha256; return $dest }
        Remove-Item -LiteralPath $dest -Force
    }
    foreach ($pd in @(Get-PackageDirs $PackageDir)) {
        if (-not (Test-Path -LiteralPath $pd)) { continue }
        $whole = Join-Path $pd $File.name
        $parts = @(Get-PartNames $File $Manifest.partSize | ForEach-Object { Join-Path $pd $_ })
        $src = if (Test-Path -LiteralPath $whole) { @($whole) } elseif (@($parts | Where-Object { -not (Test-Path -LiteralPath $_) }).Count -eq 0) { $parts } else { $null }
        if ($src) {
            $linked = $false
            if ($src.Count -eq 1 -and [IO.Path]::GetPathRoot($src[0]) -eq [IO.Path]::GetPathRoot([IO.Path]::GetFullPath($dest))) {
                try { $null = New-Item -ItemType HardLink -Path $part -Target $src[0] -Force; $linked = $true } catch { }
            }
            if ($linked) { $good = Copy-Verified @($part) '' $File.size $File.sha256 $label }
            else { Test-FreeSpace $DestDir $File.size; $good = Copy-Verified $src $part $File.size $File.sha256 $label }
            if ($good) { Move-Item -LiteralPath $part $dest -Force; Write-Text $ok $File.sha256; return $dest }
            Remove-Item -LiteralPath $part -Force
            if (-not $Online) { throw "Datei im Offline-Paket ist beschädigt: $($File.name)" }
        }
    }
    if (-not $Online) { throw "Fehlt im Offline-Paket: $($File.name)" }
    $have = if (Test-Path -LiteralPath $part) { (Get-Item -LiteralPath $part).Length } else { 0 }
    Test-FreeSpace $DestDir (Get-Rest $File.size $have)
    $errors = @()
    foreach ($source in 'original', 'ollama', 'spiegel') {
        try {
            if ($source -eq 'original') { Invoke-Download $File.url $part $File.size $label }
            elseif ($source -eq 'ollama') { if (-not $File.ollama) { continue }; Invoke-Download "https://registry.ollama.ai/v2/$($File.ollama)/blobs/sha256:$($File.sha256)" $part $File.size $label }
            else {
                if (-not $Manifest.repo) { continue }
                Test-FreeSpace $DestDir ($File.size * 2); $paths = @()
                foreach ($n in (Get-PartNames $File $Manifest.partSize)) {
                    $pp = Join-Path $DestDir $n; $i = $paths.Count
                    $len = Get-Rest $File.size ($i * [long]$Manifest.partSize) $Manifest.partSize
                    Invoke-Download "https://github.com/$($Manifest.repo)/releases/download/$($Manifest.mirrorTag)/$n" $pp $len "$label Teil $($i + 1)"
                    $paths += $pp
                }
                if (Copy-Verified $paths $part $File.size $File.sha256 $label) { $paths | ForEach-Object { Remove-Item -LiteralPath $_ } }
            }
            if (Copy-Verified @($part) '' $File.size $File.sha256 $label) { Move-Item -LiteralPath $part $dest -Force; Write-Text $ok $File.sha256; return $dest }
            Remove-Item -LiteralPath $part -Force; $errors += "${source}: Prüfsumme falsch"
        } catch { if ($global:KI.Cancel) { throw }; $errors += "${source}: $($_.Exception.Message)" }
    }
    throw "$($File.name) konnte nicht geladen werden.`n$($errors -join "`n")"
}
function Expand-Zip([string]$Zip, [string]$Dir) {
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $a = [IO.Compression.ZipFile]::OpenRead($Zip); $base = [IO.Path]::GetFullPath($Dir).TrimEnd('\') + '\'
    try {
        foreach ($e in $a.Entries) {
            if (-not $e.Name) { continue }
            $t = [IO.Path]::GetFullPath((Join-Path $Dir $e.FullName))
            if (-not $t.StartsWith($base, 'OrdinalIgnoreCase')) { throw "Unsicherer Pfad im Archiv: $($e.FullName)" }
            $null = [IO.Directory]::CreateDirectory((Split-Path $t)); [IO.Compression.ZipFileExtensions]::ExtractToFile($e, $t, $true)
        }
    } finally { $a.Dispose() }
}
