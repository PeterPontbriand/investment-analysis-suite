# Reads and clicks the window of a Windows program through UI Automation, the accessibility interface that screen
# readers use. It needs no driver, so it works on the exact program that a user gets.
#
#   -Action dump     writes the type, name, state and place of every element, to find out what a window holds
#   -Action texts    writes the name of every element of the window, one per line
#   -Action click    invokes the enabled button called -Name; writes "clicked", or "none" when there is none
#   -Action expand   clicks, with the mouse, the element called -Name (the heading of a closed panel); writes "clicked" or "none"
param(
    [Parameter(Mandatory = $true)][string]$Action,
    [Parameter(Mandatory = $true)][string]$Process,
    [string]$Name = ''
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class Mouse {
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
    public static void Click(int x, int y) {
        SetCursorPos(x, y);
        mouse_event(0x0002, 0, 0, 0, UIntPtr.Zero);
        mouse_event(0x0004, 0, 0, 0, UIntPtr.Zero);
    }
}
"@

$program = Get-Process -Name $Process -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
if (-not $program) {
    Write-Output 'NOWINDOW'
    exit 2
}
$root = [System.Windows.Automation.AutomationElement]::FromHandle($program.MainWindowHandle)
$all = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)

if ($Action -eq 'texts') {
    foreach ($element in $all) {
        $text = $element.Current.Name
        if ($text) { Write-Output $text }
    }
    exit 0
}

if ($Action -eq 'dump') {
    foreach ($element in $all) {
        $current = $element.Current
        $box = $current.BoundingRectangle
        Write-Output ("{0} | {1} | enabled={2} | {3},{4} {5}x{6}" -f $current.ControlType.ProgrammaticName, $current.Name, $current.IsEnabled, [int]$box.X, [int]$box.Y, [int]$box.Width, [int]$box.Height)
    }
    exit 0
}

foreach ($element in $all) {
    $current = $element.Current
    if ($current.Name -ne $Name) { continue }
    if ($Action -eq 'click') {
        if ($current.ControlType.ProgrammaticName -ne 'ControlType.Button' -or -not $current.IsEnabled) { continue }
        try {
            $element.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        }
        catch {
            $box = $current.BoundingRectangle
            [Mouse]::Click([int]($box.X + $box.Width / 2), [int]($box.Y + $box.Height / 2))
        }
        Write-Output 'clicked'
        exit 0
    }
    if ($Action -eq 'expand') {
        $box = $current.BoundingRectangle
        if ($box.Width -le 0) { continue }
        [Mouse]::Click([int]($box.X + $box.Width / 2), [int]($box.Y + $box.Height / 2))
        Write-Output 'clicked'
        exit 0
    }
}
Write-Output 'none'
