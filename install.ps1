$ErrorActionPreference = "Stop"
$Repo = "aetherial-online/aetherial-storage"
$InstallDir = Join-Path $env:LOCALAPPDATA "Programs\aetherial-storage"
New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

$Release = Invoke-RestMethod -Uri "https://github.com"
$Tag = $Release.tag_name
$Url = "https://github.com"
$ExePath = Join-Path $InstallDir "aetherial-storage.exe"

Write-Host "Downloading Ætherial Storage $Tag..."
Invoke-WebRequest -Uri $Url -OutFile $ExePath
Unblock-File -Path $ExePath

$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($UserPath -notlike "*$InstallDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$UserPath;$InstallDir", "User")
}

Write-Host "Installed aetherial-storage $Tag to $ExePath"
Write-Host "Open a new terminal and run: aetherial-storage cli"

