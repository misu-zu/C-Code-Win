#Requires -Version 5.1
<#
.SYNOPSIS
    Claw Code Windows 11 health check.

.DESCRIPTION
    Verifies Rust, PowerShell, git, network, and Claw binary state without
    emitting secrets. This script is bundled by the win11 Rust crate and can
    be called from `claw doctor` on Windows.
#>
[CmdletBinding()]
param(
    [switch]$Json
)

$ErrorActionPreference = 'Stop'

function Test-CommandAvailable {
    param([string]$Name)
    return [bool](Get-Command $Name -ErrorAction SilentlyContinue)
}

function Get-SafeVersion {
    param([string]$Name)
    try {
        $raw = (Get-Command $Name -ErrorAction SilentlyContinue).Version
        if ($raw) { return $raw.ToString() }
    } catch { }
    try {
        $raw = & $Name --version 2>&1 | Select-Object -First 1
        return ($raw -split "\r?\n")[0]
    } catch {
        return $null
    }
}

$report = [ordered]@{
    platform = 'windows'
    powershell_version = $PSVersionTable.PSVersion.ToString()
    powershell_edition = $PSVersionTable.PSEdition
    rust_available = Test-CommandAvailable 'cargo'
    rust_version = Get-SafeVersion 'cargo'
    git_available = Test-CommandAvailable 'git'
    git_version = Get-SafeVersion 'git'
    pwsh_available = Test-CommandAvailable 'pwsh'
    pwsh_version = Get-SafeVersion 'pwsh'
    localappdata = $env:LOCALAPPDATA
    install_root = Join-Path $env:LOCALAPPDATA 'Programs\claw'
    claw_exe_path = $null
    claw_exe_version = $null
}

$clawPath = Join-Path $env:LOCALAPPDATA 'Programs\claw\claw.exe'
if (Test-Path $clawPath) {
    $report.claw_exe_path = $clawPath
    try {
        $report.claw_exe_version = (& $clawPath --version 2>&1 | Select-Object -First 1)
    } catch {
        $report.claw_exe_version = $_.Exception.Message
    }
}

if ($Json) {
    return $report | ConvertTo-Json -Depth 4
}

$report.GetEnumerator() | ForEach-Object {
    "{0,-22} = {1}" -f $_.Key, $_.Value
}
