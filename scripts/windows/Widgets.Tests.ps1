# Tests for scripts\windows\Widgets.psm1, without Pester:
#
#   pwsh -NoProfile -File scripts/windows/Widgets.Tests.ps1
#
# The manifest, the WiX fragment, versions, ids and digests run on any
# system; nothing is built, signed or downloaded.
$ErrorActionPreference = "Stop"
Set-StrictMode -Version 3.0
Import-Module (Join-Path $PSScriptRoot "Widgets.psm1") -Force
$repo = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$source = Join-Path $repo "packaging/windows/widgets"

$script:failed = 0
$script:passed = 0
function Test([string]$Name, [scriptblock]$Body) {
    try {
        & $Body
        $script:passed++
    } catch {
        $script:failed++
        Write-Host "FAIL: $Name`n  $($_.Exception.Message)" -ForegroundColor Red
    }
}
function Assert-Equal($Expected, $Actual, [string]$What = "value") {
    if ($Expected -cne $Actual) { throw "$What`: expected <$Expected>, got <$Actual>" }
}
function Assert-True($Condition, [string]$What) {
    if (-not $Condition) { throw $What }
}
function Assert-Throws([scriptblock]$Body, [string]$Pattern) {
    try { & $Body } catch {
        if ($_.Exception.Message -notmatch $Pattern) {
            throw "threw <$($_.Exception.Message)>, not matching /$Pattern/"
        }
        return
    }
    throw "didn't throw (expected /$Pattern/)"
}
function New-TempDir {
    $dir = Join-Path ([IO.Path]::GetTempPath()) ("picacho-widgets-tests-" + [Guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory $dir | Out-Null
    return $dir
}

$runtime = [pscustomobject]@{
    Name = "Microsoft.WindowsAppRuntime.1.6"
    Publisher = "CN=Microsoft Corporation, O=Microsoft Corporation, L=Redmond, S=Washington, C=US"
    Version = "6000.318.2304.0"
    Architecture = "arm64"
}

Test "architectures and their targets" {
    Assert-Equal "win-arm64" (Get-PicachoArchitecture "ARM64").Rid "rid"
    Assert-Equal "aarch64-pc-windows-msvc" (Get-PicachoArchitecture "arm64").RustTarget "target"
    Assert-Equal "x86_64-pc-windows-msvc" (Get-PicachoArchitecture "x64").RustTarget "target"
    Assert-Throws { Get-PicachoArchitecture "x86" } "Unknown architecture"
}

Test "package versions from Cargo.toml's" {
    Assert-Equal "1.2.3.0" (ConvertTo-PicachoMsixVersion "1.2.3")
    Assert-Equal "0.9.0.0" (ConvertTo-PicachoMsixVersion "0.9.0-beta.1+abc")
    Assert-Throws { ConvertTo-PicachoMsixVersion "1.2" } "major.minor.patch"
    Assert-Throws { ConvertTo-PicachoMsixVersion "1.70000.0" } "65535"
}

Test "the Windows App SDK version and the manifest's runtime agree" {
    $sdk = Get-PicachoWindowsAppSdkVersion (Join-Path $source "PicachoWidgets.csproj")
    Assert-True ($sdk -match '^\d+\.\d+\.\d+$') "version $sdk"
    $majorMinor = ($sdk -split '\.')[0..1] -join "."
    [xml]$manifest = Get-Content -Raw (Join-Path $source "AppxManifest.xml")
    $dep = $manifest.Package.Dependencies.PackageDependency
    Assert-Equal "Microsoft.WindowsAppRuntime.$majorMinor" $dep.Name "the manifest's runtime"
}

Test "the manifest takes the build's architecture, version, publisher and runtime" {
    $doc = Get-PicachoWidgetsManifest -Template (Join-Path $source "AppxManifest.xml") -Arch arm64 -Version "1.4.2.0" `
        -Publisher "CN=Pinal Tech, O=Pinal Tech, L=Tucson, S=Arizona, C=US" -Runtime $runtime
    $ns = New-Object System.Xml.XmlNamespaceManager($doc.NameTable)
    $ns.AddNamespace("m", "http://schemas.microsoft.com/appx/manifest/foundation/windows10")
    $id = $doc.SelectSingleNode("/m:Package/m:Identity", $ns)
    Assert-Equal "arm64" $id.GetAttribute("ProcessorArchitecture") "architecture"
    Assert-Equal "1.4.2.0" $id.GetAttribute("Version") "version"
    Assert-Equal "CN=Pinal Tech, O=Pinal Tech, L=Tucson, S=Arizona, C=US" $id.GetAttribute("Publisher") "publisher"
    Assert-Equal "PinalTech.Picacho.Widgets" $id.GetAttribute("Name") "name"
    $dep = $doc.SelectSingleNode("/m:Package/m:Dependencies/m:PackageDependency", $ns)
    Assert-Equal "6000.318.2304.0" $dep.GetAttribute("MinVersion") "runtime version"
    # Customize is offered where a widget can be set to an account.
    $defs = @($doc.GetElementsByTagName("Definition"))
    foreach ($d in $defs) {
        $expected = if ($d.GetAttribute("Id") -eq "Picacho_Calendar") { "" } else { "true" }
        Assert-Equal $expected $d.GetAttribute("IsCustomizable") "$($d.GetAttribute('Id'))'s IsCustomizable"
    }
}

Test "an unsigned build's publisher lets Windows 11 install it unsigned" {
    $doc = Get-PicachoWidgetsManifest -Template (Join-Path $source "AppxManifest.xml") -Arch x64 -Version "1.0.0.0" -Runtime $runtime
    $id = $doc.GetElementsByTagName("Identity")[0]
    Assert-True ($id.GetAttribute("Publisher") -like "*OID.2.25.311729368913984317654407730594956997722=1") "publisher $($id.GetAttribute('Publisher'))"
    Assert-Equal "x64" $id.GetAttribute("ProcessorArchitecture") "architecture"
}

Test "the manifest refuses what isn't a version, publisher or the bundled runtime" {
    $template = Join-Path $source "AppxManifest.xml"
    Assert-Throws { Get-PicachoWidgetsManifest -Template $template -Arch x64 -Version "1.0.0" -Runtime $runtime } "package version"
    Assert-Throws { Get-PicachoWidgetsManifest -Template $template -Arch x64 -Version "1.0.0.70000" -Runtime $runtime } "package version"
    Assert-Throws { Get-PicachoWidgetsManifest -Template $template -Arch x64 -Version "1.0.0.0" -Publisher 'CN="x"' -Runtime $runtime } "certificate subject"
    Assert-Throws { Get-PicachoWidgetsManifest -Template $template -Arch x64 -Version "1.0.0.0" -Publisher "O=No Common Name" -Runtime $runtime } "certificate subject"
    $other = $runtime.PSObject.Copy()
    $other.Name = "Microsoft.WindowsAppRuntime.1.7"
    Assert-Throws { Get-PicachoWidgetsManifest -Template $template -Arch x64 -Version "1.0.0.0" -Runtime $other } "bundles Microsoft.WindowsAppRuntime.1.7"
}

Test "the manifest is read without DTDs" {
    $dir = New-TempDir
    try {
        $evil = Join-Path $dir "AppxManifest.xml"
        Set-Content -LiteralPath $evil -Value '<?xml version="1.0"?><!DOCTYPE p [<!ENTITY x SYSTEM "file:///etc/passwd">]><Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"><Identity Name="&x;" /></Package>'
        Assert-Throws { Get-PicachoWidgetsManifest -Template $evil -Arch x64 -Version "1.0.0.0" -Runtime $runtime } "DTD|DOCTYPE|prohibited"
    } finally { Remove-Item -Recurse -Force $dir }
}

Test "a package's identity is read from its manifest" {
    $dir = New-TempDir
    try {
        $content = Join-Path $dir "content"
        New-Item -ItemType Directory $content | Out-Null
        Set-Content -LiteralPath (Join-Path $content "AppxManifest.xml") -Value @"
<?xml version="1.0" encoding="utf-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10">
  <Identity Name="Microsoft.WindowsAppRuntime.1.6" Publisher="$($runtime.Publisher)" ProcessorArchitecture="ARM64" Version="6000.318.2304.0" />
</Package>
"@
        $msix = Join-Path $dir "Microsoft.WindowsAppRuntime.1.6.msix"
        Compress-Archive -Path (Join-Path $content "AppxManifest.xml") -DestinationPath ($msix + ".zip")
        Move-Item ($msix + ".zip") $msix
        $identity = Get-PicachoMsixIdentity $msix
        Assert-Equal "Microsoft.WindowsAppRuntime.1.6" $identity.Name "name"
        Assert-Equal $runtime.Publisher $identity.Publisher "publisher"
        Assert-Equal "arm64" $identity.Architecture "architecture"
        Assert-Equal "6000.318.2304.0" $identity.Version "version"
    } finally { Remove-Item -Recurse -Force $dir }
}

Test "stable GUIDs are stable, distinct and name-based" {
    $a = New-PicachoStableGuid "widgets/x64/"
    Assert-Equal $a (New-PicachoStableGuid "widgets/x64/") "same seed"
    Assert-True ($a -ne (New-PicachoStableGuid "widgets/arm64/")) "another architecture's"
    Assert-True ($a -match '^[0-9A-F]{8}-[0-9A-F]{4}-5[0-9A-F]{3}-[89AB][0-9A-F]{3}-[0-9A-F]{12}$') "version 5, RFC 4122 variant: $a"
}

$files = @(
    "PicachoWidgets.exe", "PicachoWidgets.dll", "PicachoWidgets.msix", "resources.pri",
    "Templates\inbox.json", "Templates\unread.json", "Assets\Square44x44Logo.png",
    "Runtime\Microsoft.WindowsAppRuntime.1.6.msix", "runtimes\win-x64\native\WebView2Loader.dll"
)

Test "the WiX fragment installs every file, one component per folder with an HKCU key path" {
    [xml]$wxs = Get-PicachoWidgetsWxs -Files $files -Arch x64
    $ns = New-Object System.Xml.XmlNamespaceManager($wxs.NameTable)
    $ns.AddNamespace("w", "http://wixtoolset.org/schemas/v4/wxs")
    $fileNodes = @($wxs.SelectNodes("//w:File", $ns))
    Assert-Equal $files.Count $fileNodes.Count "files"
    $exe = @($fileNodes | Where-Object { $_.Id -eq "WidgetsExeFile" })
    Assert-Equal 1 $exe.Count "WidgetsExeFile"
    Assert-Equal '$(var.WidgetsDir)\PicachoWidgets.exe' $exe[0].Source "the exe's source"
    $ids = @($wxs.SelectNodes("//*[@Id]", $ns) | ForEach-Object { $_.Id })
    Assert-Equal $ids.Count (@($ids | Sort-Object -Unique)).Count "unique ids"
    foreach ($id in $ids) { Assert-True ($id.Length -le 72 -and $id -match '^[A-Za-z_][A-Za-z0-9_.]*$') "id $id" }
    $components = @($wxs.SelectNodes("//w:Component", $ns))
    # The root, Templates, Assets, Runtime, runtimes, runtimes\win-x64 and its native.
    Assert-Equal 7 $components.Count "components"
    foreach ($c in $components) {
        $key = @($c.SelectNodes("w:RegistryValue[@KeyPath='yes']", $ns))
        Assert-Equal 1 $key.Count "$($c.Id)'s key path"
        Assert-Equal "HKCU" $key[0].Root "$($c.Id)'s key root"
        Assert-Equal 1 @($c.SelectNodes("w:RemoveFolder", $ns)).Count "$($c.Id)'s RemoveFolder"
        Assert-True ($c.Guid -match '^[0-9A-F-]{36}$') "$($c.Id)'s GUID"
    }
    $native = $wxs.SelectSingleNode("//w:DirectoryRef/w:Directory[@Name='runtimes']/w:Directory[@Name='win-x64']/w:Directory[@Name='native']", $ns)
    Assert-True ($null -ne $native) "nested folders"
    # The same files make the same fragment.
    Assert-Equal (Get-PicachoWidgetsWxs -Files $files -Arch x64) (Get-PicachoWidgetsWxs -Files ($files | Sort-Object -Descending) -Arch x64) "deterministic"
}

Test "the WiX fragment refuses names it can't install safely" {
    Assert-Throws { Get-PicachoWidgetsWxs -Files @("PicachoWidgets.exe", "..\evil.dll") -Arch x64 } "Won't install"
    Assert-Throws { Get-PicachoWidgetsWxs -Files @("PicachoWidgets.exe", "a`$(var.X).dll") -Arch x64 } "Won't install"
    Assert-Throws { Get-PicachoWidgetsWxs -Files @("PicachoWidgets.exe", "C:\x.dll") -Arch x64 } "Won't install"
    Assert-Throws { Get-PicachoWidgetsWxs -Files @("PicachoWidgets.dll") -Arch x64 } "no PicachoWidgets.exe"
    [xml]$escaped = Get-PicachoWidgetsWxs -Files @("PicachoWidgets.exe", "Fish & Chips\a'b.json") -Arch arm64
    Assert-True ($null -ne $escaped) "escaped names parse"
}

Test "the fragment is written for a folder's files" {
    $dir = New-TempDir
    try {
        New-Item -ItemType Directory (Join-Path $dir "Templates") | Out-Null
        Set-Content (Join-Path $dir "PicachoWidgets.exe") "x"
        Set-Content (Join-Path $dir "Templates/inbox.json") "{}"
        $out = Join-Path $dir "widgets.wxs"
        New-PicachoWidgetsWxs -StageDir $dir -Arch x64 -Out (Join-Path ([IO.Path]::GetTempPath()) "picacho-widgets-test.wxs") | Out-Null
        [xml]$wxs = Get-Content -Raw (Join-Path ([IO.Path]::GetTempPath()) "picacho-widgets-test.wxs")
        Assert-Equal 2 @($wxs.GetElementsByTagName("File")).Count "files"
        Assert-True (-not (Test-Path $out)) "written where asked"
    } finally {
        Remove-Item -Recurse -Force $dir
        Remove-Item -Force (Join-Path ([IO.Path]::GetTempPath()) "picacho-widgets-test.wxs") -ErrorAction SilentlyContinue
    }
}

Test "a folder's digest follows its files' names and contents" {
    $dir = New-TempDir
    try {
        New-Item -ItemType Directory (Join-Path $dir "sub") | Out-Null
        Set-Content (Join-Path $dir "a.txt") "one"
        Set-Content (Join-Path $dir "sub/b.txt") "two"
        $first = Get-PicachoTreeDigest $dir
        Assert-Equal $first (Get-PicachoTreeDigest $dir) "unchanged"
        Assert-True ($first -match '^[0-9A-F]{64}$') "SHA-256"
        Set-Content (Join-Path $dir "sub/b.txt") "three"
        $changed = Get-PicachoTreeDigest $dir
        Assert-True ($changed -ne $first) "a changed file"
        Move-Item (Join-Path $dir "sub/b.txt") (Join-Path $dir "sub/c.txt")
        Assert-True ((Get-PicachoTreeDigest $dir) -ne $changed) "a renamed file"
    } finally { Remove-Item -Recurse -Force $dir }
}

Write-Host "$($script:passed) passed, $($script:failed) failed"
if ($script:failed -gt 0) { exit 1 }
