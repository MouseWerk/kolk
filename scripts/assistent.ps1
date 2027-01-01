param([string]$Mode = 'install', [string]$Root, [string]$SourceDir, [switch]$Offline, [string]$Screenshot = '', [string]$Page = '', [string]$AutoTest = '', [string]$Klick = '', [string]$Start = '', [int]$AbbruchNach = 0)
foreach ($f in 'lib', 'server', 'agent', 'install') { . (Join-Path $PSScriptRoot "$f.ps1") }
Add-Type -AssemblyName PresentationFramework, PresentationCore, WindowsBase
$xaml = @'
<Window xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml" xmlns:sh="clr-namespace:System.Windows.Shell;assembly=PresentationFramework"
 Title="Kolk" Width="1040" Height="690" WindowStartupLocation="CenterScreen" WindowStyle="None" ResizeMode="CanMinimize" Background="#001D33" FontFamily="Segoe UI" FontSize="14" Foreground="#F2F7FB" UseLayoutRounding="True" SnapsToDevicePixels="True">
 <sh:WindowChrome.WindowChrome><sh:WindowChrome CaptionHeight="52" CornerRadius="0" GlassFrameThickness="0,0,0,1" ResizeBorderThickness="0" UseAeroCaptionButtons="False"/></sh:WindowChrome.WindowChrome>
 <Window.Resources>
  <FontFamily x:Key="Ico">Segoe Fluent Icons, Segoe MDL2 Assets</FontFamily>
  <Style x:Key="Focus"><Setter Property="Control.Template"><Setter.Value><ControlTemplate><Border BorderBrush="#FFC46B" BorderThickness="2" CornerRadius="10" Margin="-3"/></ControlTemplate></Setter.Value></Setter></Style>
  <Style TargetType="Button"><Setter Property="Background" Value="#00365C"/><Setter Property="Foreground" Value="#F2F7FB"/><Setter Property="Padding" Value="18,10"/><Setter Property="Cursor" Value="Hand"/><Setter Property="FocusVisualStyle" Value="{StaticResource Focus}"/>
   <Setter Property="Template"><Setter.Value><ControlTemplate TargetType="Button"><Grid><Border x:Name="b" CornerRadius="8" Background="{TemplateBinding Background}"/><Border x:Name="h" CornerRadius="8" Background="White" Opacity="0"/><ContentPresenter Margin="{TemplateBinding Padding}" HorizontalAlignment="{TemplateBinding HorizontalContentAlignment}" VerticalAlignment="Center"/></Grid>
    <ControlTemplate.Triggers><Trigger Property="IsMouseOver" Value="True"><Setter TargetName="h" Property="Opacity" Value="0.09"/></Trigger><Trigger Property="IsPressed" Value="True"><Setter TargetName="h" Property="Opacity" Value="0.03"/></Trigger><Trigger Property="IsEnabled" Value="False"><Setter Property="Opacity" Value="0.4"/></Trigger></ControlTemplate.Triggers></ControlTemplate></Setter.Value></Setter></Style>
  <Style x:Key="Main" TargetType="Button" BasedOn="{StaticResource {x:Type Button}}"><Setter Property="Background" Value="#1873B6"/><Setter Property="Foreground" Value="White"/><Setter Property="FontWeight" Value="SemiBold"/><Setter Property="FontSize" Value="16"/><Setter Property="Padding" Value="34,13"/></Style>
  <Style x:Key="Cap" TargetType="Button" BasedOn="{StaticResource {x:Type Button}}"><Setter Property="Background" Value="Transparent"/><Setter Property="FontFamily" Value="{StaticResource Ico}"/><Setter Property="FontSize" Value="11"/><Setter Property="Width" Value="46"/><Setter Property="Height" Value="34"/><Setter Property="Padding" Value="0"/><Setter Property="sh:WindowChrome.IsHitTestVisibleInChrome" Value="True"/></Style>
  <Style x:Key="Tile" TargetType="Button" BasedOn="{StaticResource {x:Type Button}}"><Setter Property="Height" Value="196"/><Setter Property="Padding" Value="28,26"/><Setter Property="HorizontalContentAlignment" Value="Stretch"/></Style>
  <Style x:Key="H" TargetType="TextBlock"><Setter Property="FontSize" Value="32"/><Setter Property="FontWeight" Value="SemiBold"/><Setter Property="FontFamily" Value="Segoe UI Variable Display, Segoe UI"/></Style>
  <Style x:Key="P" TargetType="TextBlock"><Setter Property="TextWrapping" Value="Wrap"/><Setter Property="Foreground" Value="#A9C4D8"/><Setter Property="LineHeight" Value="21"/></Style>
  <Style x:Key="L" TargetType="TextBlock"><Setter Property="Foreground" Value="#A9C4D8"/><Setter Property="FontSize" Value="12.5"/><Setter Property="Margin" Value="0,0,0,4"/></Style>
  <Style x:Key="V" TargetType="TextBlock"><Setter Property="FontSize" Value="16"/><Setter Property="FontWeight" Value="SemiBold"/><Setter Property="TextTrimming" Value="CharacterEllipsis"/></Style>
  <Style x:Key="S" TargetType="TextBlock"><Setter Property="Foreground" Value="#7FA3BD"/><Setter Property="Margin" Value="0,0,30,0"/><Setter Property="VerticalAlignment" Value="Center"/></Style>
  <Style x:Key="Ic" TargetType="TextBlock"><Setter Property="FontFamily" Value="{StaticResource Ico}"/><Setter Property="Foreground" Value="#7CC4F5"/></Style>
  <Style TargetType="TextBox"><Setter Property="Foreground" Value="#F2F7FB"/><Setter Property="CaretBrush" Value="White"/><Setter Property="Background" Value="#00294A"/><Setter Property="SelectionBrush" Value="#1873B6"/>
   <Setter Property="Template"><Setter.Value><ControlTemplate TargetType="TextBox"><Border x:Name="b" CornerRadius="8" Background="{TemplateBinding Background}" BorderBrush="#2B5F86" BorderThickness="1"><ScrollViewer x:Name="PART_ContentHost" Margin="{TemplateBinding Padding}" VerticalAlignment="{TemplateBinding VerticalContentAlignment}"/></Border>
    <ControlTemplate.Triggers><Trigger Property="IsKeyboardFocused" Value="True"><Setter TargetName="b" Property="BorderBrush" Value="#7CC4F5"/></Trigger><Trigger Property="IsEnabled" Value="False"><Setter TargetName="b" Property="Opacity" Value="0.5"/></Trigger></ControlTemplate.Triggers></ControlTemplate></Setter.Value></Setter></Style>
  <Style TargetType="ListBoxItem"><Setter Property="Cursor" Value="Hand"/><Setter Property="FocusVisualStyle" Value="{StaticResource Focus}"/><Setter Property="HorizontalContentAlignment" Value="Stretch"/>
   <Setter Property="Template"><Setter.Value><ControlTemplate TargetType="ListBoxItem"><Border x:Name="b" CornerRadius="8" Background="Transparent" BorderBrush="Transparent" BorderThickness="1" Padding="14,0" Height="42"><DockPanel><Grid DockPanel.Dock="Left" Width="18" Height="18" Margin="0,0,14,0"><Ellipse x:Name="o" Stroke="#5F8CAB" StrokeThickness="1.5"/><Ellipse x:Name="d" Fill="White" Width="8" Height="8" Visibility="Collapsed"/></Grid><ContentPresenter VerticalAlignment="Center"/></DockPanel></Border>
    <ControlTemplate.Triggers><Trigger Property="IsMouseOver" Value="True"><Setter TargetName="b" Property="Background" Value="#002A49"/></Trigger><Trigger Property="IsSelected" Value="True"><Setter TargetName="b" Property="Background" Value="#00406E"/><Setter TargetName="b" Property="BorderBrush" Value="#3D8FC9"/><Setter TargetName="o" Property="Fill" Value="#1873B6"/><Setter TargetName="o" Property="Stroke" Value="#7CC4F5"/><Setter TargetName="d" Property="Visibility" Value="Visible"/></Trigger></ControlTemplate.Triggers></ControlTemplate></Setter.Value></Setter></Style>
  <Style TargetType="ProgressBar"><Setter Property="Height" Value="10"/><Setter Property="Template"><Setter.Value><ControlTemplate TargetType="ProgressBar"><Grid><Border x:Name="PART_Track" CornerRadius="5" Background="#00365C"/><Border x:Name="PART_Indicator" CornerRadius="5" HorizontalAlignment="Left" Background="#3FA0E0"/></Grid></ControlTemplate></Setter.Value></Setter></Style>
 </Window.Resources>
 <Grid><Grid.RowDefinitions><RowDefinition Height="52"/><RowDefinition/></Grid.RowDefinitions>
  <DockPanel Margin="40,0,10,0"><StackPanel DockPanel.Dock="Right" Orientation="Horizontal" VerticalAlignment="Center"><Button x:Name="Min" Style="{StaticResource Cap}" Content="&#xE921;" ToolTip="Minimieren"/><Button x:Name="Close" Style="{StaticResource Cap}" Content="&#xE8BB;" ToolTip="Schließen"/></StackPanel>
   <Image x:Name="Logo" Width="24" Height="24" Margin="0,0,11,0" RenderOptions.BitmapScalingMode="HighQuality"/><TextBlock Text="Kolk" FontWeight="SemiBold" FontSize="15" VerticalAlignment="Center"/><TextBlock x:Name="Ver" Foreground="#7FA3BD" FontSize="12.5" VerticalAlignment="Center" Margin="12,1,0,0"/>
   <StackPanel x:Name="Steps" Orientation="Horizontal" HorizontalAlignment="Right" Margin="0,0,20,0"><TextBlock x:Name="S1" Style="{StaticResource S}" Text="1  Dein PC"/><TextBlock x:Name="S2" Style="{StaticResource S}" Text="2  Installation"/><TextBlock x:Name="S3" Style="{StaticResource S}" Text="3  Loslegen"/></StackPanel></DockPanel>

  <Grid Grid.Row="1" Margin="40,18,40,32">
   <DockPanel x:Name="P1" Visibility="Collapsed">
    <StackPanel DockPanel.Dock="Top"><TextBlock x:Name="SetH" Style="{StaticResource H}" Text="Kolk einrichten"/>
     <Grid Margin="0,20,0,22"><Grid.ColumnDefinitions><ColumnDefinition Width="*"/><ColumnDefinition Width="200"/><ColumnDefinition Width="*"/></Grid.ColumnDefinitions>
      <StackPanel><TextBlock Style="{StaticResource L}" Text="Grafikkarte"/><TextBlock x:Name="HwGpu" Style="{StaticResource V}"/></StackPanel>
      <StackPanel Grid.Column="1" Margin="18,0"><TextBlock Style="{StaticResource L}" Text="Arbeitsspeicher"/><TextBlock x:Name="HwRam" Style="{StaticResource V}"/></StackPanel>
      <StackPanel Grid.Column="2"><TextBlock Style="{StaticResource L}" Text="Prozessor"/><TextBlock x:Name="HwCpu" Style="{StaticResource V}"/></StackPanel></Grid>
     <ListBox x:Name="Model" Background="Transparent" BorderThickness="0" Padding="0" Margin="-1,0" ScrollViewer.HorizontalScrollBarVisibility="Disabled" ScrollViewer.VerticalScrollBarVisibility="Disabled"/>
     <DockPanel Margin="0,10,0,0"><Button x:Name="Pack" DockPanel.Dock="Right" Content="Für anderen PC speichern" VerticalAlignment="Top" Margin="24,0,0,0" Padding="16,8" FontSize="13"/><TextBlock x:Name="ModelHint" Style="{StaticResource P}" VerticalAlignment="Center"/></DockPanel></StackPanel>
    <StackPanel VerticalAlignment="Bottom"><TextBlock x:Name="Err1" Style="{StaticResource P}" Foreground="#FFB9A8" Margin="0,0,0,8"/>
     <Grid><Grid.ColumnDefinitions><ColumnDefinition/><ColumnDefinition Width="250"/><ColumnDefinition Width="Auto"/></Grid.ColumnDefinitions>
      <StackPanel Margin="0,0,16,0"><TextBlock Style="{StaticResource L}" Text="Ordner"/><DockPanel Height="42"><Button x:Name="Browse" DockPanel.Dock="Right" Content="Ändern" Margin="8,0,0,0" Padding="16,0"/><TextBox x:Name="Path" Padding="10,0" VerticalContentAlignment="Center"/></DockPanel></StackPanel>
      <StackPanel Grid.Column="1" Margin="0,0,24,0"><TextBlock Style="{StaticResource L}" Text="Proxy (leer = aus Windows)"/><TextBox x:Name="Proxy" Height="42" Padding="10,0" VerticalContentAlignment="Center" ToolTip="Zum Beispiel proxy.firma.de:8080"/></StackPanel>
      <Button x:Name="Go" Grid.Column="2" VerticalAlignment="Bottom" Height="48" Padding="34,0" Style="{StaticResource Main}" Content="Installieren"/></Grid></StackPanel></DockPanel>

   <DockPanel x:Name="P2" Visibility="Collapsed">
    <StackPanel DockPanel.Dock="Top"><TextBlock x:Name="WorkH" Style="{StaticResource H}" Text="Installation läuft"/><TextBlock x:Name="WorkP" Style="{StaticResource P}" Margin="0,8,0,0"/>
     <StackPanel x:Name="Prog" Margin="0,54,0,0"><TextBlock x:Name="Big" FontSize="84" FontWeight="Light" FontFamily="Segoe UI Variable Display, Segoe UI" LineHeight="92" LineStackingStrategy="BlockLineHeight" Typography.NumeralAlignment="Tabular"/>
      <ProgressBar x:Name="Bar" Margin="0,14,0,16"/>
      <DockPanel><TextBlock x:Name="Stats" DockPanel.Dock="Right" FontSize="16" Typography.NumeralAlignment="Tabular"/><TextBlock x:Name="Now" FontSize="16" TextTrimming="CharacterEllipsis"/></DockPanel>
      <StackPanel x:Name="Phases" Orientation="Horizontal" Margin="0,44,0,0"><TextBlock x:Name="F1" Margin="0,0,40,0"/><TextBlock x:Name="F2" Margin="0,0,40,0"/><TextBlock x:Name="F3"/></StackPanel></StackPanel>
     <TextBox x:Name="ErrBox" Visibility="Collapsed" IsReadOnly="True" TextWrapping="Wrap" MaxHeight="330" VerticalScrollBarVisibility="Auto" Margin="0,28,0,0" Padding="16" Background="#3B2026" Foreground="#FFD3C8"/></StackPanel>
    <StackPanel Orientation="Horizontal" VerticalAlignment="Bottom" HorizontalAlignment="Right"><Button x:Name="Back" Content="Zurück" Visibility="Collapsed"/><Button x:Name="Stop" Content="Abbrechen"/></StackPanel></DockPanel>

   <DockPanel x:Name="P3" Visibility="Collapsed">
    <StackPanel DockPanel.Dock="Top"><TextBlock x:Name="DoneH" Style="{StaticResource H}"/><TextBlock x:Name="DoneP" Style="{StaticResource P}" Margin="0,8,0,0"/>
     <Grid Margin="0,28,0,0"><Grid.ColumnDefinitions><ColumnDefinition Width="5*"/><ColumnDefinition Width="18"/><ColumnDefinition Width="7*"/></Grid.ColumnDefinitions>
      <Button x:Name="Chat" Style="{StaticResource Tile}"><DockPanel Height="144"><TextBlock DockPanel.Dock="Top" Style="{StaticResource Ic}" Text="&#xE8BD;" FontSize="34"/><StackPanel VerticalAlignment="Bottom"><TextBlock Text="Chat" FontSize="23" FontWeight="SemiBold"/><TextBlock Style="{StaticResource P}" Text="Fragen stellen, Texte schreiben" Margin="0,4,0,0"/></StackPanel></DockPanel></Button>
      <Button x:Name="Code" Grid.Column="2" Style="{StaticResource Tile}" Background="#1873B6"><DockPanel Height="144"><TextBlock DockPanel.Dock="Top" Style="{StaticResource Ic}" Foreground="White" Text="&#xE943;" FontSize="34"/><StackPanel VerticalAlignment="Bottom"><TextBlock Text="Code" FontSize="23" FontWeight="SemiBold"/><TextBlock x:Name="Proj" Style="{StaticResource P}" Foreground="#E3F1FB" TextWrapping="NoWrap" TextTrimming="CharacterEllipsis" Margin="0,4,0,0"/></StackPanel></DockPanel></Button></Grid>
     <DockPanel Margin="0,12,0,0" LastChildFill="False"><Button x:Name="Folder" DockPanel.Dock="Right" Content="Anderen Projektordner wählen" Background="Transparent" Foreground="#7CC4F5" Padding="10,6"/></DockPanel>
     <Grid Margin="0,14,0,0"><Grid.ColumnDefinitions><ColumnDefinition Width="5*"/><ColumnDefinition Width="18"/><ColumnDefinition Width="3.5*"/><ColumnDefinition Width="3.5*"/></Grid.ColumnDefinitions>
      <StackPanel><TextBlock Style="{StaticResource L}" Text="Modell"/><TextBlock x:Name="RModel" Style="{StaticResource V}"/></StackPanel><StackPanel Grid.Column="2"><TextBlock Style="{StaticResource L}" Text="Tempo"/><TextBlock x:Name="RSpeed" Style="{StaticResource V}"/></StackPanel><StackPanel Grid.Column="3"><TextBlock Style="{StaticResource L}" Text="Gedächtnis"/><TextBlock x:Name="RCtx" Style="{StaticResource V}"/></StackPanel></Grid></StackPanel>
    <WrapPanel x:Name="Manage" VerticalAlignment="Bottom" Visibility="Collapsed"><Button x:Name="Upd" Content="Nach Updates suchen" Margin="0,0,10,0"/><Button x:Name="Chg" Content="Modell wechseln" Margin="0,0,10,0"/><Button x:Name="Tune" Content="Neu anpassen" Margin="0,0,10,0"/><Button x:Name="Free" Content="Speicher freigeben" Margin="0,0,10,0"/><Button x:Name="Old" Content="Vorherige Version"/></WrapPanel></DockPanel>
  </Grid></Grid></Window>
