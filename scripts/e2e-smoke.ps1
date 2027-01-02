# End-to-end smoke test against the real, running app.
#
# Shows a test window with known text over a neutral backdrop (so screenshots never
# contain whatever else is on screen), presses the hotkey, drags a selection over
# the text, and saves screenshots of each stage to -Out. Read them; nothing is
# asserted automatically. Presses the hotkey from settings.json. -FormX/-FormY
# are physical pixels, so -FormX can put the test window on another monitor or
# across the boundary. For the mixed-DPI check, scale one monitor first:
#   ./scripts/display-scale.ps1 -Device '\\.\DISPLAY2' -Percent 150
#
#   npx tauri build --debug --no-bundle
#   ./scripts/e2e-smoke.ps1 -Exe src-tauri/target/debug/on-screen-translator.exe -Out $env:TEMP/otr-e2e -PanelShot
#   ./scripts/e2e-smoke.ps1 -Exe ... -Dark -FontPx 16 -Text "One line of light text."
#
# The app log (Settings -> About -> log folder) records the crop rect, OCR and translate timings.

param(
  [string]$Exe,
  [string]$Out = "$env:TEMP\otr-e2e",
  [string]$Text = "Save your changes before closing the window.`nThe file could not be opened because it is in use.",
  [int]$FormX = 300, [int]$FormY = 250, [int]$FormW = 900, [int]$FormH = 300,
  [int]$FontPx = 26,
  [switch]$KeepApp,
  [switch]$Dark,
  [switch]$PanelShot,
  [switch]$NoLaunch,
  [int]$ResultWaitMs = 6000
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Out | Out-Null
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class In {
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr v);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint f, int dx, int dy, uint d, UIntPtr e);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte sc, uint f, UIntPtr e);
  public static void Key(byte vk, bool up) { keybd_event(vk, 0, up ? 2u : 0u, UIntPtr.Zero); }
}
'@
[In]::SetProcessDpiAwarenessContext([IntPtr]::new(-4)) | Out-Null

function Shot([string]$name, [int]$x, [int]$y, [int]$w, [int]$h) {
  $bmp = New-Object System.Drawing.Bitmap $w, $h
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  $g.CopyFromScreen($x, $y, 0, 0, $bmp.Size)
  $bmp.Save("$Out\$name.png", [System.Drawing.Imaging.ImageFormat]::Png)
  $g.Dispose(); $bmp.Dispose()
}

# A neutral backdrop over every monitor: screenshots then contain only the test
# window and the app, never whatever the user has open. One window per monitor —
# a single window spanning monitors of different DPI gets resized by Windows.
$backdrops = foreach ($screen in [System.Windows.Forms.Screen]::AllScreens) {
  $b = New-Object System.Windows.Forms.Form
  $b.FormBorderStyle = 'None'
  $b.StartPosition = 'Manual'
  $b.BackColor = [System.Drawing.Color]::FromArgb(70, 74, 82)
  $b.TopMost = $true
  $b.ShowInTaskbar = $false
  $b.Show()
  $b.Bounds = $screen.Bounds
  $b
}
[System.Windows.Forms.Application]::DoEvents()

# A plain test window with known text, so every run reads the same thing.
$form = New-Object System.Windows.Forms.Form
$form.StartPosition = 'Manual'
$form.Location = New-Object System.Drawing.Point $FormX, $FormY
$form.Size = New-Object System.Drawing.Size $FormW, $FormH
$form.TopMost = $true
$form.BackColor = $(if ($Dark) { [System.Drawing.Color]::FromArgb(32,32,36) } else { [System.Drawing.Color]::White })
$form.Text = 'otr-e2e'
$label = New-Object System.Windows.Forms.Label
$label.Text = $Text
$label.Font = New-Object System.Drawing.Font 'Segoe UI', $FontPx, ([System.Drawing.FontStyle]::Regular), ([System.Drawing.GraphicsUnit]::Pixel)
$label.ForeColor = $(if ($Dark) { [System.Drawing.Color]::FromArgb(230,230,230) } else { [System.Drawing.Color]::Black })
$label.Location = New-Object System.Drawing.Point 20, 30
$label.AutoSize = $true
$label.MaximumSize = New-Object System.Drawing.Size ($FormW - 60), 0
$form.Controls.Add($label)
$form.Show()
[System.Windows.Forms.Application]::DoEvents()
Start-Sleep -Milliseconds 400
[System.Windows.Forms.Application]::DoEvents()

