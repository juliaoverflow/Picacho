# Picacho's Windows 11 Widgets Board provider (packaging\windows\widgets) in
# the MSI, for scripts\bundle-windows.ps1 (and bundle-windows-widgets.ps1,
# which registers a build for trying it out):
#
#   Build-PicachoWidgets       dotnet publish for one architecture (x64 or
#                              arm64), self-contained, and the Windows App
#                              SDK runtime's framework package beside it.
#                              Runs NuGet packages' build code: the build
#                              stage's, never where signing credentials are.
#   Copy-PicachoWidgetsPayload the build, checked, into a staging folder
#   New-PicachoWidgetsMsix     the sparse package (AppxManifest.xml with this
#                              build's architecture, version and publisher,
#                              resources.pri, logos), packed with the Windows
#                              SDK's makepri and makeappx
#   New-PicachoWidgetsWxs      the WiX fragment installing the staging folder
#                              in INSTALLDIR\Widgets (picacho.wxs)
#
# Nothing here signs: bundle-windows.ps1 signs PicachoWidgets.exe before the
# package is made (whose publisher must be the signer) and the package after.
$ErrorActionPreference = "Stop"
Set-StrictMode -Version 3.0

# The architectures an MSI is built for, by the name the MSI, MSIX and .NET
# give them, and Rust's target.
$script:Architectures = @{
    x64 = [pscustomobject]@{ Rid = "win-x64"; RustTarget = "x86_64-pc-windows-msvc"; Msix = "x64" }
    arm64 = [pscustomobject]@{ Rid = "win-arm64"; RustTarget = "aarch64-pc-windows-msvc"; Msix = "arm64" }
}

# What an unsigned package's publisher carries for Windows 11 to install it
# unsigned (AddPackageOptions.AllowUnsigned).
$script:UnsignedPublisher = "CN=Pinal Tech, OID.2.25.311729368913984317654407730594956997722=1"

# The Windows App SDK runtime's publisher, as its framework package names it.
$script:MicrosoftPublisher = "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US"

$script:ExeName = "PicachoWidgets.exe"
$script:PackageFile = "PicachoWidgets.msix"
$script:RuntimeFolder = "Runtime"
$script:MaxManifestBytes = 1MB

function Get-PicachoArchitecture([string]$Arch) {
    $key = "$Arch".ToLowerInvariant()
    if (-not $script:Architectures.ContainsKey($key)) {
        throw "Unknown architecture '$Arch': x64 or arm64"
    }
    return $script:Architectures[$key]
}

# A package's four-part version from Cargo.toml's major.minor.patch (each
# part at most 65535, as MSIX allows).
function ConvertTo-PicachoMsixVersion([string]$Version) {
    $core = ($Version -split '[-+]')[0]
    if ($core -notmatch '^(\d+)\.(\d+)\.(\d+)$') { throw "Version $Version doesn't start with major.minor.patch" }
    $parts = @([int64]$Matches[1], [int64]$Matches[2], [int64]$Matches[3])
    foreach ($p in $parts) { if ($p -gt 65535) { throw "Version $Version has a part over 65535, which MSIX can't hold" } }
    return "$($parts[0]).$($parts[1]).$($parts[2]).0"
}

# The Microsoft.WindowsAppSDK version packaging\windows\widgets references.
function Get-PicachoWindowsAppSdkVersion([string]$Project) {
    [xml]$xml = Get-Content -LiteralPath $Project -Raw
    $ref = @($xml.SelectNodes("/Project/ItemGroup/PackageReference[@Include='Microsoft.WindowsAppSDK']"))
    if ($ref.Count -ne 1 -or $ref[0].GetAttribute("Version") -notmatch '^\d+(\.\d+){1,3}$') {
        throw "$Project doesn't reference one exact Microsoft.WindowsAppSDK version"
    }
    return $ref[0].GetAttribute("Version")
}

