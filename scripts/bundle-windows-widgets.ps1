# Builds Picacho's Windows 11 Widgets Board provider (Inbox, Unread Mail,
# Calendar, Packages, Receipts) on its own, for trying it out without the
# MSI, and optionally registers it for this user, as the MSI would.
#
#   powershell -ExecutionPolicy Bypass -File scripts\bundle-windows-widgets.ps1 [-Arch x64|arm64] [-Register|-Unregister]
#
# The build goes in dist\PicachoWidgets-<arch>, unsigned: its package's
# publisher carries the OID that lets Windows 11 install it unsigned.
# Picacho's MSI (scripts\bundle-windows.ps1) installs the same build in
# INSTALLDIR\Widgets; register one or the other, not both, as they're the
# same package. -Unregister removes it (whichever registered it).
#
# Needs Windows 11 with the .NET 8 SDK and the Windows 10/11 SDK (makepri,
# makeappx). -Arch defaults to this computer's.

param(
    [ValidateSet("", "x64", "arm64")][string]$Arch = "",
    [switch]$Register,
    [switch]$Unregister
)
$ErrorActionPreference = "Stop"
Set-StrictMode -Version 3.0
Set-Location (Join-Path $PSScriptRoot "..")
Import-Module (Join-Path $PSScriptRoot "windows\Widgets.psm1") -Force

# PicachoWidgets.exe is a Windows (GUI) program: PowerShell doesn't wait
# for one run with &, so it is started and waited for.
function Invoke-Widgets([string]$Exe, [string]$Option) {
    $process = Start-Process -FilePath $Exe -ArgumentList $Option -Wait -PassThru -NoNewWindow
    if ($process.ExitCode -ne 0) {
        throw "PicachoWidgets.exe $Option failed (exit $($process.ExitCode)): see $env:TEMP\Picacho\widgets-registration.log"
    }
}

if (-not $Arch) {
    $native = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
    $Arch = if ($native -eq "ARM64") { "arm64" } else { "x64" }
}
$outDir = "dist\PicachoWidgets-$Arch"

if ($Unregister) {
    $exe = Join-Path $outDir "PicachoWidgets.exe"
    if (-not (Test-Path -LiteralPath $exe)) { throw "$exe isn't built: nothing to unregister it with" }
    Invoke-Widgets (Resolve-Path -LiteralPath $exe).Path "-UnregisterPackage"
    Write-Host "Removed Picacho Widgets from the Widgets Board."
    return
}

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"([^"]+)"' |
    Select-Object -First 1).Matches[0].Groups[1].Value
$buildDir = "target\widgets\$Arch"
Build-PicachoWidgets -Arch $Arch -OutDir $buildDir
New-Item -ItemType Directory -Force dist | Out-Null
$runtime = Copy-PicachoWidgetsPayload -WidgetsDir $buildDir -StageDir $outDir -Arch $Arch
$msix = New-PicachoWidgetsMsix -StageDir $outDir -WorkDir "target\widgets-msix\$Arch" -Arch $Arch `
    -Version (ConvertTo-PicachoMsixVersion $version) -Runtime $runtime
Write-Host "Built the Windows 11 Widgets provider ($Arch) in $outDir ($msix)"

if ($Register) {
    $exe = (Resolve-Path -LiteralPath (Join-Path $outDir "PicachoWidgets.exe")).Path
    Invoke-Widgets $exe "-RegisterPackage"
    Write-Host "Registered Picacho Widgets with the Windows 11 Widgets Board (Win + W)."
}