'@
$w = [Windows.Markup.XamlReader]::Parse($xaml); $ui = @{}
foreach ($m in [regex]::Matches($xaml, 'x:Name="(\w+)"')) { $n = $m.Groups[1].Value; if ($n -notin 'b', 'h', 'o', 'd' -and $n -notlike 'PART_*') { $ui[$n] = $w.FindName($n) } }
$global:KI.Console = $false
$ico = Join-Path $PSScriptRoot 'kolk.ico'; $w.Icon = [Windows.Media.Imaging.BitmapFrame]::Create([Uri]$ico)
$ui.Logo.Source = @([Windows.Media.Imaging.BitmapDecoder]::Create([Uri]$ico, 'None', 'OnLoad').Frames | Sort-Object PixelWidth)[-1]
$script:man = Read-Json (Join-Path $SourceDir 'manifest.json'); $script:job = $null; $script:hw = $null; $script:app = $SourceDir
$ui.Ver.Text = "Version $($man.version)"; $ui.Path.Text = $Root
Restore-Proxy $Root; if ($env:HTTPS_PROXY) { $ui.Proxy.Text = Hide-ProxyLogin $env:HTTPS_PROXY }; $script:proxyShown = $ui.Proxy.Text
function Show-Page([int]$n) {
    foreach ($i in 1..3) {
        $ui["P$i"].Visibility = if ($i -eq $n) { 'Visible' } else { 'Collapsed' }
        $ui["S$i"].Foreground = if ($i -eq $n) { '#FFFFFF' } else { '#7FA3BD' }; $ui["S$i"].FontWeight = if ($i -eq $n) { 'SemiBold' } else { 'Normal' }
    }
    if (-not $Screenshot -and [Windows.SystemParameters]::ClientAreaAnimation) {
        $ui["P$n"].BeginAnimation([Windows.UIElement]::OpacityProperty, (New-Object Windows.Media.Animation.DoubleAnimation 0, 1, ([Windows.Duration][TimeSpan]::FromMilliseconds(160))))
    }
}
function Add-Text($Panel, [string]$Text, [string]$Color, [double]$Size, [string]$Dock, [string]$Margin) {
    $t = New-Object Windows.Controls.TextBlock; $t.Text = $Text; $t.Foreground = $Color; $t.FontSize = $Size; $t.VerticalAlignment = 'Center'; $t.Margin = $Margin
    [Windows.Controls.DockPanel]::SetDock($t, $Dock); $null = $Panel.Children.Add($t); return $t
}
function Show-Setup {
    if (-not $script:hw) { $script:hw = Get-Hardware }
    $g = @($hw.Gpus)[0]; $ui.HwGpu.Text = if ($g) { "$($g.Name) ($([math]::Round($g.VramMiB / 1024)) GB)" } else { 'keine erkannt' }
    $ui.HwRam.Text = "$([math]::Round($hw.RamGiB)) GB"; $ui.HwCpu.Text = $hw.Cpu
    $best = Select-Profile $man $hw; $ui.Model.Items.Clear()
    # Liegt ein passendes Modell neben der Setup-Datei, ist es gemeint. Sonst die Empfehlung.
    $dirs = @((Join-Path $SourceDir 'payload\models')); $take = $best
    if ($best -and $Mode -eq 'install' -and -not (Test-ProfileReady $best $dirs $man)) {
        $vram = [int]$(if ($x = Get-MainGpu $hw) { $x.VramMiB } else { 0 })
        $near = @($man.profiles | Where-Object { $_.minVramMiB -le $vram -and $_.minRamGiB -le $hw.RamGiB -and (Test-ProfileReady $_ $dirs $man) })[0]; if ($near) { $take = $near }
    }
    foreach ($p in $man.profiles) {
        if ($p.minRamGiB -gt $hw.RamGiB) { continue }
        $gb = [math]::Round((@($p.files) + @($p.draft) | Where-Object { $_ } | Measure-Object size -Sum).Sum / 1e9)
        $i = New-Object Windows.Controls.ListBoxItem; $i.Tag = $p; $row = New-Object Windows.Controls.DockPanel; $isBest = $best -and $p.id -eq $best.id
        $x = Add-Text $row "$gb GB" '#F2F7FB' 14 'Right' '16,0,0,0'; $x.Width = 44; $x.TextAlignment = 'Right'
        $null = Add-Text $row $(if ($isBest) { 'Empfohlen für diesen PC' } else { $p.hint }) $(if ($isBest) { '#9AD3FA' } else { '#A9C4D8' }) 13 'Right' '16,0,0,0'
        $x = Add-Text $row $p.title '#F2F7FB' 15 'Left' '0'; $x.FontWeight = 'SemiBold'; $i.Content = $row; [Windows.Automation.AutomationProperties]::SetName($i, "$($p.title), $gb GB, $($p.hint)")
        $null = $ui.Model.Items.Add($i); if ($take -and $p.id -eq $take.id) { $ui.Model.SelectedItem = $i }
    }
    if (-not $best) { $ui.Go.IsEnabled = $false; $ui.Err1.Text = 'Dieser PC hat zu wenig Arbeitsspeicher. Nötig sind mindestens 8 GB RAM.' }
    Show-Page 1
}
$ui.Model.Add_SelectionChanged({ $p = $ui.Model.SelectedItem.Tag; if (-not $p) { return }
        $dirs = @((Join-Path $SourceDir 'payload\models'), (Join-Path $ui.Path.Text 'models')); $alt = Get-OllamaProfile $p
        $there = (Test-ProfileReady $p $dirs $man) -or ($alt -and (Test-ProfileReady $alt $dirs $man))
        $ui.ModelHint.Text = "$(if ($there) { 'Das Modell liegt schon bereit, Internet ist nicht nötig.' } else { 'Das Modell wird von Hugging Face geladen, oder von Ollama, falls das gesperrt ist. Admin-Rechte sind nicht nötig.' })" })
