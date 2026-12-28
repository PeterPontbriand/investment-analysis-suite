# Reads and clicks the window of a Windows program through UI Automation, the accessibility interface that screen
# readers use. It needs no driver, so it works on the exact program that a user gets.
#
# The program stays running and answers one command for each line on its standard input, because the web view builds
# its accessibility tree only while a client stays connected. Each answer ends with a line that holds <<END>>.
#
#   texts            the name of every element of the window, one per line
#   dump             the type, name, state and place of every element, to find out what a window holds
#   click<TAB>name<TAB>after   invokes the first enabled button called name that comes after the panel heading whose
#                    name holds "after" (all of the window when "after" is empty); answers "clicked", or "none" 
#   expand<TAB>name  invokes the button whose name holds name (the heading of a closed panel)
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
    $after = if ($parts.Count -gt 2) { $parts[2] } else { '' }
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
    if ($action -eq 'fill') {
        # Types the text into the text box whose name holds "name". The text is in the third field.
        foreach ($element in $all) {
            $current = $element.Current
            if ($current.ControlType.ProgrammaticName -ne 'ControlType.Edit' -or -not $current.IsEnabled) { continue }
            if (-not $current.Name.Contains($name)) { continue }
            $element.SetFocus()
            Start-Sleep -Milliseconds 400
            Add-Type -AssemblyName System.Windows.Forms
            [System.Windows.Forms.SendKeys]::SendWait('^a')
            $typed = [regex]::Replace($after, '[+^%~(){}\[\]]', '{$0}')
            [System.Windows.Forms.SendKeys]::SendWait($typed)
            Write-Output 'filled'
            return
        }
        Write-Output 'none'
        return
    }
    if ($action -eq 'clickany' -or $action -eq 'clicklast') {
        # Presses the control that is called "name": a button, a link, a box to tick or a tab. An exact name wins
        # over a name that only holds it. "clicklast" takes the last one in the window, which is a dialog's button
        # when the page behind it has a button of the same name.
        $types = @('ControlType.Button', 'ControlType.Hyperlink', 'ControlType.CheckBox', 'ControlType.RadioButton', 'ControlType.TabItem', 'ControlType.ListItem', 'ControlType.MenuItem', 'ControlType.SplitButton')
        foreach ($mode in @('exact', 'holds')) {
            $found = @()
            $begun = ($after -eq '')
            foreach ($element in $all) {
                $current = $element.Current
                if (-not $begun) {
                    if ($current.ControlType.ProgrammaticName -eq 'ControlType.Button' -and $current.Name.Contains($after)) { $begun = $true }
                    continue
                }
                if ($types -notcontains $current.ControlType.ProgrammaticName -or -not $current.IsEnabled) { continue }
                $same = if ($mode -eq 'exact') { $current.Name -eq $name } else { $current.Name.Contains($name) }
                if ($same) { $found += $element }
            }
            if ($found.Count -eq 0) { continue }
            $target = if ($action -eq 'clicklast') { $found[$found.Count - 1] } else { $found[0] }
            $how = ''
            try { $target.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke(); $how = 'invoke pattern' } catch { $how = '' }
            if (-not $how) { try { $target.GetCurrentPattern([System.Windows.Automation.TogglePattern]::Pattern).Toggle(); $how = 'toggle pattern' } catch { $how = '' } }
            if (-not $how) { try { $target.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern).Select(); $how = 'select pattern' } catch { $how = '' } }
            if (-not $how) {
                $box = $target.Current.BoundingRectangle
                if ([double]::IsInfinity($box.Width)) { continue }
                [Mouse]::Click([int]($box.X + $box.Width / 2), [int]($box.Y + $box.Height / 2))
                $how = 'mouse'
            }
            Write-Output "clicked ($how)"
            return
        }
        Write-Output 'none'
        return
    }
    $started = ($after -eq '')
    foreach ($element in $all) {
        $current = $element.Current
        if (-not $started) {
            if ($current.ControlType.ProgrammaticName -eq 'ControlType.Button' -and $current.Name.Contains($after)) { $started = $true }
            continue
        }
        $isButton = $current.ControlType.ProgrammaticName -eq 'ControlType.Button'
        # The heading of a panel is the button that opens it. Its name holds the title and a triangle: pointing right
        # while the panel is closed, so a heading that is already open is left alone.
        $closed = [string][char]0x25B8
        $matches = if ($action -eq 'expand') { $current.Name.Contains($name) -and $current.Name.Contains($closed) } else { $current.Name -eq $name }
        if (-not $matches -or -not $isButton -or -not $current.IsEnabled) { continue }
        $how = ''
        # A button below the visible part of the window needs a pattern or the keyboard, not the mouse.
        try {
            if ($action -eq 'expand') {
                $element.GetCurrentPattern([System.Windows.Automation.ExpandCollapsePattern]::Pattern).Expand()
                $how = 'expand pattern'
            }
        }
        catch { $how = '' }
        if (-not $how) {
            try {
                if ($action -eq 'expand') {
                    $element.SetFocus()
                    Start-Sleep -Milliseconds 300
                    Add-Type -AssemblyName System.Windows.Forms
                    [System.Windows.Forms.SendKeys]::SendWait(' ')
                    $how = 'space key'
                }
                else {
                    $element.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
                    $how = 'invoke pattern'
                }
            }
            catch {
                $box = $current.BoundingRectangle
                if ([double]::IsInfinity($box.Width)) { continue }
                [Mouse]::Click([int]($box.X + $box.Width / 2), [int]($box.Y + $box.Height / 2))
                $how = 'mouse'
            }
        }
        Write-Output "clicked ($how)"
        return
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
