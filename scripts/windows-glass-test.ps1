# Shows examples/glass-window in front of a checkerboard on a Windows desktop, keeps pictures of
# the screen and checks what shows through.
#
#   cargo build -p eayui-glass-window; ./scripts/windows-glass-test.ps1
#
# The pictures go to target/glass-window. Glass needs Windows 11 and "Transparency effects" to be on;
# see ci.yml for a computer without a graphics card. The panel only grows with "Animation effects" on.
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Win -Name Api -MemberDefinition @'
[DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
[DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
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
  return $picture
}

function Test-Near($color, [int]$r, [int]$g, [int]$b) {
  [Math]::Abs($color.R - $r) + [Math]::Abs($color.G - $g) + [Math]::Abs($color.B - $b) -le 12
}

# Whether blue and orange show through unchanged at these two places.
function Test-Clear($picture, [int[]]$blue, [int[]]$orange) {
  $b = $picture.GetPixel($blue[0], $blue[1]); $o = $picture.GetPixel($orange[0], $orange[1])
  Write-Host "  $b $o"
  (Test-Near $b 0 90 255) -and (Test-Near $o 255 160 0)
}

# In the top corners the blur is still tinted by the square there: blue in one, orange in the other.
function Test-Blurred($picture, [int[]]$blue, [int[]]$orange) {
  $b = $picture.GetPixel($blue[0], $blue[1]); $o = $picture.GetPixel($orange[0], $orange[1])
  Write-Host "  $b $o"
  ($b.B - $o.B -gt 5) -and ($o.R - $b.R -gt 5) -and
    -not (Test-Near $b 0 90 255) -and -not (Test-Near $o 255 160 0)
}

$failed = @()
foreach ($mode in 'opaque', 'clear', 'glass', 'panel') {
  $app = Start-Process $exe $mode -PassThru -RedirectStandardError "$out/$mode.log"
  Wait-Desktop 4000
  # The app opened a console window, which must not cover the board.
  $back.Activate()
  Wait-Desktop 1000
  if ($mode -eq 'panel') {
    # On the way, the glass must not be where the panel will be later.
    Write-Host 'panel-growing:'
    if (-not (Test-Clear (Save-Screen 'panel-growing') (632, 208) (248, 208))) { $failed += 'panel-growing: the glass is ahead of the panel' }
    Wait-Desktop 6000
  }
  if ($app.HasExited) { $failed += "$mode stopped: $(Get-Content "$out/$mode.log" -Raw)"; continue }
  foreach ($name in $mode, "$mode-active") {
    if ($name -ne $mode) {
      [Win.Api]::SetForegroundWindow([Win.Api]::FindWindow([NullString]::Value, 'eayui glass window')) | Out-Null
      Wait-Desktop 1000
    }
    $picture = Save-Screen $name
    Write-Host "${name}:"
    # At the left edge of the window, which is beside the panel.
    $shows = Test-Clear $picture (220, 300) (220, 260)
    if ($mode -in 'clear', 'panel' -and -not $shows) { $failed += "${name}: the desktop does not show through" }
    if ($mode -in 'opaque', 'glass' -and $shows) { $failed += "${name}: the desktop shows through unchanged" }
    if ($mode -eq 'glass' -and -not (Test-Blurred $picture (208, 208) (672, 208))) { $failed += "${name}: not blurred" }
    if ($mode -eq 'panel') {
      if (-not (Test-Blurred $picture (632, 208) (248, 208))) { $failed += "${name}: not blurred" }
      # Inside the corners of the panel's box, but outside their rounding.
      if (-not (Test-Clear $picture (243, 437) (637, 437))) { $failed += "${name}: the glass is not rounded" }
    }
  }
  Stop-Process $app
  Get-Content "$out/$mode.log"
}
$back.Close()
if ($failed) { throw ($failed -join "`n") }
