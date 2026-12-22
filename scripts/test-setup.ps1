# Installs, updates and removes Wireless Battery with the real setup and checks what is left behind.
# Changes the current user's installation, so run it on a test machine (CI does).
[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Setup,
    [Parameter(Mandatory)][string]$App,
    [string]$Screenshots
)

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

$Setup = (Resolve-Path -LiteralPath $Setup).Path
$App = (Resolve-Path -LiteralPath $App).Path
$version = (Get-Content -Raw (Join-Path $PSScriptRoot '..\rust\VERSION')).Trim()
$dir = Join-Path $env:LOCALAPPDATA 'Programs\Wireless Battery'
$exe = Join-Path $dir 'WirelessBattery.exe'
$entry = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{D6195BA7-D34B-43F4-96B7-A0E34ED9AEBB}_is1'
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'
$group = Join-Path ([Environment]::GetFolderPath('Programs')) 'Wireless Battery'
$link = Join-Path $group 'Wireless Battery.lnk'
# What the updater in 2.0.0 to 2.2.1 starts the setup with.
$update = '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/AUTORESTART=1', "`"/DIR=$dir`""

function Check([bool]$Ok, [string]$What) {
    if (-not $Ok) { throw "FAILED: $What" }
    Write-Host "  ok: $What"
}
function Invoke-Program([string]$Path, [string[]]$Arguments) {
    $process = Start-Process -FilePath $Path -ArgumentList $Arguments -PassThru
    $null = $process.Handle   # keeps ExitCode readable
    if (-not $process.WaitForExit(60000)) { throw "$Path did not finish" }
    $process.ExitCode
}
function Get-RunValue { (Get-Item $run).GetValue('Wireless Battery') }
# Wrap calls in @(): a function hands back no or one process without the array around it.
function Get-Running { Get-CimInstance Win32_Process -Filter "Name='WirelessBattery.exe'" }
function Wait-Until([scriptblock]$Condition, [int]$Seconds = 15) {
    $limit = (Get-Date).AddSeconds($Seconds)
    while ((Get-Date) -lt $limit) { if (& $Condition) { return $true }; Start-Sleep -Milliseconds 250 }
    [bool](& $Condition)
}
function Start-App {
    Start-Process -FilePath $exe
    Check (Wait-Until { @(Get-Running).Count -eq 1 }) 'the app runs'
    Start-Sleep -Seconds 2
    @(Get-Running)[0].ProcessId
}
function Test-Installed {
    $files = (Get-ChildItem -LiteralPath $dir -Force | Sort-Object Name).Name -join ', '
    Check ($files -eq 'LICENSE, Uninstall.exe, WirelessBattery.exe') "only the app, license and uninstaller are there ($files)"
    Check ((Get-FileHash $exe).Hash -eq (Get-FileHash $App).Hash) 'the installed app is the built one'
    $values = Get-ItemProperty $entry
    Check ($values.DisplayName -eq 'Wireless Battery' -and $values.DisplayVersion -eq $version) "listed in Installed apps as $version"
    Check (-not ($values.PSObject.Properties.Name -like 'Inno Setup*')) 'no values of the earlier installer remain'
    $shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
    Check ($shortcut.TargetPath -eq $exe) 'the Start menu entry opens the app'
    Check (@(Get-ChildItem -LiteralPath $group).Count -eq 1) 'the Start menu folder holds nothing else'
}
function Test-Removed([string[]]$Kept = @()) {
    Check (@(Get-Running).Count -eq 0) 'the app is closed'
    Check (-not (Test-Path $entry)) 'no entry in Installed apps'
    Check (-not (Test-Path -LiteralPath $group)) 'no Start menu entry'
    Check (-not (Get-RunValue)) 'no start with Windows'
    if ($Kept) { Check (((Get-ChildItem -LiteralPath $dir).Name -join ', ') -eq ($Kept -join ', ')) 'files of others are kept' }
    else { Check (-not (Test-Path -LiteralPath $dir)) 'the folder is gone' }
}
function Invoke-Uninstall {
    $command = (Get-ItemProperty $entry).QuietUninstallString
    Check ($command -match '^"([^"]+)" (.+)$') "uninstall command: $command"
    Check ((Invoke-Program $Matches[1] $Matches[2].Split(' ')) -eq 0) 'uninstall succeeds'
}

Check (-not (Test-Path $entry) -and -not (Test-Path -LiteralPath $dir)) 'nothing is installed yet'

Write-Host 'First install, silent'
Check ((Invoke-Program $Setup '/VERYSILENT') -eq 0) 'setup succeeds'
Test-Installed
Check ((Get-RunValue) -eq "`"$exe`"") 'starts with Windows'
Check (@(Get-Running).Count -eq 0) 'a silent install does not open the app'

Write-Host 'Update while the app runs'
$before = Start-App
Remove-ItemProperty $run 'Wireless Battery' -ErrorAction SilentlyContinue
Check ((Invoke-Program $Setup $update) -eq 0) 'update succeeds'
Check (Wait-Until { $now = @(Get-Running); $now.Count -eq 1 -and $now[0].ProcessId -ne $before }) 'the app was closed and started again'
Check (@(Get-Running)[0].CommandLine -like '*--updated*') 'it knows it was updated'
Test-Installed

