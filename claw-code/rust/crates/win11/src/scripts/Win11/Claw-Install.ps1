#Requires -Version 5.1
<#
.SYNOPSIS
    Install or update Claw Code on Windows 11.

.DESCRIPTION
    Downloads a release asset, verifies its SHA256 checksum, and places
    claw.exe into %LOCALAPPDATA%\Programs\claw. Optionally adds the install
    root to the user PATH.
#>
[CmdletBinding()]
param(
    [Parameter()]
    [string]$AssetUrl,

    [Parameter()]
    [string]$ChecksumUrl,

    [Parameter()]
    [string]$InstallRoot = (Join-Path $env:LOCALAPPDATA 'Programs\claw'),

    [switch]$AddToPath,
    [switch]$Force
)

$ErrorActionPreference = 'Stop'

function Invoke-WithRetry {
    param(
        [Parameter(Mandatory)]
        [scriptblock]$Action,
        [int]$Retries = 3
    )
    for ($i = 0; $i -lt $Retries; $i++) {
        try {
            return & $Action
        } catch {
            if ($i -eq $Retries - 1) { throw }
            Start-Sleep -Seconds (1 + $i)
        }
    }
}

New-Item -ItemType Directory -Force -Path $InstallRoot | Out-Null

$tempDir = Join-Path $env:TEMP ("claw-install-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $tempDir | Out-Null
try {
    if (-not $AssetUrl) {
        throw "AssetUrl is required."
    }

    $assetName = Split-Path $AssetUrl -Leaf
    $assetPath = Join-Path $tempDir $assetName

    Invoke-WithRetry { Invoke-WebRequest -Uri $AssetUrl -OutFile $assetPath -UseBasicParsing } | Out-Null

    if ($ChecksumUrl) {
        $sumPath = Join-Path $tempDir "$assetName.sha256"
        Invoke-WithRetry { Invoke-WebRequest -Uri $ChecksumUrl -OutFile $sumPath -UseBasicParsing } | Out-Null
        $expected = (Get-Content $sumPath -TotalCount 1).Split()[0].ToLowerInvariant()
        $actual = (Get-FileHash $assetPath -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($actual -ne $expected) {
            throw "Checksum mismatch for $assetName`nExpected: $expected`nActual:   $actual"
        }
    }

    $targetExe = Join-Path $InstallRoot 'claw.exe'
    if (Test-Path $targetExe) {
        if (-not $Force) {
            throw "Existing claw.exe found at $targetExe. Use -Force to overwrite."
        }
        Remove-Item $targetExe -Force
    }

    Copy-Item $assetPath $targetExe -Force
    & $targetExe --version

    if ($AddToPath) {
        $userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
        if ($userPath -notlike "*$InstallRoot*") {
            [Environment]::SetEnvironmentVariable(
                'Path',
                "$userPath;$InstallRoot",
                'User'
            )
            Write-Host "Added $InstallRoot to user PATH. Restart your terminal to use 'claw' directly."
        }
    }

    Write-Host "Installed claw.exe to $targetExe"
} finally {
    Remove-Item -Recurse -Force -Path $tempDir -ErrorAction SilentlyContinue
}
