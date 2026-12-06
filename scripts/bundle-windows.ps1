# Builds Picacho for Windows and its installer, dist\Picacho-<version>-<arch>.msi,
# for x64 or ARM64 (-Arch), with the Windows 11 Widgets Board provider
# (packaging\windows\widgets) inside.
#
#   powershell -ExecutionPolicy Bypass -File scripts\bundle-windows.ps1 [release|debug] [-Arch x64|arm64]
#       [-Stage all|build|package] [-ExeDir <folder>] [-WidgetsDir <folder>] [-NoWidgets]
#
# Stages: "build" compiles picacho.exe, its console shim picacho-cli.exe
# (installed as bin\picacho.exe, the command line on PATH) and the widgets'
# provider and nothing more (no signing, so no credentials are needed or
# seen); "package" signs a picacho.exe, picacho-cli.exe and widgets already
# built (in -ExeDir and -WidgetsDir, or
# the build stage's folders), makes the MSIs and signs them; "all", the
# default, does both. release.yml builds in one job and packages in
# another, so the code that compiles (crates' build scripts, NuGet
# packages' build targets) never runs where the signing credentials are.
#
# ARM64 is cross-compiled on an x64 Windows (or built on an ARM64 one):
# rustup's aarch64-pc-windows-msvc target and Visual Studio's ARM64 C++
# build tools (and LLVM's clang, for crates that assemble with it).
#
# The widgets: PicachoWidgets.exe (self-contained .NET 8) goes in
# INSTALLDIR\Widgets with a sparse MSIX package, PicachoWidgets.msix, that
# gives it package identity, and the Windows App SDK runtime's framework
# package; the MSI registers the package after installing the files
# (PicachoWidgets.exe -RegisterPackage) and removes it before removing
# them. A signed build signs PicachoWidgets.exe and the package (whose
# publisher is the signer); an unsigned one's publisher carries the OID
# that lets Windows 11 install it unsigned. -NoWidgets leaves them out.
#
# Needs, on Windows:
#   - Rust's MSVC toolchain (rustup's default on Windows) and Visual Studio's
#     C++ build tools with a Windows SDK: GPUI compiles its shaders with the
#     SDK's fxc.exe in release builds, and RC.EXE builds the icon resource.
#     (Release builds can't be made on Linux for that reason.)
#   - Perl for OpenSSL's vendored build: Strawberry Perl, or Git for
#     Windows' perl.exe on PATH.
#   - The .NET SDK (8 or later), for the widgets and for the WiX Toolset
#     that builds the MSI:
#     `dotnet tool restore` installs the version pinned in
#     .config/dotnet-tools.json (5.0.2, under the MS-RL license; WiX 6 and
#     later add the Open Source Maintenance Fee EULA). This script runs it.
#     Signing with Azure Artifact Signing also needs the .NET 10 runtime.
#   - The Windows 10/11 SDK's makepri.exe and makeappx.exe, for the
#     widgets' package.
#
# Optional built-in sign-in registrations are read from .env, as by
# scripts/bundle.sh (see README, "Connect email"). So is how to sign:
# Azure Artifact Signing, a certificate in Windows' store (hardware tokens,
# cloud HSMs) or a .pfx; scripts\windows\Signing.psm1 lists the variables.
# Without them, picacho.exe and the MSI aren't signed and SmartScreen warns;
# PICACHO_REQUIRE_SIGNING=1 makes that an error, and every signature is
# checked (valid, timestamped, by PICACHO_SIGN_SUBJECT) after signing.

param(
    # (Not $Profile, which is PowerShell's own variable.)
    [ValidateSet("release", "debug")][string]$BuildProfile = "release",
    [ValidateSet("all", "build", "package")][string]$Stage = "all",
    [ValidateSet("x64", "arm64")][string]$Arch = "x64",
    [string]$ExeDir = "",
    [string]$WidgetsDir = "",
    [switch]$NoWidgets
)
$ErrorActionPreference = "Stop"
Set-StrictMode -Version 3.0
Set-Location (Join-Path $PSScriptRoot "..")
Import-Module (Join-Path $PSScriptRoot "windows\Signing.psm1") -Force
Import-Module (Join-Path $PSScriptRoot "windows\Widgets.psm1") -Force

