# Prüft Modellwahl und Speicherplanung für viele PC-Typen, ohne etwas zu installieren.
. (Join-Path $PSScriptRoot '..\scripts\lib.ps1')
$m = Get-Manifest; $bad = 0
function G($v, $n, $mb) { [pscustomobject]@{ Name = $n; Vendor = $v; VramMiB = $mb } }
$cases = @(
    @('RTX 5090', @((G NVIDIA 'RTX 5090' 32607)), 63.8, 'glimmer-max', 'cuda'), @('RTX 5080', @((G NVIDIA 'RTX 5080' 16303)), 31.9, 'glimmer', 'cuda'),
    @('RTX 4070 12 GB', @((G NVIDIA 'RTX 4070' 12282)), 31.8, 'glimmer-12gb', 'cuda'), @('RX 9070 XT', @((G AMD 'RX 9070 XT' 16304)), 31.8, 'glimmer', 'vulkan'),
    @('Laptop RTX 8 GB, 32 GB', @((G NVIDIA 'RTX 2000 Ada' 8188), (G Intel 'Iris Xe' 128)), 31.6, 'qwen4', 'cuda'), @('Laptop T500 4 GB, 16 GB', @((G NVIDIA 'T500' 4096)), 15.7, 'minicpm', 'cuda'),
    @('Büro-Laptop 32 GB', @((G Intel 'Iris Xe' 128)), 31.6, 'qwen4', 'cpu'), @('Büro-Laptop 16 GB', @((G Intel 'UHD' 128)), 15.7, 'minicpm', 'cpu'),
    @('Büro-PC 8 GB', @((G Intel 'UHD' 128)), 7.8, 'bolt', 'cpu'), @('Virtueller PC ohne Karte', @(), 15.9, 'minicpm', 'cpu'), @('4 GB RAM', @(), 3.9, $null, 'cpu'))
foreach ($c in $cases) { foreach ($quelle in 'HF', 'Ollama') {
    $hw = [pscustomobject]@{ Gpus = $c[1]; RamGiB = $c[2] }; $p = Select-Profile $m $hw; if ($quelle -eq 'Ollama') { $p = Get-OllamaProfile $p; if (-not $p) { continue } }; $rt = @(Get-RuntimeOrder $hw)[0]
    $ok = ($p.id -eq $c[3]) -and ($rt -eq $c[4]); $info = ''
    if ($p) {
        $vram = if ($rt -eq 'cpu' -or -not $c[1]) { 0 } else { [int]($c[1][0].VramMiB * 0.92) }; $ram = [int]($c[2] * 1024 * 0.6); $last = [int]::MaxValue; $lv = 0
        do {
            $x = Get-LaunchPlan $p $vram $ram $lv $true
            if ($lv -eq 0) { $info = "Kontext $($x.Ctx)$(if ($x.Draft) { ' + Turbo' }), $(if ($x.OnGpu) { 'ganz auf GPU' } elseif ($x.CpuOnly) { 'Prozessor' } else { 'geteilt' })" }
            if ($x.Ctx -gt $last -or $x.Ctx -lt 16384) { $ok = $false }; $last = $x.Ctx; $lv++
        } while (-not $x.GiveUp -and $lv -lt 20)
        if ($lv -ge 20) { $ok = $false }
    }
    if (-not $ok) { $bad++ }
    '{0} {1,-26} {2,-13} {5,-7} {3,-7} {4}' -f $(if ($ok) { 'OK    ' } else { 'FEHLER' }), $c[0], $p.id, $rt, $info, $quelle
} }
foreach ($f in @($m.profiles | ForEach-Object { $_.files; $_.draft; $_.ollama.files; $_.ollama.draft }) + @($m.runtimes.PSObject.Properties.Value.files) + @($m.msvc, $m.agent.standard, $m.agent.baseline)) { if ($f -and ($f.sha256 -notmatch '^[0-9a-f]{64}$' -or $f.size -le 0 -or $f.url -notmatch '^https://')) { $bad++; "FEHLER Katalog: $($f.name)" } }
if ($bad) { "$bad Fehler"; exit 1 }; 'Alles bestanden'