Write-Host 'Update that cannot replace the app'
Get-Running | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }
Start-Sleep -Seconds 1
$hash = (Get-FileHash $exe).Hash
$lock = [IO.File]::Open($exe, 'Open', 'Read', 'Read')
try { $code = Invoke-Program $Setup $update } finally { $lock.Dispose() }
Check ($code -eq 1) 'setup reports the failure'
Check ((Get-FileHash $exe).Hash -eq $hash -and -not (Test-Path (Join-Path $dir 'WirelessBattery.new'))) 'the previous app is untouched'
Check (Wait-Until { @(Get-Running).Count -eq 1 }) 'the previous app runs again'

Write-Host 'Uninstall while the app runs, with a file of someone else in the folder'
Set-Content -LiteralPath (Join-Path $dir 'keep.txt') -Value 'mine'
Invoke-Uninstall
Test-Removed -Kept 'keep.txt'
Remove-Item -LiteralPath $dir -Recurse -Force

Write-Host 'Update from the published 2.2.1 (Inno Setup)'
$old = Join-Path $env:TEMP 'WirelessBattery-Setup-2.2.1.exe'
[Net.ServicePointManager]::SecurityProtocol = 'Tls12'
Invoke-WebRequest -UseBasicParsing -Uri 'https://github.com/cngksy/wireless-battery/releases/download/v2.2.1/WirelessBattery-Setup.exe' -OutFile $old
Check ((Get-FileHash $old).Hash -eq '3893f524a26222ae53e546f2d285813d07af960481bd65192ea42882dbead01d') 'this is the published 2.2.1'
Check ((Invoke-Program $old '/VERYSILENT') -eq 0) '2.2.1 installs'
Check (Test-Path (Join-Path $dir 'unins000.exe')) '2.2.1 brought its own uninstaller'
$before = Start-App
Check ((Invoke-Program $Setup $update) -eq 0) 'update succeeds'
Check (Wait-Until { $now = @(Get-Running); $now.Count -eq 1 -and $now[0].ProcessId -ne $before }) 'the app was closed and started again'
Test-Installed
Invoke-Uninstall
Test-Removed

Write-Host 'Guided install and uninstall'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms, System.Drawing
$ui = [System.Windows.Automation.AutomationElement]
Add-Type -Namespace Test -Name Native -MemberDefinition '[DllImport("user32.dll")] public static extern IntPtr SendMessageW(IntPtr window, uint message, IntPtr wparam, IntPtr lparam);'
# The process's window that shows this heading, if it is open.
function Get-Window($Process, [string]$Heading) {
    $byProcess = New-Object System.Windows.Automation.PropertyCondition($ui::ProcessIdProperty, $Process.Id)
    $byName = New-Object System.Windows.Automation.PropertyCondition($ui::NameProperty, $Heading)
    foreach ($window in $ui::RootElement.FindAll('Children', $byProcess)) {
        if ($window.FindFirst('Descendants', $byName)) { return [IntPtr]$window.Current.NativeWindowHandle }
    }
}
function Save-Screen([string]$Name) {
    if (-not $Screenshots) { return }
    New-Item -ItemType Directory -Force -Path $Screenshots | Out-Null
    $area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $image = New-Object System.Drawing.Bitmap $area.Width, $area.Height
    $graphics = [System.Drawing.Graphics]::FromImage($image)
    $graphics.CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
    $image.Save((Join-Path (Resolve-Path $Screenshots) "$Name.png"))
    $graphics.Dispose(); $image.Dispose()
}
# Presses a button by its number, with the message Windows has for that (TDM_CLICK_BUTTON).
function Push-Button($Process, [string]$Heading, [int]$Button, [string]$Picture) {
    $shown = Wait-Until { Get-Window $Process $Heading } 30
    Start-Sleep -Milliseconds 700
    Save-Screen $Picture
    Check $shown "the window says '$Heading'"
    $null = [Test.Native]::SendMessageW((Get-Window $Process $Heading), 0x466, [IntPtr]$Button, [IntPtr]::Zero)
}
$first = 101; $close = 8
$window = Start-Process -FilePath $Setup -PassThru
$null = $window.Handle
Push-Button $window "Install Wireless Battery $version" $first '1-install'
Push-Button $window 'Wireless Battery is installed' $close '2-installed'
Check ($window.WaitForExit(30000) -and $window.ExitCode -eq 0) 'the guided install succeeds'
Check (Wait-Until { @(Get-Running).Count -eq 1 }) 'the app starts afterwards'
Test-Installed
$window = Start-Process -FilePath (Join-Path $dir 'Uninstall.exe') -PassThru
$null = $window.Handle
Push-Button $window 'Remove Wireless Battery?' $first '3-remove'
Push-Button $window 'Wireless Battery was removed' $close '4-removed'
Check ($window.WaitForExit(30000) -and $window.ExitCode -eq 0) 'the guided uninstall succeeds'
Test-Removed

Write-Host 'All setup checks passed.'