# An XmlReader over untrusted XML: no DTDs or external entities, bounded.
function New-PicachoXmlReader([IO.Stream]$Stream) {
    $settings = New-Object System.Xml.XmlReaderSettings
    $settings.DtdProcessing = [System.Xml.DtdProcessing]::Prohibit
    $settings.XmlResolver = $null
    $settings.MaxCharactersInDocument = $script:MaxManifestBytes
    return [System.Xml.XmlReader]::Create($Stream, $settings)
}

# The identity in an MSIX package's AppxManifest.xml (read from the package).
function Get-PicachoMsixIdentity([string]$Path) {
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $zip = [IO.Compression.ZipFile]::OpenRead((Resolve-Path -LiteralPath $Path).Path)
    try {
        $entry = $zip.GetEntry("AppxManifest.xml")
        if (-not $entry -or $entry.Length -le 0 -or $entry.Length -gt $script:MaxManifestBytes) {
            throw "$Path has no readable AppxManifest.xml"
        }
        $stream = $entry.Open()
        try {
            $reader = New-PicachoXmlReader $stream
            try {
                while ($reader.Read()) {
                    if ($reader.NodeType -eq [System.Xml.XmlNodeType]::Element -and $reader.LocalName -eq "Identity") {
                        return [pscustomobject]@{
                            Name = $reader.GetAttribute("Name")
                            Publisher = $reader.GetAttribute("Publisher")
                            Version = $reader.GetAttribute("Version")
                            Architecture = "$($reader.GetAttribute('ProcessorArchitecture'))".ToLowerInvariant()
                        }
                    }
                }
            } finally { $reader.Dispose() }
        } finally { $stream.Dispose() }
    } finally { $zip.Dispose() }
    throw "$Path's manifest has no Identity"
}

# Throws unless $Path carries a valid signature of Microsoft's.
function Assert-PicachoMicrosoftSigned([string]$Path) {
    $signature = Get-AuthenticodeSignature -LiteralPath $Path
    $signer = ""
    if ($null -ne $signature.SignerCertificate) { $signer = [string]$signature.SignerCertificate.Subject }
    if ([string]$signature.Status -ne "Valid" -or $signer -notmatch '(^|,\s*)O=Microsoft Corporation(,|$)') {
        throw "$Path isn't signed by Microsoft ($($signature.Status), $signer)"
    }
}

# Builds the provider for $Arch into $OutDir: publish\ (the exe, the .NET
# runtime, Templates\) and Runtime\ (the Windows App SDK's framework package,
# from the NuGet package the build restored).
function Build-PicachoWidgets {
    param(
        [Parameter(Mandatory)][string]$Arch,
        [Parameter(Mandatory)][string]$OutDir,
        [string]$Project = "packaging\windows\widgets\PicachoWidgets.csproj"
    )
    $a = Get-PicachoArchitecture $Arch
    if (-not (Get-Command dotnet -ErrorAction SilentlyContinue)) {
        throw "The .NET 8 SDK is needed for the widgets: winget install Microsoft.DotNet.SDK.8"
    }
    if (Test-Path -LiteralPath $OutDir) { Remove-Item -Recurse -Force -LiteralPath $OutDir }
    $publish = Join-Path $OutDir "publish"
    # RestoreLockedMode: the packages restored are the ones packages.lock.json
    # names, with its content hashes.
    & dotnet publish $Project -c Release -r $a.Rid -p:RestoreLockedMode=true -o $publish -p:ContinuousIntegrationBuild=true | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "dotnet publish of the widgets failed (exit $LASTEXITCODE)" }
    if (-not (Test-Path -LiteralPath (Join-Path $publish $script:ExeName) -PathType Leaf)) {
        throw "dotnet publish made no $($script:ExeName)"
    }

    $sdkVersion = Get-PicachoWindowsAppSdkVersion $Project
    $nuget = if ($env:NUGET_PACKAGES) { $env:NUGET_PACKAGES } else { Join-Path $env:USERPROFILE ".nuget\packages" }
    $msixDir = Join-Path $nuget "microsoft.windowsappsdk\$sdkVersion\tools\MSIX\win10-$($a.Msix)"
    $runtime = @(Get-ChildItem -LiteralPath $msixDir -Filter "Microsoft.WindowsAppRuntime.*.msix" -File -ErrorAction SilentlyContinue |
            Where-Object { $_.Name -match '^Microsoft\.WindowsAppRuntime\.\d+\.\d+\.msix$' })
    if ($runtime.Count -ne 1) { throw "The Windows App SDK runtime package isn't in $msixDir" }
    $runtimeDir = Join-Path $OutDir $script:RuntimeFolder
    New-Item -ItemType Directory -Force $runtimeDir | Out-Null
    Copy-Item -LiteralPath $runtime[0].FullName -Destination $runtimeDir
    Write-Host "Built the widgets for $Arch in $OutDir"
}

