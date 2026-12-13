<#
.SYNOPSIS
    Installs (or removes) Desktop Organizer for the current user. No administrator rights needed.

.EXAMPLE
    # Install the latest release
    irm https://raw.githubusercontent.com/Weileill/desktoporganizer/main/install.ps1 | iex

.EXAMPLE
    # Uninstall (run the downloaded script)
    .\install.ps1 -Uninstall
#>
param(
    [switch]$Uninstall
)

$ErrorActionPreference = 'Stop'
$repo = 'Weileill/desktoporganizer'
$installDir = Join-Path $env:LOCALAPPDATA 'Programs\DesktopOrganizer'
$shortcut = Join-Path ([Environment]::GetFolderPath('Programs')) 'Desktop Organizer.lnk'
$runKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'

Get-Process DesktopOrganizer -ErrorAction SilentlyContinue | Stop-Process -Force

if ($Uninstall) {
    Remove-Item $installDir -Recurse -Force -ErrorAction SilentlyContinue
    Remove-Item $shortcut -Force -ErrorAction SilentlyContinue
    Remove-ItemProperty -Path $runKey -Name DesktopOrganizer -ErrorAction SilentlyContinue
    Write-Host 'Desktop Organizer has been removed.'
    Write-Host "Your settings and layout backups are kept in $env:APPDATA\DesktopOrganizer (delete that folder to remove them)."
    return
}

[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$release = Invoke-RestMethod "https://api.github.com/repos/$repo/releases/latest" -Headers @{ 'User-Agent' = 'DesktopOrganizer-Installer' }
$asset = $release.assets | Where-Object { $_.name -like 'DesktopOrganizer-*.zip' } | Select-Object -First 1
if (-not $asset) { throw "No zip found in release $($release.tag_name)." }

$zip = Join-Path ([IO.Path]::GetTempPath()) $asset.name
Write-Host "Downloading $($asset.name) ..."
Invoke-WebRequest $asset.browser_download_url -OutFile $zip -UseBasicParsing

New-Item -ItemType Directory -Force $installDir | Out-Null
Expand-Archive $zip -DestinationPath $installDir -Force
Remove-Item $zip
$exe = Join-Path $installDir 'DesktopOrganizer.exe'
Unblock-File $exe

$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut($shortcut)
$link.TargetPath = $exe
$link.WorkingDirectory = $installDir
$link.Description = 'Arrange desktop icons'
$link.Save()

Write-Host "Installed $($release.tag_name) to $installDir"
Write-Host 'Start it from the Start menu: "Desktop Organizer".'
Start-Process $exe
