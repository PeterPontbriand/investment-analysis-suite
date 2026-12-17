# Makes the real catalogue signing key (decisions SR3 and SR4 of the suite installer plan) and sets up GitHub for it.
#
# Run it once, from a fresh clone of the SUI.3 branch, on the project owner's PC:
#   powershell.exe -NoProfile -ExecutionPolicy Bypass -File installer\tools\catalogue\New-ReleaseKey.ps1
#
# What it does, in this order. It stops at the first problem; nothing after that point happens.
#   1. Checks git, gh (signed in as the project owner) and Node 23 or later, the branch, and that no key exists yet.
#   2. Makes the GitHub environment "catalogue" (deployments from main only) and turns on GitHub Pages with
#      GitHub Actions as the source. Both steps can be repeated without harm.
#   3. Makes an Ed25519 key pair in memory. The private key is never written to a file.
#   4. Puts the private key on the clipboard for the password manager, waits until it is saved, then clears the
#      clipboard.
#   5. Stores the private key as the environment secret CATALOGUE_SIGNING_KEY.
#   6. Writes the public key to installer/catalogue-release-key.txt, commits it and pushes the branch.

$ErrorActionPreference = 'Stop'

$Repo = 'PeterPontbriand/investment-analysis-suite'
$Owner = 'PeterPontbriand'
$Branch = 'claude/project-thread-n9hmcs'
$EnvironmentName = 'catalogue'
$SecretName = 'CATALOGUE_SIGNING_KEY'
$KeyFile = 'installer/catalogue-release-key.txt'
$AuthorName = 'Peter Pontbriand'
$AuthorEmail = '105376314+PeterPontbriand@users.noreply.github.com'
$PasswordEntry = 'Investment Analysis Suite catalogue signing key'

function Stop-Here([string] $Message) {
    Write-Host ''
    Write-Host "STOPPED: $Message" -ForegroundColor Red
    exit 1
}

# Runs a native command and stops when it fails. Windows PowerShell 5.1 turns a native command's error output into
# an error record, so the error preference is relaxed here and the exit code decides.
function Invoke-Checked([string] $What, [scriptblock] $Command) {
    $ErrorActionPreference = 'Continue'
    $output = & $Command
    if ($LASTEXITCODE -ne 0) { Stop-Here "$What failed (exit code $LASTEXITCODE)." }
    return $output
}

# Runs a gh command only for its exit code, with its error output hidden (for example 404 for a missing item).
function Test-Gh {
    $ErrorActionPreference = 'Continue'
    & gh @args 2>$null | Out-Null
    return ($LASTEXITCODE -eq 0)
}

function Write-Step([string] $Text) {
    Write-Host ''
    Write-Host "== $Text" -ForegroundColor Cyan
}

# 1. Checks.
Write-Step 'Checking the tools, the branch and the repository'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
Set-Location $root
foreach ($tool in 'git', 'gh', 'node') {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) { Stop-Here "$tool is not installed or not on PATH." }
}
$nodeVersion = (Invoke-Checked 'node --version' { node --version }).Trim()
if ([int]($nodeVersion.TrimStart('v').Split('.')[0]) -lt 23) {
    Stop-Here "Node $nodeVersion is too old. Node 23 or later runs the key tool (the project uses Node 26)."
}
$current = (Invoke-Checked 'git branch' { git branch --show-current }).Trim()
if ($current -ne $Branch) { Stop-Here "The clone is on branch '$current', not '$Branch'." }
$changes = Invoke-Checked 'git status' { git status --porcelain }
if ($changes) { Stop-Here 'The clone has uncommitted changes.' }
if (Test-Path $KeyFile) { Stop-Here "$KeyFile exists already. The key was made before; nothing was changed." }
$login = (Invoke-Checked 'gh api user' { gh api user --jq .login }).Trim()
if ($login -ne $Owner) { Stop-Here "gh is signed in as '$login', not '$Owner'. Run: gh auth login" }
if (Test-Gh api "repos/$Repo/environments/$EnvironmentName/secrets/$SecretName") {
    Stop-Here "The secret $SecretName exists already in the environment '$EnvironmentName'. Nothing was changed."
}
Write-Host "git, gh ($login) and node $nodeVersion are ready. Branch $Branch, no key yet."

