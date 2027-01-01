param([string]$Mode = 'install', [string]$Root, [string]$SourceDir, [switch]$Offline, [string]$Screenshot = '', [string]$Page = '', [string]$AutoTest = '')
foreach ($f in 'lib', 'server', 'agent', 'install') { . (Join-Path $PSScriptRoot "$f.ps1") }
Add-Type -AssemblyName PresentationFramework, PresentationCore, WindowsBase
$xaml = @'
<Window xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
 Title="Lokale KI" Width="860" Height="600" WindowStartupLocation="CenterScreen" ResizeMode="CanMinimize" Background="#F4F6F8" FontFamily="Segoe UI" FontSize="14" Foreground="#1B2733" UseLayoutRounding="True">
 <Window.Resources>
  <Style TargetType="Button"><Setter Property="Background" Value="#FFFFFF"/><Setter Property="Foreground" Value="#1B2733"/><Setter Property="Padding" Value="20,10"/><Setter Property="BorderBrush" Value="#C5D0D9"/><Setter Property="Cursor" Value="Hand"/>
   <Setter Property="Template"><Setter.Value><ControlTemplate TargetType="Button"><Border x:Name="b" CornerRadius="7" Background="{TemplateBinding Background}" BorderBrush="{TemplateBinding BorderBrush}" BorderThickness="1" Padding="{TemplateBinding Padding}"><ContentPresenter HorizontalAlignment="Center" VerticalAlignment="Center"/></Border>
    <ControlTemplate.Triggers><Trigger Property="IsMouseOver" Value="True"><Setter TargetName="b" Property="Opacity" Value="0.86"/></Trigger><Trigger Property="IsKeyboardFocused" Value="True"><Setter TargetName="b" Property="BorderBrush" Value="#E0912F"/><Setter TargetName="b" Property="BorderThickness" Value="2"/></Trigger><Trigger Property="IsEnabled" Value="False"><Setter TargetName="b" Property="Opacity" Value="0.4"/></Trigger></ControlTemplate.Triggers></ControlTemplate></Setter.Value></Setter></Style>
  <Style x:Key="Main" TargetType="Button" BasedOn="{StaticResource {x:Type Button}}"><Setter Property="Background" Value="#00406E"/><Setter Property="Foreground" Value="White"/><Setter Property="BorderBrush" Value="#00406E"/><Setter Property="FontWeight" Value="SemiBold"/></Style>
  <Style x:Key="H" TargetType="TextBlock"><Setter Property="FontSize" Value="27"/><Setter Property="FontWeight" Value="SemiBold"/><Setter Property="Margin" Value="0,0,0,6"/></Style>
  <Style x:Key="P" TargetType="TextBlock"><Setter Property="TextWrapping" Value="Wrap"/><Setter Property="Foreground" Value="#4A5A68"/><Setter Property="LineHeight" Value="21"/></Style>
  <Style x:Key="L" TargetType="TextBlock"><Setter Property="Foreground" Value="#586876"/><Setter Property="Width" Value="130"/></Style>
  <Style x:Key="S" TargetType="TextBlock"><Setter Property="Foreground" Value="#9DC3DE"/><Setter Property="Margin" Value="0,0,0,16"/><Setter Property="FontSize" Value="15"/></Style>
 </Window.Resources>
 <Grid><Grid.ColumnDefinitions><ColumnDefinition Width="220"/><ColumnDefinition/></Grid.ColumnDefinitions>
  <Border Background="#003358"><DockPanel Margin="28,34,20,24">
    <TextBlock DockPanel.Dock="Top" Text="Lokale KI" FontSize="22" FontWeight="SemiBold" Foreground="White" Margin="0,0,0,34"/>
    <TextBlock DockPanel.Dock="Bottom" x:Name="Ver" Foreground="#9DC3DE" FontSize="12" TextWrapping="Wrap"/>
    <StackPanel x:Name="Steps"><TextBlock x:Name="S1" Style="{StaticResource S}" Text="Dein PC"/><TextBlock x:Name="S2" Style="{StaticResource S}" Text="Installation"/><TextBlock x:Name="S3" Style="{StaticResource S}" Text="Loslegen"/></StackPanel>
  </DockPanel></Border>
  <Grid Grid.Column="1" Margin="38,34,38,28">
   <DockPanel x:Name="P1" Visibility="Collapsed">
    <StackPanel DockPanel.Dock="Top"><TextBlock Style="{StaticResource H}" Text="Passt sich deinem PC an"/>
     <TextBlock Style="{StaticResource P}" Text="Die KI läuft nur auf diesem Rechner. Es sind keine Admin-Rechte nötig."/>
     <Border Background="White" CornerRadius="9" Padding="20,16" Margin="0,20,0,18"><StackPanel>
      <StackPanel Orientation="Horizontal" Margin="0,0,0,8"><TextBlock Style="{StaticResource L}" Text="Grafikkarte"/><TextBlock x:Name="HwGpu" Width="350" TextTrimming="CharacterEllipsis"/></StackPanel>
      <StackPanel Orientation="Horizontal" Margin="0,0,0,8"><TextBlock Style="{StaticResource L}" Text="Arbeitsspeicher"/><TextBlock x:Name="HwRam"/></StackPanel>
      <StackPanel Orientation="Horizontal"><TextBlock Style="{StaticResource L}" Text="Prozessor"/><TextBlock x:Name="HwCpu" Width="350" TextTrimming="CharacterEllipsis"/></StackPanel></StackPanel></Border>
     <TextBlock Text="Modell" FontWeight="SemiBold" Margin="0,0,0,7"/><ComboBox x:Name="Model" Padding="11,9" FontSize="14"/>
     <TextBlock x:Name="ModelHint" Style="{StaticResource P}" Margin="0,8,0,16"/>
     <TextBlock Text="Ordner" FontWeight="SemiBold" Margin="0,0,0,7"/><DockPanel><Button x:Name="Browse" DockPanel.Dock="Right" Content="Ändern" Margin="8,0,0,0" Padding="16,7"/><TextBox x:Name="Path" Padding="9,8" VerticalContentAlignment="Center"/></DockPanel>
     <TextBlock x:Name="Err1" Style="{StaticResource P}" Foreground="#A8321F" Margin="0,10,0,0"/></StackPanel>
    <DockPanel VerticalAlignment="Bottom" LastChildFill="False"><StackPanel DockPanel.Dock="Left"><TextBlock Text="Proxy (leer = automatisch aus Windows)" Foreground="#586876" FontSize="12.5" Margin="0,0,0,5"/><TextBox x:Name="Proxy" Width="330" Padding="9,7" VerticalContentAlignment="Center" ToolTip="Zum Beispiel proxy.firma.de:8080"/></StackPanel><Button x:Name="Go" DockPanel.Dock="Right" VerticalAlignment="Bottom" Style="{StaticResource Main}" Content="Installieren"/></DockPanel></DockPanel>
   <DockPanel x:Name="P2" Visibility="Collapsed">
    <StackPanel DockPanel.Dock="Top"><TextBlock x:Name="WorkH" Style="{StaticResource H}" Text="Installation läuft"/><TextBlock x:Name="WorkP" Style="{StaticResource P}" Text="Du kannst nebenbei weiterarbeiten. Ein abgebrochener Download geht später an derselben Stelle weiter."/>
     <ProgressBar x:Name="Bar" Height="12" Margin="0,46,0,14" Foreground="#00406E" Background="#DAE3EA" BorderThickness="0"/><TextBlock x:Name="Now" TextWrapping="Wrap"/>
     <TextBox x:Name="ErrBox" Visibility="Collapsed" IsReadOnly="True" TextWrapping="Wrap" MaxHeight="230" VerticalScrollBarVisibility="Auto" Margin="0,18,0,0" Padding="12" Background="#FCF0ED" BorderBrush="#E2B3A8" Foreground="#7C2415"/></StackPanel>
    <StackPanel Orientation="Horizontal" VerticalAlignment="Bottom" HorizontalAlignment="Right"><Button x:Name="Back" Content="Zurück" Visibility="Collapsed"/><Button x:Name="Stop" Content="Abbrechen"/></StackPanel></DockPanel>
   <DockPanel x:Name="P3" Visibility="Collapsed">
    <StackPanel DockPanel.Dock="Top"><TextBlock x:Name="DoneH" Style="{StaticResource H}" Text="Deine KI ist bereit"/><TextBlock x:Name="DoneP" Style="{StaticResource P}"/>
     <Border Background="White" CornerRadius="9" Padding="20,16" Margin="0,20,0,22"><StackPanel>
      <StackPanel Orientation="Horizontal" Margin="0,0,0,8"><TextBlock Style="{StaticResource L}" Text="Modell"/><TextBlock x:Name="RModel"/></StackPanel>
      <StackPanel Orientation="Horizontal" Margin="0,0,0,8"><TextBlock Style="{StaticResource L}" Text="Tempo"/><TextBlock x:Name="RSpeed"/></StackPanel>
      <StackPanel Orientation="Horizontal"><TextBlock Style="{StaticResource L}" Text="Gedächtnis"/><TextBlock x:Name="RCtx"/></StackPanel></StackPanel></Border>
     <StackPanel Orientation="Horizontal"><Button x:Name="Chat" Style="{StaticResource Main}" Content="Chat öffnen" Margin="0,0,10,0"/><Button x:Name="Code" Style="{StaticResource Main}" Content="Projekt programmieren"/></StackPanel>
     <WrapPanel x:Name="Manage" Margin="0,26,0,0" Visibility="Collapsed"><Button x:Name="Upd" Content="Nach Updates suchen" Margin="0,0,10,10"/><Button x:Name="Chg" Content="Modell wechseln" Margin="0,0,10,10"/><Button x:Name="Tune" Content="Neu anpassen" Margin="0,0,10,10"/><Button x:Name="Free" Content="Speicher freigeben" Margin="0,0,10,10"/><Button x:Name="Old" Content="Vorherige Version" Margin="0,0,10,10"/></WrapPanel></StackPanel>
    <StackPanel VerticalAlignment="Bottom" HorizontalAlignment="Right"><Button x:Name="Close" Content="Schließen"/></StackPanel></DockPanel>
  </Grid></Grid></Window>