if (Test-Path .env) {
    foreach ($line in Get-Content .env) {
        if ($line -match '^\s*([A-Za-z_][A-Za-z0-9_]*)\s*=\s*"?(.*?)"?\s*$' -and $line -notmatch '^\s*#') {
            [Environment]::SetEnvironmentVariable($Matches[1], $Matches[2], "Process")
        }
    }
}

# How to sign, read (and checked) before anything is built, so a mistake in
# it fails at once. $null: unsigned. The build stage never signs.
$signing = $null
$signingCache = "target\signing"
if ($Stage -ne "build") {
    $signing = Get-PicachoSigningConfig
    if ($signing) {
        Write-Host "Signing with $($signing.Method)"
    } else {
        Write-Warning "Not signing: picacho.exe and the MSI will be unsigned (see scripts\windows\Signing.psm1)"
    }
}

$target = (Get-PicachoArchitecture $Arch).RustTarget
$widgets = -not $NoWidgets
if (-not $WidgetsDir) { $WidgetsDir = "target\widgets\$Arch" }
if ($Stage -ne "package") {
    $cargoArgs = @("build", "--locked", "--target", $target)
    if ($BuildProfile -eq "release") { $cargoArgs += "--release" }
    & cargo @cargoArgs
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
    if ($widgets) { Build-PicachoWidgets -Arch $Arch -OutDir $WidgetsDir }
}
if (-not $ExeDir) { $ExeDir = "target\$target\$BuildProfile" }
foreach ($name in @("picacho.exe", "picacho-cli.exe")) {
    if (-not (Test-Path -LiteralPath (Join-Path $ExeDir $name) -PathType Leaf)) { throw "$name isn't in $ExeDir" }
}
$ExeDir = (Resolve-Path -LiteralPath $ExeDir).Path
$exe = Join-Path $ExeDir "picacho.exe"
$cli = Join-Path $ExeDir "picacho-cli.exe"
# Both are the architecture asked for (their PE header's machine), and the
# shim a console program (its optional header's subsystem, 3), so shells
# wait for it.
$machine = @{ x64 = 0x8664; arm64 = 0xAA64 }[$Arch]
foreach ($file in @($exe, $cli)) {
    $stream = [IO.File]::OpenRead($file)
    try {
        $reader = New-Object IO.BinaryReader($stream)
        $stream.Position = 0x3C
        $pe = $reader.ReadInt32()
        $stream.Position = $pe + 4
        $found = $reader.ReadUInt16()
        # The subsystem: 68 bytes into the optional header, which follows
        # the signature (4) and the file header (20).
        $stream.Position = $pe + 24 + 68
        $subsystem = $reader.ReadUInt16()
    } finally { $stream.Dispose() }
    if ($found -ne $machine) { throw ("$file is for machine 0x{0:X4}, not {1}" -f $found, $Arch) }
    if ($file -eq $cli -and $subsystem -ne 3) { throw "$file isn't a console program (subsystem $subsystem)" }
}
if ($Stage -eq "build") {
    Write-Host "Built $exe and $cli"
    if ($widgets) { Write-Host "Built the widgets in $WidgetsDir" }
    return
}

$version = (Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"([^"]+)"' |
    Select-Object -First 1).Matches[0].Groups[1].Value
# MSI versions are major.minor.build, numbers only.
$msiVersion = ($version -split '[-+]')[0]
if ($msiVersion -notmatch '^\d+\.\d+\.\d+$') { throw "Cargo.toml's version $version doesn't start with major.minor.patch" }

# picacho.exe and picacho-cli.exe are signed before WiX puts them in the
# MSI (and checked again once the MSIs are made, as they are what they
# install).
if ($signing) {
    Invoke-PicachoSign -Config $signing -Files @($exe, $cli) -CacheDir $signingCache
}

