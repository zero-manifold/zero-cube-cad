$ErrorActionPreference = "Stop"

$RootDir = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$LockFile = Join-Path $RootDir "CORE_LOCK.toml"
$BinDir = Join-Path $RootDir "bin"

if (-not (Test-Path $LockFile)) {
    throw "CORE_LOCK.toml not found at $LockFile"
}

$Content = Get-Content $LockFile -Raw
$CoreVersion = if ($Content -match 'core_version\s*=\s*"([^"]*)"') { $Matches[1] } else { "v0.0.0" }

if ([string]::IsNullOrWhiteSpace($CoreVersion) -or $CoreVersion -eq "v0.0.0" -or $CoreVersion -eq "nightly") {
    $Url = "https://github.com/zero-manifold/zero-cube-core/releases/download/nightly/zero-cube-core-nightly-windows-x86_64.zip"
    $TagLabel = "nightly"
} else {
    $Url = "https://github.com/zero-manifold/zero-cube-core/releases/download/$CoreVersion/zero-cube-core-windows-x86_64.zip"
    $TagLabel = $CoreVersion
}

New-Item -ItemType Directory -Force -Path $BinDir | Out-Null
$TmpZip = Join-Path ([System.IO.Path]::GetTempPath()) "zero-cube-core-$TagLabel.zip"

Write-Host "Downloading zc-server.exe ($TagLabel) from $Url..."
Invoke-WebRequest -Uri $Url -OutFile $TmpZip
Expand-Archive -Path $TmpZip -DestinationPath $BinDir -Force
Remove-Item -Force $TmpZip

Write-Host "Installed $(Join-Path $BinDir 'zc-server.exe') ($TagLabel)"