'@
$w = [Windows.Markup.XamlReader]::Parse($xaml); $ui = @{}
foreach ($m in [regex]::Matches($xaml, 'x:Name="(\w+)"')) { $n = $m.Groups[1].Value; if ($n -ne 'b') { $ui[$n] = $w.FindName($n) } }
$global:KI.Console = $false
$script:man = Read-Json (Join-Path $SourceDir 'manifest.json'); $script:job = $null; $script:hw = $null; $script:app = $SourceDir
$ui.Ver.Text = "Version $($man.version)"; $ui.Path.Text = $Root
Restore-Proxy $Root; if ($env:HTTPS_PROXY) { $ui.Proxy.Text = Hide-ProxyLogin $env:HTTPS_PROXY }; $script:proxyShown = $ui.Proxy.Text
function Show-Page([int]$n) {
    foreach ($i in 1..3) { $ui["P$i"].Visibility = if ($i -eq $n) { 'Visible' } else { 'Collapsed' }; $ui["S$i"].Foreground = if ($i -eq $n) { '#FFFFFF' } else { '#9DC3DE' }; $ui["S$i"].FontWeight = if ($i -eq $n) { 'SemiBold' } else { 'Normal' } }
}
function Show-Setup {
    if (-not $script:hw) { $script:hw = Get-Hardware }
    $g = @($hw.Gpus)[0]; $ui.HwGpu.Text = if ($g) { "$($g.Name) ($([math]::Round($g.VramMiB / 1024)) GB)" } else { 'keine erkannt' }
    $ui.HwRam.Text = "$([math]::Round($hw.RamGiB)) GB"; $ui.HwCpu.Text = $hw.Cpu
    $best = Select-Profile $man $hw; $ui.Model.Items.Clear()
    foreach ($p in $man.profiles) {
        if ($p.minRamGiB -gt $hw.RamGiB) { continue }
        $gb = [math]::Round((@($p.files) + @($p.draft) | Where-Object { $_ } | Measure-Object size -Sum).Sum / 1e9)
        $i = New-Object Windows.Controls.ComboBoxItem; $i.Tag = $p; $i.Content = "$($p.title), $gb GB$(if ($best -and $p.id -eq $best.id) { '  (empfohlen)' })"
        $null = $ui.Model.Items.Add($i); if ($best -and $p.id -eq $best.id) { $ui.Model.SelectedItem = $i }
    }
    if (-not $best) { $ui.Go.IsEnabled = $false; $ui.Err1.Text = 'Dieser PC hat zu wenig Arbeitsspeicher. Nötig sind mindestens 8 GB RAM.' }
    Show-Page 1
}
$ui.Model.Add_SelectionChanged({ $p = $ui.Model.SelectedItem.Tag; if (-not $p) { return }
        $dirs = @((Join-Path $SourceDir 'payload\models'), (Join-Path $ui.Path.Text 'models')); $alt = Get-OllamaProfile $p
        $there = (Test-ProfileReady $p $dirs $man) -or ($alt -and (Test-ProfileReady $alt $dirs $man))
        $ui.ModelHint.Text = "Gedacht für: $($p.hint). $(if ($there) { 'Liegt schon bereit, kein Internet nötig.' } else { 'Wird von Hugging Face geladen, oder von Ollama, falls das gesperrt ist.' })" })