# The widgets: staged (checked, PicachoWidgets.exe signed), then their
# sparse package made for this build's architecture, version and signer
# and signed, then the WiX fragment for the staged folder.
New-Item -ItemType Directory -Force target | Out-Null
$widgetsStage = $null
$widgetsWxs = $null
$widgetsSigned = @()
if ($widgets) {
    $widgetsStage = Join-Path (Resolve-Path -LiteralPath "target").Path "widgets-stage\$Arch"
    $runtime = Copy-PicachoWidgetsPayload -WidgetsDir $WidgetsDir -StageDir $widgetsStage -Arch $Arch
    $publisher = ""
    if ($signing) {
        # Ours alone: the .NET runtime's and the Windows App SDK's files carry Microsoft's signatures.
        $ours = @("PicachoWidgets.exe", "PicachoWidgets.dll") | ForEach-Object { Join-Path $widgetsStage $_ }
        Invoke-PicachoSign -Config $signing -Files $ours -CacheDir $signingCache
        # The package's publisher is exactly the signing certificate's subject.
        $publisher = [string](Get-AuthenticodeSignature -LiteralPath $ours[0]).SignerCertificate.Subject
        if (-not $publisher) { throw "PicachoWidgets.exe's signer has no subject" }
        $widgetsSigned += $ours
    }
    $msix = New-PicachoWidgetsMsix -StageDir $widgetsStage -WorkDir "target\widgets-msix\$Arch" -Arch $Arch `
        -Version (ConvertTo-PicachoMsixVersion $version) -Publisher $publisher -Runtime $runtime
    if ($signing) {
        Invoke-PicachoSign -Config $signing -Files @($msix) -CacheDir $signingCache
        $widgetsSigned += $msix
    }
    $widgetsWxs = New-PicachoWidgetsWxs -StageDir $widgetsStage -Arch $Arch -Out (Join-Path (Resolve-Path -LiteralPath "target").Path "widgets-$Arch.wxs")
    Write-Host "Staged the widgets ($Arch) in $widgetsStage"
}

if (-not (Get-Command dotnet -ErrorAction SilentlyContinue)) {
    throw "The .NET SDK is needed for the WiX Toolset: winget install Microsoft.DotNet.SDK.8"
}
& dotnet tool restore
if ($LASTEXITCODE -ne 0) { throw "dotnet tool restore (WiX) failed" }

# WiX runs from the package `dotnet tool restore` put in NuGet's cache,
# not through `dotnet tool run`, whose own parsing took WiX's -d (as its
# --diagnostics) or passed `--` on to WiX, which refuses it.
$wixVersion = (Get-Content .config\dotnet-tools.json -Raw | ConvertFrom-Json).tools.wix.version
$nuget = if ($env:NUGET_PACKAGES) { $env:NUGET_PACKAGES } else { Join-Path $env:USERPROFILE ".nuget\packages" }
$wix = Get-ChildItem (Join-Path $nuget "wix\$wixVersion\tools") -Recurse -Filter wix.dll |
    Select-Object -First 1
if (-not $wix) { throw "WiX $wixVersion isn't in $nuget after dotnet tool restore" }
# WiX's code runs here, where the signing credentials may be: its package,
# as NuGet's cache keeps it, is checked against the one published (5.0.2).
# Another WiX version needs its hash here.
$knownWix = @{ "5.0.2" = "F30EF0C74E2A986126539C5780BE93AC24E8136EAF723B1937B26272703AE173" }
$wixPackage = Join-Path $nuget "wix\$wixVersion\wix.$wixVersion.nupkg"
if (-not (Test-Path -LiteralPath $wixPackage -PathType Leaf)) { throw "WiX's package isn't at $wixPackage" }
$wixHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $wixPackage).Hash
if (-not $knownWix.ContainsKey($wixVersion) -or $knownWix[$wixVersion] -ne $wixHash) {
    throw "WiX $wixVersion's package doesn't match its known SHA-256 ($wixHash)"
}

# The installer's dialogs (WixUI_Minimal) come from WiX's UI extension, a
# NuGet package of the same version (MS-RL), unpacked under target\.
$uiDir = "target\wix\wixtoolset.ui.wixext.$wixVersion"
$uiExt = Join-Path $uiDir "wixext5\WixToolset.UI.wixext.dll"
if (-not (Test-Path $uiExt)) {
    New-Item -ItemType Directory -Force $uiDir | Out-Null
    $nupkg = Join-Path $uiDir "package.zip"
    Invoke-WebRequest -UseBasicParsing -OutFile $nupkg `
        "https://api.nuget.org/v3-flatcontainer/wixtoolset.ui.wixext/$wixVersion/wixtoolset.ui.wixext.$wixVersion.nupkg"
    # Its code runs in the build: checked against the package as published
    # (5.0.2) before it is unpacked. Another WiX version needs its hash here.
    $known = @{ "5.0.2" = "5EF2C707614B9F70B6BBADD2D4ABCB4124EFEE215E9B16BFBC80113079A604C7" }
    $hash = (Get-FileHash -Algorithm SHA256 $nupkg).Hash
    if (-not $known.ContainsKey($wixVersion) -or $known[$wixVersion] -ne $hash) {
        Remove-Item -Force $nupkg
        throw "WiX's UI extension $wixVersion doesn't match its known SHA-256 ($hash)"
    }
    Expand-Archive -Force $nupkg $uiDir
    if (-not (Test-Path $uiExt)) { throw "WiX's UI extension wasn't found in its package" }
}