# Copies a build (Build-PicachoWidgets's $OutDir) into $StageDir, after
# checking it: the exe is there, nothing is a link, and the runtime package
# is Microsoft's, for this architecture. Returns the runtime's identity.
function Copy-PicachoWidgetsPayload {
    param(
        [Parameter(Mandatory)][string]$WidgetsDir,
        [Parameter(Mandatory)][string]$StageDir,
        [Parameter(Mandatory)][string]$Arch,
        [switch]$SkipSignatureCheck
    )
    $a = Get-PicachoArchitecture $Arch
    $publish = Join-Path $WidgetsDir "publish"
    if (-not (Test-Path -LiteralPath (Join-Path $publish $script:ExeName) -PathType Leaf)) {
        throw "$publish has no $($script:ExeName): build the widgets first (bundle-windows.ps1 -Stage build)"
    }
    $links = @(Get-ChildItem -LiteralPath $WidgetsDir -Recurse -Force |
            Where-Object { $_.Attributes -band [IO.FileAttributes]::ReparsePoint })
    if ($links.Count -gt 0) { throw "The widgets' build holds links, which the MSI won't install: $($links.FullName -join ', ')" }
    $runtime = @(Get-ChildItem -LiteralPath (Join-Path $WidgetsDir $script:RuntimeFolder) -Filter "*.msix" -File -ErrorAction SilentlyContinue)
    if ($runtime.Count -ne 1) { throw "The widgets' build has no Windows App SDK runtime package" }
    $identity = Get-PicachoMsixIdentity $runtime[0].FullName
    if ($identity.Name -notmatch '^Microsoft\.WindowsAppRuntime\.\d+\.\d+$' -or $identity.Publisher -ne $script:MicrosoftPublisher) {
        throw "$($runtime[0].Name) isn't the Windows App SDK runtime ($($identity.Name) by $($identity.Publisher))"
    }
    if ($identity.Architecture -ne $a.Msix) {
        throw "$($runtime[0].Name) is for $($identity.Architecture), not $Arch"
    }
    if ($runtime[0].Name -ne "$($identity.Name).msix") { throw "$($runtime[0].Name) should be named $($identity.Name).msix" }
    if (-not $SkipSignatureCheck) { Assert-PicachoMicrosoftSigned $runtime[0].FullName }

    if (Test-Path -LiteralPath $StageDir) { Remove-Item -Recurse -Force -LiteralPath $StageDir }
    New-Item -ItemType Directory -Force $StageDir | Out-Null
    Copy-Item -Path (Join-Path $publish "*") -Destination $StageDir -Recurse
    # Symbols aren't installed.
    Get-ChildItem -LiteralPath $StageDir -Recurse -Filter "*.pdb" -File | Remove-Item -Force
    $stagedRuntime = Join-Path $StageDir $script:RuntimeFolder
    New-Item -ItemType Directory -Force $stagedRuntime | Out-Null
    Copy-Item -LiteralPath $runtime[0].FullName -Destination $stagedRuntime
    return $identity
}