# Lange Arbeit läuft in einem eigenen Runspace, damit das Fenster bedienbar bleibt.
function Start-Job2([string]$Title, [string]$Code, [hashtable]$Vars, [scriptblock]$Done) {
    $ui.WorkH.Text = $Title; $ui.ErrBox.Visibility = 'Collapsed'; $ui.Back.Visibility = 'Collapsed'; $ui.Stop.Visibility = 'Visible'; $ui.Stop.IsEnabled = $true; $ui.Bar.Visibility = 'Visible'; $ui.Now.Text = ''
    $global:KI.Cancel = $false; $global:KI.Text = 'Wird vorbereitet'; $global:KI.Pct = -1; Show-Page 2
    $rs = [runspacefactory]::CreateRunspace(); $rs.ApartmentState = 'STA'; $rs.Open(); $rs.SessionStateProxy.SetVariable('KI', $global:KI); $rs.SessionStateProxy.SetVariable('ScriptDir', $PSScriptRoot)
    foreach ($k in $Vars.Keys) { $rs.SessionStateProxy.SetVariable($k, $Vars[$k]) }
    $ps = [powershell]::Create(); $ps.Runspace = $rs
    $null = $ps.AddScript("foreach (`$f in 'lib','server','agent','install') { . (Join-Path `$ScriptDir `"`$f.ps1`") }`n$Code")
    $script:job = @{ ps = $ps; h = $ps.BeginInvoke(); done = $Done }
}
$tick = New-Object Windows.Threading.DispatcherTimer; $tick.Interval = [TimeSpan]::FromMilliseconds(250)
$tick.Add_Tick({
        if (-not $script:job) { return }
        $ui.Now.Text = $global:KI.Text; $ui.Bar.IsIndeterminate = $global:KI.Pct -lt 0; if ($global:KI.Pct -ge 0) { $ui.Bar.Value = [math]::Min(100, $global:KI.Pct) }
        if (-not $script:job.h.IsCompleted) { return }
        $j = $script:job; $script:job = $null; $res = $null; $err = $null
        try { $res = @($j.ps.EndInvoke($j.h))[-1] } catch { $e = $_.Exception; while ($e.InnerException) { $e = $e.InnerException }; $err = $e.Message }
        $j.ps.Runspace.Dispose(); $j.ps.Dispose()
        if ($err) { $ui.WorkH.Text = 'Das hat nicht geklappt'; $ui.Bar.Visibility = 'Collapsed'; $ui.Now.Text = ''; $ui.ErrBox.Text = $err; $ui.ErrBox.Visibility = 'Visible'; $ui.Stop.Visibility = 'Collapsed'; $ui.Back.Visibility = 'Visible' }
        else { & $j.done $res }
    })
