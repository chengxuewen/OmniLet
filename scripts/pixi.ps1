# scripts/pixi.ps1 — activate this workspace's pixi environment in the current
# PowerShell session (T9.2, mirrors the Unix front door).
# NOTE: the ROOT /pixi.ps1 path is gitignored by an earlier decision (activation scripts
# are bootstrap-generated); this tracked copy lives under scripts/ so the Windows entry
# point is reviewable in git instead of appearing only on someone's machine.
#
# Syntax-verified only: no Windows machine has run it.
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)

if (-not (Get-Command pixi -ErrorAction SilentlyContinue)) {
    $candidate = Join-Path $env:USERPROFILE ".pixi\bin\pixi.exe"
    if (Test-Path $candidate) {
        $env:PATH = (Split-Path -Parent $candidate) + ";" + $env:PATH
    } else {
        Write-Error "pixi not found (install: https://pixi.sh)"
        exit 127
    }
}

Push-Location $root
try {
    pixi shell-hook --shell powershell | Out-String | Invoke-Expression
} finally {
    Pop-Location
}
Write-Host "pixi workspace activated at $root"