# The manifest for this build: packaging\windows\widgets\AppxManifest.xml with
# its Identity's architecture, version and publisher, and the runtime's
# MinVersion set (its Name must be the runtime bundled).
function Get-PicachoWidgetsManifest {
    param(
        [Parameter(Mandatory)][string]$Template,
        [Parameter(Mandatory)][string]$Arch,
        [Parameter(Mandatory)][string]$Version,
        [string]$Publisher = "",
        [Parameter(Mandatory)]$Runtime
    )
    $a = Get-PicachoArchitecture $Arch
    if ($Version -notmatch '^\d{1,5}\.\d{1,5}\.\d{1,5}\.\d{1,5}$' -or
        @($Version -split '\.' | Where-Object { [int]$_ -gt 65535 }).Count -gt 0) {
        throw "$Version isn't a package version (four numbers, each at most 65535)"
    }
    if (-not $Publisher) { $Publisher = $script:UnsignedPublisher }
    if ($Publisher.Length -gt 8192 -or $Publisher -match '[\x00-\x1f"<>]' -or $Publisher -notmatch '(^|,\s*)CN=') {
        throw "The package's publisher isn't a certificate subject (CN=...): $Publisher"
    }
    if ($Runtime.Version -notmatch '^\d{1,5}\.\d{1,5}\.\d{1,5}\.\d{1,5}$') { throw "The runtime's version $($Runtime.Version) isn't a package version" }

    $doc = New-Object System.Xml.XmlDocument
    $doc.PreserveWhitespace = $true
    $doc.XmlResolver = $null
    $stream = [IO.File]::OpenRead((Resolve-Path -LiteralPath $Template).Path)
    try {
        $reader = New-PicachoXmlReader $stream
        try { $doc.Load($reader) } finally { $reader.Dispose() }
    } finally { $stream.Dispose() }
    $ns = New-Object System.Xml.XmlNamespaceManager($doc.NameTable)
    $ns.AddNamespace("m", "http://schemas.microsoft.com/appx/manifest/foundation/windows10")
    $identity = $doc.SelectSingleNode("/m:Package/m:Identity", $ns)
    if (-not $identity) { throw "$Template has no Identity" }
    $identity.SetAttribute("ProcessorArchitecture", $a.Msix)
    $identity.SetAttribute("Version", $Version)
    $identity.SetAttribute("Publisher", $Publisher)
    $dependency = @($doc.SelectNodes("/m:Package/m:Dependencies/m:PackageDependency", $ns))
    if ($dependency.Count -ne 1) { throw "$Template should depend on one package, the Windows App SDK runtime" }
    if ($dependency[0].GetAttribute("Name") -ne $Runtime.Name -or $dependency[0].GetAttribute("Publisher") -ne $Runtime.Publisher) {
        throw "$Template depends on $($dependency[0].GetAttribute('Name')), but the build bundles $($Runtime.Name): update the manifest with PicachoWidgets.csproj's Windows App SDK"
    }
    $dependency[0].SetAttribute("MinVersion", $Runtime.Version)
    return $doc
}

# The newest x64 tool $Name (makeappx.exe, makepri.exe) of the installed Windows SDKs.
function Find-PicachoSdkTool([string]$Name) {
    $kits = Join-Path ${env:ProgramFiles(x86)} "Windows Kits\10\bin"
    $found = Get-ChildItem -LiteralPath $kits -Directory -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -match '^\d+\.\d+\.\d+\.\d+$' } |
        Sort-Object { [version]$_.Name } -Descending |
        ForEach-Object { Join-Path $_.FullName "x64\$Name" } |
        Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } |
        Select-Object -First 1
    if (-not $found) { throw "$Name wasn't found: install the Windows 10/11 SDK" }
    return $found
}