function Show-Done($i, [bool]$Managing) {
    $ui.RModel.Text = $i.Model; $ui.RSpeed.Text = "$($i.Speed) Token pro Sekunde"; $ui.RCtx.Text = "$('{0:N0}' -f [int]$i.Ctx) Token, automatisch eingestellt"
    $ui.DoneH.Text = if ($Managing) { 'Verwaltung' } else { 'Deine KI ist bereit' }
    $ui.DoneP.Text = if ($Managing) { 'Hier startest, aktualisierst und änderst du deine lokale KI.' } else { 'Auf dem Desktop liegen jetzt "KI Chat" und "KI Code".' }
    $ui.Manage.Visibility = if ($Managing) { 'Visible' } else { 'Collapsed' }; Show-Page 3
}
function Show-Manage {
    $v = [IO.File]::ReadAllText((Join-Path $script:Root 'app\aktuell.txt')).Trim(); $script:app = Join-Path $script:Root "app\$v"; $i = Get-Install $script:app; $script:man = Read-Json "$($script:app)\manifest.json"
    $ui.Ver.Text = "Version $v"; $ui.Steps.Visibility = 'Hidden'; Show-Done ([pscustomobject]@{ Model = $i.profile.title; Speed = $i.speed; Ctx = $i.ctx }) $true
}
function Start-Install([string]$Src, [string]$Id, [string]$Title, [bool]$Managing) {
    $script:Root = $ui.Path.Text.Trim(); $script:mng = $Managing
    Start-Job2 $Title 'Install-LokaleKI $R $Src $Id $Net $Links' @{ R = $script:Root; Src = $Src; Id = $Id; Net = -not $Offline; Links = -not $AutoTest } { param($r) $script:app = Join-Path $r.Root "app\$($r.Version)"; if ($script:mng) { Show-Manage } else { Show-Done $r $false } }
}
$ui.Go.Add_Click({
        $t = $ui.Path.Text.Trim(); if (-not [IO.Path]::IsPathRooted($t)) { $ui.Err1.Text = 'Bitte einen vollständigen Ordnerpfad angeben.'; return }
        if ((Test-Path -LiteralPath $t) -and @(Get-ChildItem -LiteralPath $t -Force).Count -and -not (Test-Path -LiteralPath (Join-Path $t 'app'))) { $ui.Err1.Text = 'Dieser Ordner enthält schon andere Dateien. Bitte einen leeren Ordner wählen.'; return }
        if ($ui.Proxy.Text.Trim() -ne $script:proxyShown) {
            $env:HTTPS_PROXY = $null; $pf = Join-Path $t 'state\proxy.txt'; if (Test-Path -LiteralPath $pf) { Remove-Item -LiteralPath $pf }
            try { Set-Proxy $ui.Proxy.Text } catch { $ui.Err1.Text = $_.Exception.Message; return }; $script:proxyShown = $ui.Proxy.Text.Trim()
        }
        $ui.Err1.Text = ''; Start-Install $(if ($Mode -eq 'manage') { $script:app } else { $SourceDir }) $ui.Model.SelectedItem.Tag.id 'Installation läuft' ($Mode -eq 'manage')
    })