$sx = $FormX - 20; $sy = $FormY - 20; $sw = $FormW + 40; $sh = $FormH + 200
Shot '0-target' $sx $sy $sw $sh

$proc = $null
if (-not $NoLaunch) {
  $proc = Start-Process -FilePath $Exe -ArgumentList '--autostart' -PassThru  # or Settings covers the test window
  Start-Sleep -Milliseconds 2500
}

# Press whatever hotkey the app is configured with (ADR-0008 changed the default).
$cfgPath = "$env:APPDATA\on-screen-translator\settings.json"
$hotkey = if (Test-Path $cfgPath) { ([IO.File]::ReadAllText($cfgPath).TrimStart([char]0xFEFF) | ConvertFrom-Json).hotkey } else { 'Alt+Shift+T' }
$vks = foreach ($part in $hotkey.Split('+')) {
  switch -Regex ($part.Trim()) {
    '^(Ctrl|Control|CommandOrControl|CmdOrCtrl)$' { [byte]0x11; break }
    '^Shift$' { [byte]0x10; break }
    '^(Alt|Option)$' { [byte]0x12; break }
    '^(Super|Win|Meta|Cmd|Command)$' { [byte]0x5B; break }
    '^(Key)?([A-Za-z0-9])$' { [byte][char]$Matches[2].ToUpper(); break }
    '^Space$' { [byte]0x20; break }
    default { throw "e2e-smoke can't press '$part' from hotkey '$hotkey'" }
  }
}
foreach ($vk in $vks) { [In]::Key($vk, $false) }
Start-Sleep -Milliseconds 60
[array]::Reverse($vks)
foreach ($vk in $vks) { [In]::Key($vk, $true) }
Start-Sleep -Milliseconds 2500
Shot '1-overlay' $sx $sy $sw $sh

# Drag around the label, in physical pixels.
$x0 = $FormX + 15; $y0 = $FormY + 45; $x1 = $FormX + $FormW - 30; $y1 = $FormY + $FormH - 30
[In]::SetCursorPos($x0, $y0); Start-Sleep -Milliseconds 120
[In]::mouse_event(0x02, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 80
for ($i = 1; $i -le 12; $i++) {
  [In]::SetCursorPos([int]($x0 + ($x1 - $x0) * $i / 12), [int]($y0 + ($y1 - $y0) * $i / 12)); Start-Sleep -Milliseconds 25
}
[In]::mouse_event(0x04, 0, 0, 0, [UIntPtr]::Zero)
Start-Sleep -Milliseconds 700
Shot '2-working' $sx $sy $sw $sh
Start-Sleep -Milliseconds $ResultWaitMs
Shot '3-result' $sx $sy $sw $sh

[In]::Key(0x1B, $false); Start-Sleep -Milliseconds 40; [In]::Key(0x1B, $true)
Start-Sleep -Milliseconds 900
Shot '4-after-esc' $sx $sy $sw $sh

if ($PanelShot) { Shot 'panel' 1150 270 560 420 }
$form.Close()
$backdrops | ForEach-Object { $_.Close() }
if ($proc -and -not $KeepApp) { Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue }
Get-Process -Name 'on-screen-translator' -ErrorAction SilentlyContinue | Select-Object Id, @{n='MB';e={[int]($_.WorkingSet64/1MB)}}
"done"