# 2. The environment and GitHub Pages.
Write-Step "Making the GitHub environment '$EnvironmentName' (deployments from main only)"
Invoke-Checked 'Making the environment' {
    gh api -X PUT "repos/$Repo/environments/$EnvironmentName" `
        -F 'deployment_branch_policy[protected_branches]=false' `
        -F 'deployment_branch_policy[custom_branch_policies]=true' --silent
} | Out-Null
$policies = Invoke-Checked 'Reading the branch rules' {
    gh api "repos/$Repo/environments/$EnvironmentName/deployment-branch-policies" --jq '.branch_policies[].name'
}
if (-not ($policies -contains 'main')) {
    Invoke-Checked 'Allowing main' {
        gh api -X POST "repos/$Repo/environments/$EnvironmentName/deployment-branch-policies" `
            -f name=main -f type=branch --silent
    } | Out-Null
}
Write-Host "The environment '$EnvironmentName' accepts deployments from main only."

Write-Step 'Turning on GitHub Pages (source: GitHub Actions)'
if (Test-Gh api "repos/$Repo/pages") {
    Invoke-Checked 'Setting the Pages source' {
        gh api -X PUT "repos/$Repo/pages" -f build_type=workflow --silent
    } | Out-Null
} else {
    Invoke-Checked 'Turning on Pages' {
        gh api -X POST "repos/$Repo/pages" -f build_type=workflow --silent
    } | Out-Null
}
Write-Host 'GitHub Pages is on. The catalogue workflow publishes it after the merge.'

# 3. The key pair, in memory only.
Write-Step 'Making the key pair'
$pairJson = Invoke-Checked 'Making the key pair' { node installer/tools/catalogue/keygen.ts --json }
$pair = $pairJson | ConvertFrom-Json
$pairJson = $null
if (-not $pair.private -or -not $pair.public -or $pair.public.Length -ne 44) { Stop-Here 'The key tool gave no valid key pair.' }
Write-Host "Public key: $($pair.public)"

# 4. The password manager.
Write-Step 'Saving the private key in your password manager'
Set-Clipboard -Value $pair.private
Write-Host 'The PRIVATE key is now on the clipboard. In your password manager (KeePassXC):'
Write-Host "  - make a new entry named: $PasswordEntry"
Write-Host '  - paste the clipboard into its Password field'
Write-Host "  - put this public key in its notes: $($pair.public)"
Write-Host '  - save the entry'
do {
    $answer = Read-Host 'Type SAVED when the entry is saved'
} until ($answer -eq 'SAVED')
Set-Clipboard -Value ' '
$historyCleared = $false
try {
    $null = [Windows.ApplicationModel.DataTransfer.Clipboard, Windows.ApplicationModel.DataTransfer, ContentType = WindowsRuntime]
    $historyCleared = [Windows.ApplicationModel.DataTransfer.Clipboard]::ClearHistory()
} catch {
    $historyCleared = $false
}
if ($historyCleared) {
    Write-Host 'The clipboard and the Windows clipboard history are cleared.'
} else {
    Write-Host 'The clipboard is cleared. If Windows clipboard history is on (Windows key + V), delete the key entry there.' -ForegroundColor Yellow
}

# 5. The GitHub secret.
Write-Step "Storing the private key as the secret $SecretName"
$ErrorActionPreference = 'Continue'
$pair.private | gh secret set $SecretName --env $EnvironmentName --repo $Repo
$setCode = $LASTEXITCODE
$ErrorActionPreference = 'Stop'
if ($setCode -ne 0) {
    Stop-Here "Storing the secret failed. The key in your password manager was not used: delete that entry, then run this script again."
}
$pair.private = $null
$names = Invoke-Checked 'Listing the secrets' {
    gh secret list --env $EnvironmentName --repo $Repo --json name --jq '.[].name'
}
if (-not ($names -contains $SecretName)) { Stop-Here "The secret $SecretName is not listed after it was set." }
Write-Host "The secret $SecretName is stored in the environment '$EnvironmentName'."

# 6. The public key in the code.
Write-Step "Committing the public key as $KeyFile and pushing $Branch"
[System.IO.File]::WriteAllText((Join-Path $root $KeyFile), "$($pair.public)`n", (New-Object System.Text.UTF8Encoding($false)))
Invoke-Checked 'git add' { git add -- $KeyFile } | Out-Null
Invoke-Checked 'git commit' {
    git -c "user.name=$AuthorName" -c "user.email=$AuthorEmail" commit --quiet -m 'feat(sui): trust the release catalogue key'
} | Out-Null
Invoke-Checked 'git push' { git push --quiet origin $Branch } | Out-Null
$commit = (Invoke-Checked 'git rev-parse' { git rev-parse --short HEAD }).Trim()

Write-Host ''
Write-Host 'DONE.' -ForegroundColor Green
Write-Host "  Public key:  $($pair.public)"
Write-Host "  Commit:      $commit on $Branch"
Write-Host "  Secret:      $SecretName in the environment '$EnvironmentName'"
Write-Host "  Password manager entry: $PasswordEntry"
