# Baut Kolk-Setup.exe. Mit -Offline stecken alle Programme mit drin, nur das Modell nicht. Der C#-Compiler gehört zu Windows.
# -Startprogramm baut scripts\Kolk.exe neu, nötig nur nach Änderungen in programm\Kolk.cs oder Gemeinsam.cs.
param([string]$Ziel = '', [switch]$Offline, [switch]$Startprogramm)
. (Join-Path $PSScriptRoot '..\scripts\lib.ps1'); $global:KI.Console = $false
$repo = Split-Path -Parent $PSScriptRoot; $src = Join-Path $repo 'programm'; $m = Read-Json "$repo\manifest.json"
if (-not $Ziel) { $Ziel = Join-Path $repo 'fertig' }; $null = New-Item -ItemType Directory -Force $Ziel
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
function Build-Exe([string]$Out, [string[]]$Files) {
    $o = & "$env:SystemRoot\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /optimize+ /codepage:65001 "/win32icon:$repo\scripts\kolk.ico" "/win32manifest:$src\app.manifest" /r:System.Windows.Forms.dll /r:System.Drawing.dll /r:System.IO.Compression.dll "/out:$Out" $Files
    if ($LASTEXITCODE) { throw ($o -join "`n") }
}
if ($Startprogramm) { Build-Exe "$repo\scripts\Kolk.exe" "$src\Kolk.cs", "$src\Gemeinsam.cs"; "scripts\Kolk.exe gebaut" }
$exe = Join-Path $Ziel $(if ($Offline) { 'Kolk-Setup-Offline.exe' } else { 'Kolk-Setup.exe' }); $tmp = Join-Path $env:TEMP "kolk-bau-$PID"; $null = New-Item -ItemType Directory $tmp
try {
    [IO.File]::WriteAllText("$tmp\v.cs", "[assembly: System.Reflection.AssemblyVersion(`"$($m.version).0`")]")
    Build-Exe "$tmp\stub.exe" "$src\Setup.cs", "$src\Gemeinsam.cs", "$tmp\v.cs"
    $items = @(Get-ChildItem "$repo\scripts", "$repo\opencode" -Recurse -File | ForEach-Object { @{ f = $_.FullName; n = $_.FullName.Substring($repo.Length + 1).Replace('\', '/'); c = 'Optimal' } })
    foreach ($n in 'manifest.json', 'LICENSE', 'LIZENZEN.md') { $items += @{ f = "$repo\$n"; n = $n; c = 'Optimal' } }
    if ($Offline) {
        foreach ($f in @($m.runtimes.PSObject.Properties | ForEach-Object { $_.Value.files }) + @($m.msvc, $m.agent.standard, $m.agent.baseline)) {
            $items += @{ f = (Get-Asset $f "$repo\payload\runtime" '' $m); n = "payload/runtime/$($f.name)"; c = 'NoCompression' }
        }
    }
    $zip = [IO.Compression.ZipFile]::Open("$tmp\d.zip", 'Create')
    try { foreach ($i in $items) { $null = [IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $i.f, $i.n, $i.c) } } finally { $zip.Dispose() }
    $out = [IO.File]::Create($exe)
    try {
        foreach ($f in 'stub.exe', 'd.zip') { $in = [IO.File]::OpenRead("$tmp\$f"); try { $in.CopyTo($out, 1MB) } finally { $in.Dispose() } }
        $end = [BitConverter]::GetBytes([long](Get-Item "$tmp\d.zip").Length) + [Text.Encoding]::ASCII.GetBytes('KOLKZIP1'); $out.Write($end, 0, 16)
    } finally { $out.Dispose() }
    if ((Get-Item $exe).Length -ge 2GB) { throw 'Die Setup-Datei ist zu groß für GitHub (2 GB).' }
    '{0}: {1:N1} MB' -f $exe, ((Get-Item $exe).Length / 1MB)
} finally { Remove-Item -LiteralPath $tmp -Recurse -Force }
