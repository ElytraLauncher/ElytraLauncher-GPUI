Add-Type @"
using System;
using System.Runtime.InteropServices;
public struct RECT { public int Left, Top, Right, Bottom; }
public class M {
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, uint dx, uint dy, uint d, IntPtr e);
  [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint flags);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
}
"@
$p = Get-Process elytra-gpui -ErrorAction Stop
$h = $p.MainWindowHandle
[M]::SetWindowPos($h, [IntPtr](-1), 0, 0, 0, 0, 0x0001 -bor 0x0002) | Out-Null
[M]::SetForegroundWindow($h) | Out-Null
Start-Sleep -Milliseconds 300
$r = New-Object RECT
[M]::GetWindowRect($h, [ref]$r) | Out-Null
$cx = [int](($r.Left + $r.Right) / 2)
$cy = [int](($r.Top + $r.Bottom) / 2)
Write-Output ("drag center=" + $cx + "," + $cy)
[M]::SetCursorPos($cx, $cy) | Out-Null
Start-Sleep -Milliseconds 100
[M]::mouse_event(0x0002, 0, 0, 0, [IntPtr]::Zero)
for ($i = 1; $i -le 40; $i++) {
  [M]::SetCursorPos($cx + $i * 4, $cy - $i * 2) | Out-Null
  Start-Sleep -Milliseconds 16
}
[M]::mouse_event(0x0004, 0, 0, 0, [IntPtr]::Zero)
Write-Output 'dragged'
