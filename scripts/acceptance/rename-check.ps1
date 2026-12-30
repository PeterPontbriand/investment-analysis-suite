# Checks the upgrade from the program's old name, "Investment Analysis Suite Installer", to "Investment Analysis Suite
# Manager" on a clean Windows runner. It installs the last release under the old name, runs the new setup program as
# the old program does when it updates itself, starts the program at its old path, and checks that one entry is left.
# It changes the computer's installed programs, so run it only on a throwaway machine.
param([Parameter(Mandatory)] [string] $NewSetup)

$ErrorActionPreference = 'Stop'
$oldName = 'Investment Analysis Suite Installer'
$newName = 'Investment Analysis Suite Manager'
$exe = 'investment-analysis-suite.exe'
$uninstall = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
$menu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs'
$desktop = [Environment]::GetFolderPath('Desktop')

function Check([string] $what, [bool] $ok) {
    if (-not $ok) { throw "FAILED: $what" }
    Write-Host "passed: $what"
}

function Install([string] $setup) {
    $process = Start-Process -FilePath $setup -ArgumentList '/S' -PassThru -Wait
    Check "the setup program $setup ends with code 0" ($process.ExitCode -eq 0)
}

$old = Join-Path $env:RUNNER_TEMP 'old-setup.exe'
Invoke-WebRequest -Uri 'https://github.com/PeterPontbriand/investment-analysis-suite/releases/download/v0.1.4/Investment-Analysis-Suite-Installer-windows-x86_64-setup.exe' -OutFile $old
Install $old
$oldFolder = Join-Path $env:LOCALAPPDATA $oldName
$newFolder = Join-Path $env:LOCALAPPDATA $newName
Check 'the old release is installed' (Test-Path (Join-Path $oldFolder $exe))

Install $NewSetup
$names = @(Get-ChildItem $uninstall | ForEach-Object { $_.PSChildName } | Where-Object { $_ -like 'Investment Analysis Suite*' })
Check "one entry in the list of installed apps, the new one (found: $names)" (($names.Count -eq 1) -and ($names[0] -eq $newName))
Check 'no Start menu shortcut with the old name' (-not (Test-Path (Join-Path $menu "$oldName.lnk")))
Check 'no desktop shortcut with the old name' (-not (Test-Path (Join-Path $desktop "$oldName.lnk")))
Check 'a Start menu shortcut with the new name' (Test-Path (Join-Path $menu "$newName.lnk"))
Check 'the new program is installed' (Test-Path (Join-Path $newFolder $exe))

# The old program's self-update starts the program at its old path.
Start-Process -FilePath (Join-Path $oldFolder $exe)
$deadline = (Get-Date).AddSeconds(60)
while ((Get-Date) -lt $deadline -and (Test-Path $oldFolder)) { Start-Sleep -Seconds 1 }
$running = @(Get-Process -Name 'investment-analysis-suite' -ErrorAction SilentlyContinue)
try {
    Check 'the old folder is gone' (-not (Test-Path $oldFolder))
    Check 'one program runs, from the new folder' (($running.Count -eq 1) -and ($running[0].Path -eq (Join-Path $newFolder $exe)))
}
finally {
    $running | Stop-Process -Force
}
