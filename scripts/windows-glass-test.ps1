# Shows examples/glass-window in front of a checkerboard on a Windows desktop, keeps pictures of
# the screen and checks what shows through.
#
#   cargo build -p eayui-glass-window; ./scripts/windows-glass-test.ps1
#
# The pictures go to target/glass-window.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Win -Name Api -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
[DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern int SetWindowRgn(IntPtr window, IntPtr region, bool redraw);
[DllImport("gdi32.dll")] public static extern IntPtr CreateRoundRectRgn(int l, int t, int r, int b, int w, int h);
'@
[Win.Api]::SetProcessDPIAware() | Out-Null
$out = New-Item -ItemType Directory -Force "$PSScriptRoot/../target/glass-window"
$exe = "$PSScriptRoot/../target/debug/eayui-glass-window.exe"
Set-ItemProperty HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize EnableTransparency 1

# Sharp squares of 40 pixels, so that blur is easy to tell from a clear view.
$board = New-Object System.Drawing.Bitmap 80, 80
$paint = [System.Drawing.Graphics]::FromImage($board)
$paint.Clear([System.Drawing.Color]::FromArgb(255, 160, 0))
$blue = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(0, 90, 255))
$paint.FillRectangle($blue, 0, 0, 40, 40)
$paint.FillRectangle($blue, 40, 40, 40, 40)
$back = New-Object System.Windows.Forms.Form -Property @{
  FormBorderStyle = 'None'; StartPosition = 'Manual'; BackgroundImage = $board
  Bounds = New-Object System.Drawing.Rectangle 80, 80, 800, 600
}
$back.Show()

function Wait-Desktop([int]$ms) {
  $until = (Get-Date).AddMilliseconds($ms)
  while ((Get-Date) -lt $until) { [System.Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 50 }
}

function Save-Screen([string]$name) {
  $picture = New-Object System.Drawing.Bitmap 960, 720
  [System.Drawing.Graphics]::FromImage($picture).CopyFromScreen(0, 0, 0, 0, $picture.Size)
  $picture.Save("$out/$name.png")
  # The middle of a blue and of an orange square, at the left edge of the window.
  $orange = $picture.GetPixel(220, 260); $blue = $picture.GetPixel(220, 300)
  Write-Host "${name}: $blue $orange"
  return $blue, $orange
}

function Test-Near($color, [int]$r, [int]$g, [int]$b) {
  [Math]::Abs($color.R - $r) + [Math]::Abs($color.G - $g) + [Math]::Abs($color.B - $b) -le 12
}

$failed = @()
foreach ($mode in 'opaque', 'clear', 'acrylic', 'mica') {
  $app = Start-Process $exe $mode -PassThru -RedirectStandardError "$out/$mode.log"
  Wait-Desktop 5000
  if ($app.HasExited) { $failed += "$mode stopped: $(Get-Content "$out/$mode.log" -Raw)"; continue }
  $app.Refresh()
  $window = $app.MainWindowHandle
  [Win.Api]::SetForegroundWindow($window) | Out-Null
  Wait-Desktop 1000
  Write-Host "$mode is in front: $([Win.Api]::GetForegroundWindow() -eq $window)"
  $blue, $orange = Save-Screen $mode
  $shows = (Test-Near $blue 0 90 255) -and (Test-Near $orange 255 160 0)
  if ($mode -eq 'clear' -and -not $shows) { $failed += 'clear: the desktop does not show through' }
  if ($mode -ne 'clear' -and $shows) { $failed += "${mode}: the desktop shows through unchanged" }
  if ($mode -ne 'opaque') {
    $back.Activate()
    Wait-Desktop 1000
    Save-Screen "$mode-inactive" | Out-Null
    [Win.Api]::SetWindowRgn($window, [Win.Api]::CreateRoundRectRgn(0, 0, 400, 240, 60, 60), $true) | Out-Null
    [Win.Api]::SetForegroundWindow($window) | Out-Null
    Wait-Desktop 1000
    Save-Screen "$mode-region" | Out-Null
  }
  Stop-Process $app
  Get-Content "$out/$mode.log"
}
$back.Close()
if ($failed) { throw ($failed -join "`n") }