New-Item -ItemType Directory -Force dist | Out-Null
# WiX 5 targets .NET 6; roll forward to whichever newer runtime is here.
$env:DOTNET_ROLL_FORWARD = "Major"
# An installer in each language of packaging\windows\picacho.<culture>.wxl:
# English's is Picacho-<version>-<arch>.msi, the others' end in their culture.
$msis = @()
foreach ($loc in Get-ChildItem packaging\windows\picacho.*.wxl) {
    $culture = $loc.Name -replace '^picacho\.(.+)\.wxl$', '$1'
    $suffix = if ($culture -eq "en-US") { "" } else { "-$culture" }
    $msi = "dist\Picacho-$version-$Arch$suffix.msi"
    # MSVC links WebView2's loader statically: no DLL beside the app.
    $wixArgs = @(
        $wix.FullName, "build", "-arch", $Arch,
        "-ext", $uiExt,
        "-culture", $culture,
        "-loc", $loc.FullName,
        "-define", "Version=$msiVersion",
        "-define", "ExeDir=$ExeDir",
        "-define", "WebView2Loader=no"
    )
    if ($widgets) {
        $wixArgs += @("-define", "Widgets=yes", "-define", "WidgetsDir=$widgetsStage", $widgetsWxs)
    } else {
        $wixArgs += @("-define", "Widgets=no")
    }
    $wixArgs += @("-out", $msi, "packaging\windows\picacho.wxs")
    Write-Host "dotnet $($wixArgs -join ' ')"
    & dotnet @wixArgs
    if ($LASTEXITCODE -ne 0) { throw "wix build failed (exit $LASTEXITCODE): see WiX's errors above" }
    $msis += $msi
    Write-Host "Built $msi"
}
if ($msis.Count -eq 0) { throw "No installer was built (packaging\windows\picacho.*.wxl)" }
if ($signing) {
    # All of them in one signing.
    Invoke-PicachoSign -Config $signing -Files $msis -CacheDir $signingCache
    # And picacho.exe, picacho-cli.exe and the widgets, as packaged, are
    # still the signed ones.
    Assert-PicachoSigned -Files (@($exe, $cli) + $widgetsSigned) -Subject $signing.Subject -Thumbprint $signing.Thumbprint
}