function Format-Rest([double]$Sec) { if ($Sec -lt 60) { 'noch unter 1 Minute' } elseif ($Sec -lt 5400) { "noch etwa $([math]::Ceiling($Sec / 60)) Min." } else { "noch etwa $([math]::Round($Sec / 3600, 1)) Std." } }
function Show-Progress {
    $pct = [double]$global:KI.Pct; $ui.Bar.IsIndeterminate = $false; $ui.Bar.Value = if ($pct -ge 0) { [math]::Min(100, $pct) } else { 0 }
    $ui.Big.Text = if ($pct -ge 0) { '{0:N0} %' -f [math]::Min(100, [math]::Floor($pct)) } else { ' ' }
    $l = $global:KI.Load
    if ($l) {
        $ui.Now.Text = $l.Name; $rest = if ($l.Speed -gt 0.05) { ', ' + (Format-Rest (($l.Size - $l.Done) / 1MB / $l.Speed)) } else { '' }
        $ui.Stats.Text = '{0:N1} von {1:N1} GB, {2:N0} MB/s{3}' -f ($l.Done / 1e9), ($l.Size / 1e9), $l.Speed, $rest
    } else { $ui.Now.Text = $global:KI.Text; $ui.Stats.Text = '' }
    $ph = [int]$global:KI.Phase; $ui.Phases.Visibility = if ($ph) { 'Visible' } else { 'Collapsed' }; $names = '', 'Programme', 'Modell', 'Start und Messung'
    foreach ($i in 1..3) { $f = $ui["F$i"]; $f.Text = $(if ($i -lt $ph) { [string][char]0x2713 + '  ' } else { '' }) + $names[$i]; $f.Foreground = if ($i -eq $ph) { '#FFFFFF' } elseif ($i -lt $ph) { '#9AD3FA' } else { '#7FA3BD' }; $f.FontWeight = if ($i -eq $ph) { 'SemiBold' } else { 'Normal' } }
}
# Lange Arbeit läuft in einem eigenen Runspace, damit das Fenster bedienbar bleibt.
function Start-Job2([string]$Title, [string]$Code, [hashtable]$Vars, [scriptblock]$Done, [string]$Info = '') {
    $ui.WorkH.Text = $Title; $ui.ErrBox.Visibility = 'Collapsed'; $ui.Back.Visibility = 'Collapsed'; $ui.Stop.Visibility = 'Visible'; $ui.Stop.IsEnabled = $true; $ui.Prog.Visibility = 'Visible'; $ui.Now.Text = ''; $ui.Stats.Text = ''; $ui.Big.Text = ''; $ui.WorkP.Text = $Info
    $global:KI.Cancel = $false; $global:KI.Text = 'Wird vorbereitet'; $global:KI.Pct = -1; $global:KI.Phase = 0; $global:KI.Load = $null; Show-Progress; Show-Page 2
    $rs = [runspacefactory]::CreateRunspace(); $rs.ApartmentState = 'STA'; $rs.Open(); $rs.SessionStateProxy.SetVariable('KI', $global:KI); $rs.SessionStateProxy.SetVariable('ScriptDir', $PSScriptRoot)
    foreach ($k in $Vars.Keys) { $rs.SessionStateProxy.SetVariable($k, $Vars[$k]) }
    $ps = [powershell]::Create(); $ps.Runspace = $rs
    $null = $ps.AddScript("foreach (`$f in 'lib','server','agent','install') { . (Join-Path `$ScriptDir `"`$f.ps1`") }`n$Code")
    $script:job = @{ ps = $ps; h = $ps.BeginInvoke(); done = $Done }
}
$tick = New-Object Windows.Threading.DispatcherTimer; $tick.Interval = [TimeSpan]::FromMilliseconds(250)
$tick.Add_Tick({
        if (-not $script:job) { return }
        Show-Progress
        if (-not $script:job.h.IsCompleted) { return }
        $j = $script:job; $script:job = $null; $res = $null; $err = $null
        try { $res = @($j.ps.EndInvoke($j.h))[-1] } catch { $e = $_.Exception; while ($e.InnerException) { $e = $e.InnerException }; $err = $e.Message }
        $j.ps.Runspace.Dispose(); $j.ps.Dispose()
        if ($err) { $ui.WorkH.Text = 'Das hat nicht geklappt'; $ui.Prog.Visibility = 'Collapsed'; $ui.WorkP.Text = ''; $ui.ErrBox.Text = $err; $ui.ErrBox.Visibility = 'Visible'; $ui.Stop.Visibility = 'Collapsed'; $ui.Back.Visibility = 'Visible'
            if ($global:KI.Cancel) { $ui.WorkH.Text = 'Abgebrochen'; $ui.WorkP.Text = 'Schon geladene Teile bleiben erhalten. Beim nächsten Mal geht es dort weiter.'; $ui.ErrBox.Visibility = 'Collapsed' } }
        else { & $j.done $res }
    })