$ui.Browse.Add_Click({ Add-Type -AssemblyName System.Windows.Forms; $d = New-Object Windows.Forms.FolderBrowserDialog; if ($d.ShowDialog() -eq 'OK') { $ui.Path.Text = Join-Path $d.SelectedPath 'LokaleKI' } })
$ui.Stop.Add_Click({ $global:KI.Cancel = $true; $ui.Stop.IsEnabled = $false })
$ui.Back.Add_Click({ if ($Mode -eq 'manage') { Show-Manage } else { Show-Page 1 } })
$ui.Close.Add_Click({ $w.Close() })
function Start-Ki([string]$c) { Start-Process (Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe') -WindowStyle $(if ($c -eq 'chat') { 'Hidden' } else { 'Normal' }) -ArgumentList "-NoProfile -ExecutionPolicy Bypass -File `"$($script:app)\scripts\ki.ps1`" $c -Root `"$($script:Root)`"" }
$ui.Chat.Add_Click({ Start-Ki 'chat' }); $ui.Code.Add_Click({ Start-Ki 'code' })
$ui.Free.Add_Click({ Start-Job2 'Speicher wird freigegeben' 'Stop-AgentWindow $R; Stop-Server $R' @{ R = $script:Root } { Show-Manage } })
$ui.Tune.Add_Click({ Start-Job2 'Neue Anpassung' 'Stop-AgentWindow $R; Stop-Server $R; $t = Join-Path $R "state\tuning.json"; if (Test-Path $t) { Remove-Item $t }; $s = Confirm-Server $R $A; $i = Get-Install $A; $i | Add-Member speed (Measure-Speed $s.port) -Force; $i | Add-Member ctx $s.ctx -Force; Write-Json "$A\install.json" $i' @{ R = $script:Root; A = $script:app } { Show-Manage } })
$ui.Chg.Add_Click({ $ui.Path.IsEnabled = $false; $ui.Browse.IsEnabled = $false; $ui.Go.Content = 'Wechseln'; Show-Setup })
$ui.Upd.Add_Click({ Start-Job2 'Updates' '$u = Get-Update $R $A; if ($u) { $u } else { [pscustomobject]@{ Version = "" } }' @{ R = $script:Root; A = $script:app } { param($u)
            if (-not $u.Version) { Show-Manage; $ui.DoneP.Text = 'Alles ist aktuell.'; return }
            Start-Install $u.Dir (Get-Install $script:app).profile.id "Update auf $($u.Version)" $true } })
$ui.Old.Add_Click({ $f = Join-Path $script:Root 'app\vorher.txt'; if (-not (Test-Path $f)) { $ui.DoneP.Text = 'Es gibt keine frühere Version.'; return }
        Start-Job2 'Vorherige Version' 'Stop-AgentWindow $R; Stop-Server $R; $f = "$R\app\vorher.txt"; $c = "$R\app\aktuell.txt"; $a = [IO.File]::ReadAllText($f).Trim(); $b = [IO.File]::ReadAllText($c).Trim(); Write-Text $c $a; Write-Text $f $b' @{ R = $script:Root } { Show-Manage } })
$w.Add_Closing({ if ($script:job) { $global:KI.Cancel = $true; $_.Cancel = $true; $ui.Now.Text = 'Wird abgebrochen' } })
if ($Mode -eq 'manage') { Show-Manage } else { Show-Setup }
# Nur für Tests: Seite als Bild speichern.
function Save-Picture([string]$File) {
    $w.UpdateLayout(); $w.Dispatcher.Invoke([action] { }, 'ApplicationIdle')
    $c = $w.Content; $b = New-Object Windows.Media.Imaging.RenderTargetBitmap([int]$c.ActualWidth, [int]$c.ActualHeight, 96, 96, [Windows.Media.PixelFormats]::Pbgra32)
    $v = New-Object Windows.Media.DrawingVisual; $dc = $v.RenderOpen(); $dc.DrawRectangle($w.Background, $null, (New-Object Windows.Rect 0, 0, $c.ActualWidth, $c.ActualHeight)); $dc.Close(); $b.Render($v); $b.Render($c)
    $enc = New-Object Windows.Media.Imaging.PngBitmapEncoder; $enc.Frames.Add([Windows.Media.Imaging.BitmapFrame]::Create($b)); $fs = [IO.File]::Create($File); $enc.Save($fs); $fs.Close()
}
if ($Screenshot) {
    $w.ShowInTaskbar = $false; $w.Left = -3000; $w.WindowStartupLocation = 'Manual'
    if ($AutoTest) {
        # Drückt wirklich auf die Knöpfe und wartet auf das Ergebnis.
        foreach ($i in $ui.Model.Items) { if ($i.Tag.id -eq $AutoTest) { $ui.Model.SelectedItem = $i } }
        $check = New-Object Windows.Threading.DispatcherTimer; $check.Interval = [TimeSpan]::FromMilliseconds(400); $script:n = 0
        $check.Add_Tick({ $script:n++
                if ($script:n -eq 2) { $b = if ($Mode -eq 'manage') { $ui.Free } else { $ui.Go }; $b.RaiseEvent((New-Object Windows.RoutedEventArgs ([Windows.Controls.Primitives.ButtonBase]::ClickEvent))) }
                if ($script:n -gt 4 -and -not $script:job -and ($ui.P3.Visibility -eq 'Visible' -or $ui.ErrBox.Visibility -eq 'Visible')) { $check.Stop(); Save-Picture $Screenshot; "Ergebnis: $($ui.DoneH.Text) $($ui.ErrBox.Text) $($ui.RModel.Text) $($ui.RSpeed.Text)"; $w.Close() } })
        $check.Start(); $tick.Start(); $null = $w.ShowDialog(); $tick.Stop(); return
    }
    if ($Page -eq '2') { Show-Page 2; $ui.Bar.Value = 43 }
    $w.Show(); Save-Picture $Screenshot; $w.Close(); return
}
$tick.Start(); $null = $w.ShowDialog(); $tick.Stop()
