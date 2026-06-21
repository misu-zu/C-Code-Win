#Requires -Version 5.1
<#
.SYNOPSIS
    Add a simple Claw-aware PowerShell profile snippet that keeps the install
    root on PATH for the current user.
#>
[CmdletBinding()]
param(
    [string]$InstallRoot = (Join-Path $env:LOCALAPPDATA 'Programs\claw')
)

$ErrorActionPreference = 'Stop'

$snippet = @"
# Added by Claw Code Win11 setup
`$env:PATH += ";$InstallRoot"
"@

$profileDir = Split-Path $PROFILE -Parent
if (-not (Test-Path $profileDir)) {
    New-Item -ItemType Directory -Force -Path $profileDir | Out-Null
}
if (-not (Test-Path $PROFILE)) {
    New-Item -ItemType File -Path $PROFILE | Out-Null
}

$contents = Get-Content $PROFILE -Raw -ErrorAction SilentlyContinue
if ($contents -notlike "*Added by Claw Code Win11 setup*") {
    Add-Content $PROFILE -Value $snippet
    Write-Host "Updated PowerShell profile at $PROFILE"
} else {
    Write-Host "Claw profile snippet already present."
}
