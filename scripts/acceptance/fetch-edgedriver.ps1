# Downloads the Edge driver that matches the WebView2 Runtime on this computer, and names it in NATIVE_DRIVER for the
# next steps of the job. tauri-driver needs a driver of the same major version as the runtime.
$ErrorActionPreference = 'Stop'
$key = 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'
$version = (Get-ItemProperty $key).pv
Write-Host "WebView2 Runtime $version"
$folder = Join-Path $env:RUNNER_TEMP 'edgedriver'
New-Item -ItemType Directory -Force $folder | Out-Null
$zip = Join-Path $folder 'edgedriver.zip'
try {
    Invoke-WebRequest "https://msedgedriver.microsoft.com/$version/edgedriver_win64.zip" -OutFile $zip
}
catch {
    $major = $version.Split('.')[0]
    Write-Host "No driver for $version, using the latest for major $major"
    $latestFile = Join-Path $folder 'latest.txt'
    Invoke-WebRequest "https://msedgedriver.microsoft.com/LATEST_RELEASE_$($major)_WINDOWS" -OutFile $latestFile
    $latest = (Get-Content -Raw -Encoding Unicode $latestFile).Trim()
    Write-Host "Using driver $latest"
    Invoke-WebRequest "https://msedgedriver.microsoft.com/$latest/edgedriver_win64.zip" -OutFile $zip
}
Expand-Archive $zip -DestinationPath $folder -Force
$driver = Join-Path $folder 'msedgedriver.exe'
& $driver --version
"NATIVE_DRIVER=$driver" | Out-File -FilePath $env:GITHUB_ENV -Append -Encoding utf8
