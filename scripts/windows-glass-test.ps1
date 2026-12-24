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
[DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string type, string title);
'@
[Win.Api]::SetProcessDPIAware() | Out-Null
$out = New-Item -ItemType Directory -Force "$PSScriptRoot/../target/glass-window"
$exe = "$PSScriptRoot/../target/debug/eayui-glass-window.exe"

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
$cases = @(
  @('opaque', ''), @('clear', ''), @('clear', 'through'), @('acrylic', ''), @('mica', ''),
  @('acrylic', 'region'), @('brush', '')
)
foreach ($case in $cases) {
  $mode, $probe = $case
  $env:EAYUI_PROBE = $probe
  $name = if ($probe) { "$mode-$probe" } else { $mode }
  $run = if ($mode -eq 'brush') { $exe.Replace('glass-window.exe', 'glass-probe.exe') } else { $exe }
  $app = Start-Process $run $mode -PassThru -RedirectStandardError "$out/$name.log"
  Wait-Desktop 3000
  if ($app.HasExited) { $failed += "$name stopped: $(Get-Content "$out/$name.log" -Raw)"; continue }
  # The app opened a console window, which must not cover the board.
  $back.Activate()
  Wait-Desktop 1000
  $blue, $orange = Save-Screen $name
  $shows = (Test-Near $blue 0 90 255) -and (Test-Near $orange 255 160 0)
  if ($mode -eq 'clear' -and -not $shows) { $failed += 'clear: the desktop does not show through' }
  if ($mode -notin 'clear', 'brush' -and $shows) { $failed += "${name}: the desktop shows through unchanged" }
  if ($mode -ne 'opaque') {
    $window = [Win.Api]::FindWindow([NullString]::Value, 'eayui glass window')
    [Win.Api]::SetForegroundWindow($window) | Out-Null
    Wait-Desktop 700
    Write-Host "active: $([Win.Api]::GetForegroundWindow() -eq $window)"
    Save-Screen "$name-active" | Out-Null
  }
  Stop-Process $app
  Get-Content "$out/$name.log"
}
$back.Close()
if ($failed) { throw ($failed -join "`n") }
