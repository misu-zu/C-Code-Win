#Requires -Version 5.1
<#
.SYNOPSIS
    Emit a structured status snapshot for the Windows 11 Claw environment.
#>
[CmdletBinding()]
param(
    [switch]$Json
)

$ErrorActionPreference = 'Stop'

$status = [ordered]@{
    platform = 'windows'
    edition = $PSVersionTable.PSEdition
    version = $PSVersionTable.PSVersion.ToString()
    cwd = $PWD.Path
    localappdata = $env:LOCALAPPDATA
    config_home = Join-Path $env:LOCALAPPDATA 'Programs\claw'
    install_root = Join-Path $env:LOCALAPPDATA 'Programs\claw'
    claw_exe_exists = Test-Path (Join-Path $env:LOCALAPPDATA 'Programs\claw\claw.exe')
    cargo_available = [bool](Get-Command cargo -ErrorAction SilentlyContinue)
    git_available = [bool](Get-Command git -ErrorAction SilentlyContinue)
    pwsh_available = [bool](Get-Command pwsh -ErrorAction SilentlyContinue)
}

if ($Json) {
    return $status | ConvertTo-Json -Depth 4
}

$status.GetEnumerator() | ForEach-Object {
    "{0,-22} = {1}" -f $_.Key, $_.Value
}