# (Native tools' output goes to the host: in a function it would be returned.)
# Makes $StageDir\PicachoWidgets.msix, the sparse package: its manifest
# (Get-PicachoWidgetsManifest), resources.pri for its ms-resource: names
# (Strings\<language>\Resources.resw) and the logos, which are also put
# beside the exe. $WorkDir is scratch space.
function New-PicachoWidgetsMsix {
    param(
        [Parameter(Mandatory)][string]$StageDir,
        [Parameter(Mandatory)][string]$WorkDir,
        [Parameter(Mandatory)][string]$Arch,
        [Parameter(Mandatory)][string]$Version,
        [string]$Publisher = "",
        [Parameter(Mandatory)]$Runtime,
        [string]$Source = "packaging\windows\widgets",
        [string]$Icon = "assets\brand\icon.png"
    )
    $manifest = Get-PicachoWidgetsManifest -Template (Join-Path $Source "AppxManifest.xml") -Arch $Arch `
        -Version $Version -Publisher $Publisher -Runtime $Runtime
    if (Test-Path -LiteralPath $WorkDir) { Remove-Item -Recurse -Force -LiteralPath $WorkDir }
    $content = Join-Path $WorkDir "package"
    $pri = Join-Path $WorkDir "pri"
    New-Item -ItemType Directory -Force (Join-Path $content "Assets"), $pri | Out-Null
    $utf8 = New-Object Text.UTF8Encoding($false)
    $settings = New-Object System.Xml.XmlWriterSettings
    $settings.Encoding = $utf8
    $writer = [System.Xml.XmlWriter]::Create((Join-Path $content "AppxManifest.xml"), $settings)
    try { $manifest.Save($writer) } finally { $writer.Dispose() }
    foreach ($logo in "StoreLogo.png", "Square150x150Logo.png", "Square44x44Logo.png") {
        Copy-Item -LiteralPath $Icon -Destination (Join-Path $content "Assets\$logo")
    }

    # resources.pri, from the manifest and Strings\<language>\Resources.resw.
    $makepri = Find-PicachoSdkTool "makepri.exe"
    Copy-Item -Recurse -LiteralPath (Join-Path $Source "Strings") -Destination (Join-Path $pri "Strings")
    Copy-Item -LiteralPath (Join-Path $content "AppxManifest.xml") -Destination (Join-Path $pri "AppxManifest.xml")
    $priConfig = Join-Path $WorkDir "priconfig.xml"
    & $makepri createconfig /cf $priConfig /dq en-US /o | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "makepri createconfig failed" }
    & $makepri new /pr $pri /cf $priConfig /mn (Join-Path $pri "AppxManifest.xml") /of (Join-Path $content "resources.pri") /o | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "makepri new failed" }

    # /nv: a sparse package's manifest names an exe that isn't in it.
    $makeappx = Find-PicachoSdkTool "makeappx.exe"
    $msix = Join-Path $StageDir $script:PackageFile
    & $makeappx pack /d $content /p $msix /nv /o | Out-Host
    if ($LASTEXITCODE -ne 0) { throw "makeappx pack failed" }

    # The logos and strings beside the exe too, where the board may look
    # for them through the external location.
    Copy-Item -Recurse -Force -LiteralPath (Join-Path $content "Assets") -Destination $StageDir
    Copy-Item -Force -LiteralPath (Join-Path $content "resources.pri") -Destination $StageDir
    return $msix
}

# A GUID that is the same for the same $Seed in every build (a name-based,
# version 5 style UUID from SHA-256), for the MSI's components.
function New-PicachoStableGuid([string]$Seed) {
    $sha = [Security.Cryptography.SHA256]::Create()
    try { $hash = $sha.ComputeHash([Text.Encoding]::UTF8.GetBytes("tech.pinal.picacho/msi/$Seed")) } finally { $sha.Dispose() }
    $bytes = [byte[]]$hash[0..15]
    # System.Guid keeps its third field little-endian: byte 7 holds the version.
    $bytes[7] = ($bytes[7] -band 0x0F) -bor 0x50
    $bytes[8] = ($bytes[8] -band 0x3F) -bor 0x80
    return (New-Object Guid (, $bytes)).ToString().ToUpperInvariant()
}

# The folder part and the name part of a relative Windows path ("" for none),
# the same on any system (Split-Path takes "\" as a separator on Windows alone).
function Get-PicachoRelParent([string]$Rel) {
    $i = $Rel.LastIndexOf("\")
    if ($i -lt 0) { return "" }
    return $Rel.Substring(0, $i)
}
function Get-PicachoRelLeaf([string]$Rel) {
    return $Rel.Substring($Rel.LastIndexOf("\") + 1)
}

# A WiX id for $Text: $Prefix and 20 hex digits of its SHA-256.
function Get-PicachoWixId([string]$Prefix, [string]$Text) {
    $sha = [Security.Cryptography.SHA256]::Create()
    try { $hash = $sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($Text.ToLowerInvariant())) } finally { $sha.Dispose() }
    return $Prefix + (($hash[0..9] | ForEach-Object { $_.ToString("x2") }) -join "")
}

# The WiX fragment installing $Files (paths relative to the staging folder,
# which WiX finds through the WidgetsDir variable) into WIDGETSDIR: one
# component per folder, each with a registry key path (per-user components
# keep theirs under HKCU) and its folder removed on uninstall. The exe is
# WidgetsExeFile, which picacho.wxs's custom actions run.
function Get-PicachoWidgetsWxs {
    param([Parameter(Mandatory)][string[]]$Files, [Parameter(Mandatory)][string]$Arch)
    $null = Get-PicachoArchitecture $Arch
    $esc = { param($s) [Security.SecurityElement]::Escape($s) }
    $byDir = [ordered]@{}
    foreach ($file in ($Files | Sort-Object { $_.ToLowerInvariant() })) {
        $rel = $file.Replace("/", "\").TrimStart("\")
        if (-not $rel -or $rel -match '(^|\\)\.\.?(\\|$)' -or $rel -match '[\$!]\(' -or $rel -match '[\x00-\x1f]' -or $rel.Contains(":")) {
            throw "Won't install a file named $file"
        }
        $dir = Get-PicachoRelParent $rel
        if (-not $byDir.Contains($dir)) { $byDir[$dir] = New-Object System.Collections.Generic.List[string] }
        $byDir[$dir].Add($rel)
    }
    if (-not @($Files | Where-Object { $_.Replace("/", "\").TrimStart("\") -ieq $script:ExeName })) {
        throw "The widgets' files have no $($script:ExeName)"
    }

    # Every folder, parents first, as nested Directory elements.
    $dirIds = @{ "" = "WIDGETSDIR" }
    $allDirs = New-Object System.Collections.Generic.SortedSet[string] ([StringComparer]::OrdinalIgnoreCase)
    foreach ($dir in $byDir.Keys) {
        $d = $dir
        while ($d) { [void]$allDirs.Add($d); $d = Get-PicachoRelParent $d }
    }
    foreach ($d in $allDirs) { $dirIds[$d] = Get-PicachoWixId "wd" $d }
    $children = @{}
    foreach ($d in $allDirs) {
        $parent = Get-PicachoRelParent $d
        if (-not $children.ContainsKey($parent)) { $children[$parent] = New-Object System.Collections.Generic.List[string] }
        $children[$parent].Add($d)
    }
    $sb = New-Object Text.StringBuilder
    [void]$sb.AppendLine('<?xml version="1.0" encoding="utf-8"?>')
    [void]$sb.AppendLine('<!-- Made by scripts\windows\Widgets.psm1 (New-PicachoWidgetsWxs); not edited by hand. -->')
    [void]$sb.AppendLine('<Wix xmlns="http://wixtoolset.org/schemas/v4/wxs">')
    [void]$sb.AppendLine('  <Fragment>')
    [void]$sb.AppendLine('    <DirectoryRef Id="WIDGETSDIR">')
    $emit = $null
    $emit = {
        param($parent, $indent)
        if (-not $children.ContainsKey($parent)) { return }
        foreach ($d in $children[$parent]) {
            [void]$sb.AppendLine("$indent<Directory Id=`"$($dirIds[$d])`" Name=`"$(& $esc (Get-PicachoRelLeaf $d))`">")
            & $emit $d ($indent + "  ")
            [void]$sb.AppendLine("$indent</Directory>")
        }
    }
    & $emit "" "      "
    [void]$sb.AppendLine('    </DirectoryRef>')
    [void]$sb.AppendLine('    <ComponentGroup Id="WidgetsFiles">')
    # Folders without files of their own still need removing on uninstall.
    foreach ($d in @("") + @($allDirs)) {
        $dirId = $dirIds[$d]
        $name = if ($d) { $d } else { "." }
        $guid = New-PicachoStableGuid "widgets/$Arch/$($d.ToLowerInvariant())"
        [void]$sb.AppendLine("      <Component Id=`"$(Get-PicachoWixId 'wc' $d)`" Directory=`"$dirId`" Guid=`"$guid`">")
        if ($byDir.Contains($d)) {
            foreach ($rel in $byDir[$d]) {
                $id = if ($rel -ieq $script:ExeName) { "WidgetsExeFile" } else { Get-PicachoWixId "wf" $rel }
                [void]$sb.AppendLine("        <File Id=`"$id`" Source=`"`$(var.WidgetsDir)\$(& $esc $rel)`" />")
            }
        }
        [void]$sb.AppendLine("        <RegistryValue Root=`"HKCU`" Key=`"Software\Pinal Tech\Picacho\Widgets`" Name=`"$(& $esc $name)`" Type=`"integer`" Value=`"1`" KeyPath=`"yes`" />")
        [void]$sb.AppendLine("        <RemoveFolder Id=`"$(Get-PicachoWixId 'wr' $d)`" On=`"uninstall`" />")
        [void]$sb.AppendLine('      </Component>')
    }
    [void]$sb.AppendLine('    </ComponentGroup>')
    [void]$sb.AppendLine('  </Fragment>')
    [void]$sb.AppendLine('</Wix>')
    return $sb.ToString()
}

# Writes the fragment for everything in $StageDir to $Out.
function New-PicachoWidgetsWxs {
    param([Parameter(Mandatory)][string]$StageDir, [Parameter(Mandatory)][string]$Arch, [Parameter(Mandatory)][string]$Out)
    $root = (Resolve-Path -LiteralPath $StageDir).Path.TrimEnd("\", "/")
    $files = @(Get-ChildItem -LiteralPath $root -Recurse -File -Force | ForEach-Object { $_.FullName.Substring($root.Length + 1) })
    $wxs = Get-PicachoWidgetsWxs -Files $files -Arch $Arch
    [IO.File]::WriteAllText($Out, $wxs, (New-Object Text.UTF8Encoding($false)))
    return $Out
}

# A SHA-256 over every file under $Path (their relative paths and contents),
# for checking that a folder handed from one job to another is unchanged.
function Get-PicachoTreeDigest([string]$Path) {
    $root = (Resolve-Path -LiteralPath $Path).Path.TrimEnd("\", "/")
    $lines = Get-ChildItem -LiteralPath $root -Recurse -File -Force |
        ForEach-Object {
            $rel = $_.FullName.Substring($root.Length + 1).Replace("\", "/")
            "$rel`t$((Get-FileHash -Algorithm SHA256 -LiteralPath $_.FullName).Hash)"
        } |
        Sort-Object -CaseSensitive
    $sha = [Security.Cryptography.SHA256]::Create()
    try {
        $bytes = [Text.Encoding]::UTF8.GetBytes(($lines -join "`n"))
        return (($sha.ComputeHash($bytes) | ForEach-Object { $_.ToString("X2") }) -join "")
    } finally { $sha.Dispose() }
}

Export-ModuleMember -Function Get-PicachoArchitecture, ConvertTo-PicachoMsixVersion, Get-PicachoWindowsAppSdkVersion,
    Get-PicachoMsixIdentity, Assert-PicachoMicrosoftSigned, Build-PicachoWidgets, Copy-PicachoWidgetsPayload,
    Get-PicachoWidgetsManifest, Find-PicachoSdkTool, New-PicachoWidgetsMsix, New-PicachoStableGuid, Get-PicachoWixId,
    Get-PicachoWidgetsWxs, New-PicachoWidgetsWxs, Get-PicachoTreeDigest
