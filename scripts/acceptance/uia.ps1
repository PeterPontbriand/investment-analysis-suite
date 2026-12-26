# Reads and clicks the window of a Windows program through UI Automation, the accessibility interface that screen
# readers use. It needs no driver, so it works on the exact program that a user gets.
#
# The program stays running and answers one command for each line on its standard input, because the web view builds
# its accessibility tree only while a client stays connected. Each answer ends with a line that holds <<END>>.
#
#   texts            the name of every element of the window, one per line
#   dump             the type, name, state and place of every element, to find out what a window holds
#   click<TAB>name   invokes the enabled button called name; answers "clicked", or "none" when there is none
#   expand<TAB>name  clicks, with the mouse, the element called name (the heading of a closed panel)
param(
    [Parameter(Mandatory = $true)][string]$Process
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

# Every element of the program's window. The web view needs a few queries before its tree is complete, so a short
# tree is asked for again.
function Get-Elements {
    $all = $null
    for ($try = 0; $try -lt 6; $try++) {
        $program = Get-Process -Name $Process -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
        if ($program) {
            $root = [System.Windows.Automation.AutomationElement]::FromHandle($program.MainWindowHandle)
            $all = $root.FindAll([System.Windows.Automation.TreeScope]::Descendants, [System.Windows.Automation.Condition]::TrueCondition)
            if ($all.Count -gt 8) { return $all }
        }
        Start-Sleep -Milliseconds 700
    }
    return $all
}

function Invoke-Command-Line([string]$Line) {
    $parts = $Line.Split("`t")
    $action = $parts[0]
    $name = if ($parts.Count -gt 1) { $parts[1] } else { '' }
    $all = Get-Elements
    if ($null -eq $all) { Write-Output 'NOWINDOW'; return }
    if ($action -eq 'texts') {
        foreach ($element in $all) {
            $text = $element.Current.Name
            if ($text) { Write-Output $text }
        }
        return
    }
    if ($action -eq 'dump') {
        foreach ($element in $all) {
            $current = $element.Current
            $box = $current.BoundingRectangle
            $place = if ([double]::IsInfinity($box.Width) -or [double]::IsInfinity($box.X)) { 'no place' } else { '{0},{1} {2}x{3}' -f [int]$box.X, [int]$box.Y, [int]$box.Width, [int]$box.Height }
            Write-Output ("{0} | {1} | enabled={2} | {3}" -f $current.ControlType.ProgrammaticName, $current.Name, $current.IsEnabled, $place)
        }
        return
    }
    foreach ($element in $all) {
        $current = $element.Current
        if ($current.Name -ne $name) { continue }
        if ($action -eq 'click') {
            if ($current.ControlType.ProgrammaticName -ne 'ControlType.Button' -or -not $current.IsEnabled) { continue }
            try {
                $element.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
            }
            catch {
                $box = $current.BoundingRectangle
                if ([double]::IsInfinity($box.Width)) { continue }
                [Mouse]::Click([int]($box.X + $box.Width / 2), [int]($box.Y + $box.Height / 2))
            }
            Write-Output 'clicked'
            return
        }
        if ($action -eq 'expand') {
            $box = $current.BoundingRectangle
            if ([double]::IsInfinity($box.Width) -or $box.Width -le 0) { continue }
            [Mouse]::Click([int]($box.X + $box.Width / 2), [int]($box.Y + $box.Height / 2))
            Write-Output 'clicked'
            return
        }
    }
    Write-Output 'none'
}

Write-Output 'READY'
Write-Output '<<END>>'
while ($null -ne ($line = [Console]::In.ReadLine())) {
    try {
        Invoke-Command-Line $line
    }
    catch {
        Write-Output ("ERROR " + $_.Exception.Message)
    }
    Write-Output '<<END>>'
}
