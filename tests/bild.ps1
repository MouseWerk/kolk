# Speichert das Fenster eines Programms als PNG, auch wenn es verdeckt ist. Aufruf: bild.ps1 <Prozessnummer> <Datei>
param([int]$Id, [string]$File)
Add-Type -AssemblyName System.Drawing
Add-Type 'using System;using System.Runtime.InteropServices;public class B{[DllImport("user32.dll")]public static extern bool PrintWindow(IntPtr h,IntPtr d,int f);[DllImport("user32.dll")]public static extern bool GetWindowRect(IntPtr h,out R r);[DllImport("user32.dll")]public static extern bool SetProcessDPIAware();public struct R{public int a,b,c,d;}}'
[void][B]::SetProcessDPIAware(); $h = (Get-Process -Id $Id).MainWindowHandle; $r = New-Object B+R; [void][B]::GetWindowRect($h, [ref]$r)
$b = New-Object Drawing.Bitmap ($r.c - $r.a), ($r.d - $r.b); $g = [Drawing.Graphics]::FromImage($b); $d = $g.GetHdc(); [void][B]::PrintWindow($h, $d, 2); $g.ReleaseHdc($d); $b.Save($File); $g.Dispose(); $b.Dispose()
