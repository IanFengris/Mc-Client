# Sends keys to a development game started by smoke.sh and saves a screenshot of it, without taking focus.
# Usage: powershell -File tools/window.ps1 -Version 1.21.4 -Key B -Shot shot.png [-Close]
# Without -Real, a sent Shift is released at once by the game, and 26.3+ ignores sent keys altogether.
param([string]$Version, [string]$Key, [string]$Shot, [switch]$Close, [switch]$Real)

Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public struct Rect { public int Left, Top, Right, Bottom; }
public class Win {
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out Rect rect);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr window, IntPtr dc, uint flags);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern void keybd_event(byte virtualKey, byte scanCode, uint flags, UIntPtr extra);
}
"@
[Win]::SetProcessDPIAware() | Out-Null

# Only games of this checkout, so work in another copy of the repository is left alone.
$folder = (Join-Path (Split-Path $PSScriptRoot) "versions\$Version\").Replace('/', '\')
$process = Get-CimInstance Win32_Process -Filter "name = 'java.exe' or name = 'javaw.exe'" |
    Where-Object { $_.CommandLine -and $_.CommandLine.Replace('\\', '\').Replace('/', '\').Contains($folder) } |
    ForEach-Object { Get-Process -Id $_.ProcessId } |
    Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
if (-not $process) { "no game window for $Version"; exit 1 }
$window = $process.MainWindowHandle

# Name = virtual key, scan code.
$keys = @{ RightShift = 0x10, 0x36; Escape = 0x1B, 0x01; F5 = 0x74, 0x3F; C = 0x43, 0x2E; B = 0x42, 0x30; W = 0x57, 0x11 }
if ($Key -and $Real) {
    # A real key press: needed for Shift and for 26.x. Only sent when the game really has the focus.
    $virtual, $scan = $keys[$Key]
    # Windows only lets a process take the focus right after an input event, so tap Alt first.
    [Win]::keybd_event(0x12, 0, 0, [UIntPtr]::Zero); [Win]::keybd_event(0x12, 0, 2, [UIntPtr]::Zero)
    [Win]::SetForegroundWindow($window) | Out-Null
    Start-Sleep -Milliseconds 500
    if ([Win]::GetForegroundWindow() -ne $window) { "could not focus the game, nothing sent"; exit 1 }
    [Win]::keybd_event($virtual, $scan, 0, [UIntPtr]::Zero)
    Start-Sleep -Milliseconds 200
    [Win]::keybd_event($virtual, $scan, 2, [UIntPtr]::Zero)
    Start-Sleep -Seconds 1
} elseif ($Key) {
    $virtual, $scan = $keys[$Key]
    $down = [IntPtr](1 -bor ($scan -shl 16))
    $up = [IntPtr]([long](1 -bor ($scan -shl 16)) -bor 0xC0000000L)
    [Win]::PostMessage($window, 0x100, [IntPtr]$virtual, $down) | Out-Null
    Start-Sleep -Milliseconds 200
    [Win]::PostMessage($window, 0x101, [IntPtr]$virtual, $up) | Out-Null
    Start-Sleep -Seconds 1
}
if ($Shot) {
    $rect = New-Object Rect
    [Win]::GetWindowRect($window, [ref]$rect) | Out-Null
    $bitmap = New-Object System.Drawing.Bitmap ($rect.Right - $rect.Left), ($rect.Bottom - $rect.Top)
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    $dc = $graphics.GetHdc(); [Win]::PrintWindow($window, $dc, 2) | Out-Null; $graphics.ReleaseHdc($dc)
    $bitmap.Save((Join-Path (Get-Location) $Shot))
    "saved $Shot, title: $($process.MainWindowTitle)"
}
if ($Close) { [Win]::PostMessage($window, 0x10, [IntPtr]::Zero, [IntPtr]::Zero) | Out-Null; "closed" }