function Show-Project { $d = Get-LastFolder $script:Root; $ui.Proj.Text = if ($d) { "Weiter in $d" } else { 'Projektordner wählen und loslegen' }; $ui.Folder.Visibility = if ($d) { 'Visible' } else { 'Hidden' } }
function Show-Done($i, [bool]$Managing) {
    $ui.RModel.Text = $i.Model; $ui.RSpeed.Text = "$('{0:N0}' -f [double]$i.Speed) Token pro Sekunde"; $ui.RCtx.Text = "$('{0:N0}' -f [int]$i.Ctx) Token"
    $ui.DoneH.Text = if ($Managing) { 'Was möchtest du machen?' } else { 'Deine KI ist bereit' }
    $ui.DoneP.Text = if ($Managing) { 'Alles läuft nur auf diesem PC.' } else { 'Auf dem Desktop findest du jetzt "Kolk", "Kolk Chat" und "Kolk Code".' }
    $ui.Manage.Visibility = if ($Managing) { 'Visible' } else { 'Collapsed' }; Show-Project; Show-Page 3
}
function Show-Manage {
    $v = [IO.File]::ReadAllText((Join-Path $script:Root 'app\aktuell.txt')).Trim(); $script:app = Join-Path $script:Root "app\$v"; $i = Get-Install $script:app; $script:man = Read-Json "$($script:app)\manifest.json"
    $ui.Ver.Text = "Version $v"; $ui.Steps.Visibility = 'Hidden'; Show-Done ([pscustomobject]@{ Model = $i.profile.title; Speed = $i.speed; Ctx = $i.ctx }) $true
}
function Start-Install([string]$Src, [string]$Id, [string]$Title, [bool]$Managing) {
    $script:Root = $ui.Path.Text.Trim(); $script:mng = $Managing
    Start-Job2 $Title 'foreach ($f in "lib", "server", "agent", "install") { . (Join-Path $Src "scripts\$f.ps1") }; Install-Kolk $R $Src $Id $Net $Links' @{ R = $script:Root; Src = $Src; Id = $Id; Net = -not $Offline; Links = -not $AutoTest } { param($r) $script:app = Join-Path $r.Root "app\$($r.Version)"; if ($script:mng) { Show-Manage } else { Show-Done $r $false } } 'Du kannst nebenbei weiterarbeiten. Ein abgebrochener Download geht später an derselben Stelle weiter.'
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
$ui.Browse.Add_Click({ Add-Type -AssemblyName System.Windows.Forms; $d = New-Object Windows.Forms.FolderBrowserDialog; if ($d.ShowDialog() -eq 'OK') { $ui.Path.Text = Join-Path $d.SelectedPath 'Kolk' } })
$ui.Pack.Add_Click({
        Add-Type -AssemblyName System.Windows.Forms; $d = New-Object Windows.Forms.FolderBrowserDialog; $d.Description = 'USB-Stick oder Ordner für das Offline-Paket wählen'; if ($d.ShowDialog() -ne 'OK') { return }
        $p = $ui.Model.SelectedItem.Tag; Start-Job2 'Offline-Paket wird erstellt' 'New-Package $Ziel @($P)' @{ Ziel = (Join-Path $d.SelectedPath 'Kolk Offline'); P = $p } { param($start)
            $ui.WorkH.Text = 'Das Offline-Paket ist fertig'; $ui.Prog.Visibility = 'Collapsed'; $ui.Stop.Visibility = 'Collapsed'; $ui.Back.Visibility = 'Visible'
            $ui.WorkP.Text = "Nimm den Ordner `"Kolk Offline`" mit zum anderen PC und starte dort $start. Internet und Admin-Rechte sind nicht nötig." } 'Das Paket enthält Kolk, alle Programme und das gewählte Modell.'
    })
$ui.Stop.Add_Click({ $global:KI.Cancel = $true; $ui.Stop.IsEnabled = $false })
$ui.Back.Add_Click({ if ($Mode -eq 'manage') { Show-Manage } elseif ($script:app -and (Test-Path (Join-Path $script:app 'install.json'))) { Show-Home } else { Show-Page 1 } })
$ui.Close.Add_Click({ $w.Close() })
# Start direkt aus dem Fenster, ohne Konsole. Danach geht es zurück zur Startseite.
function Show-Home {
    # Direkt über "Kolk Chat" oder "Kolk Code" geöffnet: Das Fenster hat nur den Start angezeigt.
    if ($Start) { $w.Close(); return }
    if ($Mode -eq 'manage') { Show-Manage } else { Show-Page 3; Show-Project }
    # Belegen andere Programme so viel Grafikspeicher, dass das Modell nicht mehr ganz auf die Karte passt, wird es langsam. Das soll man sehen.
    $st = Get-State $script:Root
    if ($st -and $st.knapp) { $ui.DoneP.Text = 'Andere Programme belegen gerade viel Grafikspeicher, deshalb läuft die KI langsamer. Schließe sie und klicke auf "Speicher freigeben", dann startet sie wieder mit voller Leistung.' }
}
function Open-Code([string]$Dir) {
    if (-not $Dir) { $Dir = Select-Folder; if (-not $Dir) { return } }
    Write-Text (Join-Path $script:Root 'state\ordner.txt') $Dir
    Start-Job2 'Kolk Code wird gestartet' 'Start-AgentWindow $R $A $D' @{ R = $script:Root; A = $script:app; D = $Dir } { Show-Home } 'Beim ersten Mal lädt das Modell in den Speicher. Das dauert meist unter einer Minute.'
}
$ui.Chat.Add_Click({ Start-Job2 'Kolk Chat wird gestartet' '(Confirm-Server $R $A).port' @{ R = $script:Root; A = $script:app } { param($port) if ($AutoTest) { $script:port = $port } else { Start-Process "http://127.0.0.1:$port/" }; Show-Home } 'Beim ersten Mal lädt das Modell in den Speicher. Das dauert meist unter einer Minute.' })
$ui.Code.Add_Click({ Open-Code (Get-LastFolder $script:Root) }); $ui.Folder.Add_Click({ Open-Code '' }); $ui.Min.Add_Click({ $w.WindowState = 'Minimized' })
$ui.Free.Add_Click({ Start-Job2 'Speicher wird freigegeben' 'Stop-AgentWindow $R; Stop-Server $R' @{ R = $script:Root } { Show-Manage } })
$ui.Tune.Add_Click({ Start-Job2 'Neue Anpassung' 'Stop-AgentWindow $R; Stop-Server $R; $t = Join-Path $R "state\tuning.json"; if (Test-Path $t) { Remove-Item $t }; $s = Confirm-Server $R $A; $i = Get-Install $A; $i | Add-Member speed (Measure-Speed $s.port) -Force; $i | Add-Member ctx $s.ctx -Force; Write-Json "$A\install.json" $i' @{ R = $script:Root; A = $script:app } { Show-Manage } })
$ui.Chg.Add_Click({ $ui.Path.IsEnabled = $false; $ui.Browse.IsEnabled = $false; $ui.Go.Content = 'Wechseln'; $ui.Pack.Visibility = 'Collapsed'; $ui.SetH.Text = 'Modell wechseln'; Show-Setup })
$ui.Upd.Add_Click({ Start-Job2 'Updates' '$u = Get-Update $R $A; if ($u) { $u } else { [pscustomobject]@{ Version = "" } }' @{ R = $script:Root; A = $script:app } { param($u)
            if (-not $u.Version) { Show-Manage; $ui.DoneP.Text = 'Alles ist aktuell.'; return }
            Start-Install $u.Dir (Get-Install $script:app).profile.id "Update auf $($u.Version)" $true } })
$ui.Old.Add_Click({ $f = Join-Path $script:Root 'app\vorher.txt'; if (-not (Test-Path $f)) { $ui.DoneP.Text = 'Es gibt keine frühere Version.'; return }
        Start-Job2 'Vorherige Version' 'Stop-AgentWindow $R; Stop-Server $R; $f = "$R\app\vorher.txt"; $c = "$R\app\aktuell.txt"; $a = [IO.File]::ReadAllText($f).Trim(); $b = [IO.File]::ReadAllText($c).Trim(); Write-Text $c $a; Write-Text $f $b' @{ R = $script:Root } { Show-Manage } })
$w.Add_Closing({ if ($script:job) { $global:KI.Cancel = $true; $_.Cancel = $true; $ui.Stop.IsEnabled = $false; $ui.WorkP.Text = 'Wird abgebrochen. Danach kannst du das Fenster schließen.' } })
if ($Mode -eq 'manage') { Show-Manage } else { Show-Setup }
if ($Start -in 'chat', 'code') { $w.Add_ContentRendered({ $ui[$Start].RaiseEvent((New-Object Windows.RoutedEventArgs ([Windows.Controls.Primitives.ButtonBase]::ClickEvent))) }) }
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
                if ($script:n -eq 2) { $b = if ($Klick) { $ui[$Klick] } elseif ($Mode -eq 'manage') { $ui.Free } else { $ui.Go }; $b.RaiseEvent((New-Object Windows.RoutedEventArgs ([Windows.Controls.Primitives.ButtonBase]::ClickEvent))) }
                if ($AbbruchNach -and $script:job -and $global:KI.Load -and ++$script:seen -eq $AbbruchNach) { Save-Picture ($Screenshot -replace '\.png$', '-laedt.png'); [Console]::WriteLine("Anzeige: $($ui.Big.Text) | $($ui.Now.Text) | $($ui.Stats.Text)"); $ui.Stop.RaiseEvent((New-Object Windows.RoutedEventArgs ([Windows.Controls.Primitives.ButtonBase]::ClickEvent))) }
                if ($script:n -gt 4 -and -not $script:job -and ($ui.P3.Visibility -eq 'Visible' -or $ui.Back.Visibility -eq 'Visible')) { $check.Stop(); Save-Picture $Screenshot; [Console]::WriteLine("Ergebnis: $($ui.DoneH.Text) | $($ui.ErrBox.Text) | $($ui.RModel.Text) | $($ui.Proj.Text) | $script:port"); if ($ui.Back.Visibility -eq 'Visible') { $ui.Back.RaiseEvent((New-Object Windows.RoutedEventArgs ([Windows.Controls.Primitives.ButtonBase]::ClickEvent))); [Console]::WriteLine("Zurück: Seite 1 $($ui.P1.Visibility)") }; $w.Close() } })
        $check.Start(); $tick.Start(); $null = $w.ShowDialog(); $tick.Stop(); return
    }
    if ($Page -eq '2') { $global:KI.Pct = 43.4; $global:KI.Phase = 2; $global:KI.Load = @{ Name = 'Muse Glimmer 1.5 30B'; Done = 5.5e9; Size = 12.6e9; Speed = 34.9 }; $ui.WorkP.Text = 'Du kannst nebenbei weiterarbeiten. Ein abgebrochener Download geht später an derselben Stelle weiter.'; Show-Progress; Show-Page 2 }
    if ($Page -eq 'fehler') { $ui.WorkH.Text = 'Das hat nicht geklappt'; $ui.Prog.Visibility = 'Collapsed'; $ui.Stop.Visibility = 'Collapsed'; $ui.Back.Visibility = 'Visible'; $ui.ErrBox.Visibility = 'Visible'; $ui.ErrBox.Text = 'Das KI-Programm ließ sich nicht laden. Keine Verbindung zum Server oder Proxy.'; Show-Page 2 }
    $w.Show(); Save-Picture $Screenshot; $w.Close(); return
}
$tick.Start(); $null = $w.ShowDialog(); $tick.Stop()
