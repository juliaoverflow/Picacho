# Authenticode signing for Picacho's Windows builds: picacho.exe and its MSI.
# Used by scripts\bundle-windows.ps1 (locally and in release.yml); its pure
# parts are tested by scripts\windows\Signing.Tests.ps1, which runs on any
# system with PowerShell 7.
#
# Works in Windows PowerShell 5.1 and PowerShell 7.
#
# How to sign is read from the environment (or .env, which the bundle script
# loads), one way at a time. PICACHO_SIGN_METHOD names it; without it, the
# first variable set of the three below chooses it:
#
#   artifact-signing    Azure Artifact Signing (formerly Trusted Signing),
#                       which keeps the key in Microsoft's HSMs and issues a
#                       short-lived certificate for each signing. Releases are
#                       signed this way (release.yml).
#     PICACHO_ARTIFACT_SIGNING_ENDPOINT    https://<region>.codesigning.azure.net
#     PICACHO_ARTIFACT_SIGNING_ACCOUNT     the Artifact Signing account
#     PICACHO_ARTIFACT_SIGNING_PROFILE     its certificate profile
#     PICACHO_ARTIFACT_SIGNING_CREDENTIAL  optional: the only Azure credential
#                                          to try (e.g. AzureCliCredential);
#                                          all are tried in turn without it
#   certificate-store   a certificate in Windows' store, by its SHA-1
#                       thumbprint: hardware tokens (YubiKey, SafeNet) and
#                       cloud HSMs whose key storage provider puts their
#                       certificate there (DigiCert KeyLocker, SSL.com eSigner).
#     PICACHO_SIGNTOOL_SHA1                the certificate's thumbprint
#     PICACHO_SIGNTOOL_STORE               optional: the store (default My)
#   pfx                 a .pfx file. Code signing keys issued since June 2023
#                       live on hardware, so this suits older certificates and
#                       test certificates.
#     PICACHO_SIGNTOOL_CERT                the .pfx
#     PICACHO_SIGNTOOL_PASSWORD            its password (may be empty)
#   none                no signing, even with the variables above set.
#
# Every way:
#   PICACHO_SIGN_SUBJECT     the signer certificate's subject the signatures
#                            must carry, e.g. "CN=Pinal Tech, O=Pinal Tech, ..."
#   PICACHO_SIGN_SHA1        or its thumbprint (not for Artifact Signing,
#                            whose certificates change every few days)
#   PICACHO_TIMESTAMP_URL    the RFC 3161 timestamp server (Artifact Signing
#                            always uses Microsoft's own)
#   PICACHO_REQUIRE_SIGNING  "1": fail rather than build anything unsigned,
#                            and require PICACHO_SIGN_SUBJECT or _SHA1
#   PICACHO_SIGNTOOL         optional: the signtool.exe to use (otherwise the
#                            newest x64 one in the Windows SDK)

Set-StrictMode -Version 3.0

# Azure's Artifact Signing client, the dlib signtool loads: this package
# version, checked against its SHA-256 as published on nuget.org before it is
# unpacked, since its code runs while signing. Another version needs its hash.
$script:ArtifactSigningPackage = "Microsoft.ArtifactSigning.Client"
$script:ArtifactSigningVersion = "1.0.151"
$script:ArtifactSigningSha256 = "35375A4BC4E1102DA729FC3D8D9925F774C3BAAE6B8B7FF6398D948CA9AB0D8A"
# Its own timestamp service (the dlib's certificates last three days, so a
# signature without a timestamp would stop verifying after that).
$script:ArtifactSigningTimestamp = "http://timestamp.acs.microsoft.com"
# The dlib needs signtool from Windows SDK 10.0.22621.755 or later.
$script:ArtifactSigningMinSdk = [version]"10.0.22621.0"
$script:DefaultTimestamp = "http://timestamp.digicert.com"
# Azure.Identity's DefaultAzureCredential, in the dlib's names.
$script:AzureCredentials = @(
    "EnvironmentCredential",
    "ManagedIdentityCredential",
    "WorkloadIdentityCredential",
    "SharedTokenCacheCredential",
    "VisualStudioCredential",
    "VisualStudioCodeCredential",
    "AzureCliCredential",
    "AzurePowerShellCredential",
    "AzureDeveloperCliCredential",
    "InteractiveBrowserCredential"
)
$script:Methods = @("artifact-signing", "certificate-store", "pfx", "none")
# Seconds before signtool's second try (twice that before the third).
$script:RetryDelaySeconds = 10

function Get-EnvValue([hashtable]$Environment, [string]$Name) {
    $value = $null
    if ($null -ne $Environment) {
        if ($Environment.ContainsKey($Name)) { $value = $Environment[$Name] }
    } else {
        $value = [Environment]::GetEnvironmentVariable($Name, "Process")
    }
    if ($null -eq $value) { return "" }
    return ([string]$value).Trim()
}

# A SHA-1 thumbprint as signtool and .NET show it: 40 hex digits, upper
# case. Spaces and colons (as certmgr copies it) are dropped.
function ConvertTo-PicachoThumbprint([string]$Value, [string]$Name) {
    $clean = ($Value -replace '[\s:]', '').ToUpperInvariant()
    # A thumbprint pasted from certmgr can start with an invisible mark.
    $clean = $clean -replace '[^\x20-\x7E]', ''
    if ($clean -notmatch '^[0-9A-F]{40}$') {
        throw "$Name must be a certificate's SHA-1 thumbprint (40 hex digits)"
    }
    return $clean
}

# The timestamp server: an absolute http(s) URL with a host and nothing
# secret in it. RFC 3161 answers are signed by the timestamp authority, so
# plain HTTP (what most authorities serve) is safe for them.
function Test-PicachoTimestampUrl([string]$Url) {
    $uri = $null
    if (-not [Uri]::TryCreate($Url, [UriKind]::Absolute, [ref]$uri)) {
        throw "PICACHO_TIMESTAMP_URL isn't an absolute URL: $Url"
    }
    if ($uri.Scheme -ne "http" -and $uri.Scheme -ne "https") {
        throw "PICACHO_TIMESTAMP_URL must be http or https, not $($uri.Scheme)"
    }
    if ([string]::IsNullOrEmpty($uri.Host)) { throw "PICACHO_TIMESTAMP_URL has no host" }
    if (-not [string]::IsNullOrEmpty($uri.UserInfo)) {
        throw "PICACHO_TIMESTAMP_URL mustn't carry a user name or password"
    }
    if ($Url -match '[\s"]') { throw "PICACHO_TIMESTAMP_URL mustn't contain spaces or quotes" }
    return $uri.AbsoluteUri
}

# Artifact Signing's regional endpoints are https://<region>.codesigning.azure.net
# (the dlib refuses any other host too, before it sends credentials).
function Test-PicachoArtifactSigningEndpoint([string]$Endpoint) {
    $uri = $null
    if (-not [Uri]::TryCreate($Endpoint, [UriKind]::Absolute, [ref]$uri)) {
        throw "PICACHO_ARTIFACT_SIGNING_ENDPOINT isn't an absolute URL: $Endpoint"
    }
    if ($uri.Scheme -ne "https") { throw "PICACHO_ARTIFACT_SIGNING_ENDPOINT must be https" }
    if (-not [string]::IsNullOrEmpty($uri.UserInfo) -or -not $uri.IsDefaultPort -or
        $uri.Query -or $uri.Fragment -or ($uri.AbsolutePath -ne "/")) {
        throw "PICACHO_ARTIFACT_SIGNING_ENDPOINT must be just https://<region>.codesigning.azure.net"
    }
    $hostName = $uri.Host.ToLowerInvariant()
    if ($hostName -notmatch '^[a-z0-9]+(-[a-z0-9]+)*\.codesigning\.azure\.net$') {
        throw "PICACHO_ARTIFACT_SIGNING_ENDPOINT's host must be <region>.codesigning.azure.net, not $hostName"
    }
    return "https://$hostName"
}

# Account and certificate profile names: letters, digits and single hyphens
# inside, as Azure allows them.
function Test-PicachoAzureName([string]$Value, [string]$Name, [int]$Min, [int]$Max) {
    if ($Value.Length -lt $Min -or $Value.Length -gt $Max -or
        $Value -notmatch '^[A-Za-z][A-Za-z0-9]*(-[A-Za-z0-9]+)*$') {
        throw "$Name must be $Min to $Max letters, digits and single hyphens, starting with a letter"
    }
    return $Value
}

# A distinguished name as Windows shows a certificate's subject
# ("CN=..., O=..., C=..."), however it was written: parsed, then decoded
# again from its encoding, so spacing doesn't matter but values' case does.
function ConvertTo-PicachoDistinguishedName([string]$Name) {
    $parsed = New-Object System.Security.Cryptography.X509Certificates.X500DistinguishedName($Name)
    return (New-Object System.Security.Cryptography.X509Certificates.X500DistinguishedName(, $parsed.RawData)).Name
}

# How to sign, from the environment (or the hashtable given, for tests).
# $null means unsigned.
function Get-PicachoSigningConfig {
    param([hashtable]$Environment = $null)
    $get = { param($n) Get-EnvValue $Environment $n }

    $required = (& $get "PICACHO_REQUIRE_SIGNING") -in @("1", "true", "yes")
    $method = (& $get "PICACHO_SIGN_METHOD").ToLowerInvariant()
    if ($method) {
        if ($method -notin $script:Methods) {
            throw "PICACHO_SIGN_METHOD must be one of $($script:Methods -join ', '), not $method"
        }
    } elseif (& $get "PICACHO_ARTIFACT_SIGNING_ENDPOINT") {
        $method = "artifact-signing"
    } elseif (& $get "PICACHO_SIGNTOOL_SHA1") {
        $method = "certificate-store"
    } elseif (& $get "PICACHO_SIGNTOOL_CERT") {
        $method = "pfx"
    } else {
        $method = "none"
    }

    if ($method -eq "none") {
        if ($required) {
            throw "PICACHO_REQUIRE_SIGNING is set, but no way to sign is (see scripts\windows\Signing.psm1)"
        }
        return $null
    }

    $config = [ordered]@{
        Method = $method
        Required = $required
        Subject = $null
        Thumbprint = $null
        TimestampUrl = $null
        SignTool = & $get "PICACHO_SIGNTOOL"
    }

    $subject = & $get "PICACHO_SIGN_SUBJECT"
    if ($subject) {
        $normalized = $null
        try { $normalized = ConvertTo-PicachoDistinguishedName $subject } catch { $normalized = $null }
        if (-not $normalized -or $normalized -notmatch '=') {
            throw "PICACHO_SIGN_SUBJECT isn't a distinguished name (CN=..., O=..., ...): $subject"
        }
        $config.Subject = $normalized
    }
    $pin = & $get "PICACHO_SIGN_SHA1"
    if ($pin) {
        if ($method -eq "artifact-signing") {
            throw "PICACHO_SIGN_SHA1 can't pin Artifact Signing, whose certificates change every few days: set PICACHO_SIGN_SUBJECT"
        }
        $config.Thumbprint = ConvertTo-PicachoThumbprint $pin "PICACHO_SIGN_SHA1"
    }
    if ($required -and -not $config.Subject -and -not $config.Thumbprint) {
        throw "PICACHO_REQUIRE_SIGNING needs the expected signer: PICACHO_SIGN_SUBJECT (or PICACHO_SIGN_SHA1)"
    }

    $timestamp = & $get "PICACHO_TIMESTAMP_URL"
    switch ($method) {
        "artifact-signing" {
            if ($timestamp -and $timestamp.TrimEnd("/") -ne $script:ArtifactSigningTimestamp) {
                throw "Artifact Signing timestamps with $($script:ArtifactSigningTimestamp); leave PICACHO_TIMESTAMP_URL unset"
            }
            $config.TimestampUrl = $script:ArtifactSigningTimestamp
            $endpoint = & $get "PICACHO_ARTIFACT_SIGNING_ENDPOINT"
            $account = & $get "PICACHO_ARTIFACT_SIGNING_ACCOUNT"
            $profileName = & $get "PICACHO_ARTIFACT_SIGNING_PROFILE"
            if (-not $endpoint -or -not $account -or -not $profileName) {
                throw "Artifact Signing needs PICACHO_ARTIFACT_SIGNING_ENDPOINT, _ACCOUNT and _PROFILE"
            }
            $config.Endpoint = Test-PicachoArtifactSigningEndpoint $endpoint
            $config.Account = Test-PicachoAzureName -Value $account -Name "PICACHO_ARTIFACT_SIGNING_ACCOUNT" -Min 3 -Max 24
            $config.Profile = Test-PicachoAzureName -Value $profileName -Name "PICACHO_ARTIFACT_SIGNING_PROFILE" -Min 5 -Max 100
            $config.ExcludeCredentials = @()
            $credential = & $get "PICACHO_ARTIFACT_SIGNING_CREDENTIAL"
            if ($credential) {
                $known = $script:AzureCredentials | Where-Object { $_ -ieq $credential }
                if (-not $known) {
                    throw "PICACHO_ARTIFACT_SIGNING_CREDENTIAL must be one of $($script:AzureCredentials -join ', ')"
                }
                $config.ExcludeCredentials = @($script:AzureCredentials | Where-Object { $_ -ine $credential })
            }
        }
        "certificate-store" {
            $config.TimestampUrl = Test-PicachoTimestampUrl $(if ($timestamp) { $timestamp } else { $script:DefaultTimestamp })
            $config.CertificateSha1 = ConvertTo-PicachoThumbprint (& $get "PICACHO_SIGNTOOL_SHA1") "PICACHO_SIGNTOOL_SHA1"
            $store = & $get "PICACHO_SIGNTOOL_STORE"
            if (-not $store) { $store = "My" }
            if ($store -notmatch '^[A-Za-z0-9_]{1,64}$') {
                throw "PICACHO_SIGNTOOL_STORE must be a store's name, such as My"
            }
            $config.Store = $store
        }
        "pfx" {
            $config.TimestampUrl = Test-PicachoTimestampUrl $(if ($timestamp) { $timestamp } else { $script:DefaultTimestamp })
            $pfx = & $get "PICACHO_SIGNTOOL_CERT"
            if (-not $pfx) { throw "Signing with a .pfx needs PICACHO_SIGNTOOL_CERT" }
            if (-not (Test-Path -LiteralPath $pfx -PathType Leaf)) {
                throw "PICACHO_SIGNTOOL_CERT isn't a file: $pfx"
            }
            $config.Pfx = (Resolve-Path -LiteralPath $pfx).Path
            # Not trimmed: a password may begin or end with spaces.
            $config.PfxPassword = $(if ($null -ne $Environment) {
                    if ($Environment.ContainsKey("PICACHO_SIGNTOOL_PASSWORD")) { [string]$Environment["PICACHO_SIGNTOOL_PASSWORD"] } else { "" }
                } else {
                    [string][Environment]::GetEnvironmentVariable("PICACHO_SIGNTOOL_PASSWORD", "Process")
                })
        }
    }
    return [pscustomobject]$config
}

# The metadata the Artifact Signing dlib reads (/dmdf), as an object for
# ConvertTo-Json: nothing secret, as the dlib signs in with Azure.Identity.
function New-PicachoArtifactSigningMetadata {
    param([Parameter(Mandatory)]$Config, [string]$CorrelationId = "")
    $metadata = [ordered]@{
        Endpoint = $Config.Endpoint
        CodeSigningAccountName = $Config.Account
        CertificateProfileName = $Config.Profile
    }
    if ($CorrelationId) {
        if ($CorrelationId -notmatch '^[A-Za-z0-9._:/-]{1,128}$') { throw "Unexpected correlation id: $CorrelationId" }
        $metadata.CorrelationId = $CorrelationId
    }
    if (@($Config.ExcludeCredentials).Count -gt 0) {
        $metadata.ExcludeCredentials = @($Config.ExcludeCredentials)
    }
    return $metadata
}

# signtool's arguments for one signing of the files given. The dlib's
# metadata file (Artifact Signing) is passed in; a .pfx's password is the
# one secret here, and is never printed (see Format-PicachoSignToolArgs).
function Get-PicachoSignToolArgs {
    param(
        [Parameter(Mandatory)]$Config,
        [Parameter(Mandatory)][string[]]$Files,
        [string]$Dlib = "",
        [string]$Metadata = ""
    )
    $arguments = @("sign", "/fd", "SHA256", "/td", "SHA256", "/tr", $Config.TimestampUrl,
        "/d", "Picacho", "/du", "https://github.com/pinaltech/Picacho")
    switch ($Config.Method) {
        "artifact-signing" {
            if (-not $Dlib -or -not $Metadata) { throw "Artifact Signing needs the dlib and its metadata" }
            $arguments += @("/dlib", $Dlib, "/dmdf", $Metadata)
        }
        "certificate-store" {
            $arguments += @("/s", $Config.Store, "/sha1", $Config.CertificateSha1)
        }
        "pfx" {
            $arguments += @("/f", $Config.Pfx)
            if ($Config.PfxPassword) { $arguments += @("/p", $Config.PfxPassword) }
        }
        default { throw "Unknown signing method $($Config.Method)" }
    }
    return @($arguments + $Files)
}

# The arguments as they can be shown: a password after /p is replaced.
function Format-PicachoSignToolArgs([string[]]$Arguments) {
    $shown = New-Object System.Collections.Generic.List[string]
    for ($i = 0; $i -lt $Arguments.Count; $i++) {
        $shown.Add($Arguments[$i])
        if ($Arguments[$i] -ieq "/p" -and $i + 1 -lt $Arguments.Count) {
            $shown.Add("********")
            $i++
        }
    }
    return ($shown | ForEach-Object { if ($_ -match '\s') { "`"$_`"" } else { $_ } }) -join " "
}

# What's wrong with a file's signature, as PowerShell's
# Get-AuthenticodeSignature reports it (or an object shaped like it): none
# when it is valid, chains to a trusted root, is timestamped, and its signer
# is the one expected.
function Get-PicachoSignatureProblems {
    param(
        [Parameter(Mandatory)]$Signature,
        [string]$Subject = "",
        [string]$Thumbprint = ""
    )
    $problems = New-Object System.Collections.Generic.List[string]
    if ($null -eq $Signature) { $problems.Add("no signature was read"); return , $problems.ToArray() }
    if ([string]$Signature.Status -ne "Valid") {
        $problems.Add("its signature isn't valid ($($Signature.Status): $($Signature.StatusMessage))")
    }
    $signer = $Signature.SignerCertificate
    if ($null -eq $signer) {
        $problems.Add("it has no signer certificate")
    } else {
        if ($Subject) {
            $actual = [string]$signer.Subject
            $normalized = $actual
            try { $normalized = ConvertTo-PicachoDistinguishedName $actual } catch { $normalized = $actual }
            $expected = $Subject
            try { $expected = ConvertTo-PicachoDistinguishedName $Subject } catch { $expected = $Subject }
            if ($normalized -cne $expected) {
                $problems.Add("it is signed by `"$actual`", not `"$Subject`"")
            }
        }
        if ($Thumbprint -and ([string]$signer.Thumbprint).ToUpperInvariant() -ne $Thumbprint) {
            $problems.Add("its signer's thumbprint is $($signer.Thumbprint), not $Thumbprint")
        }
    }
    if ($null -eq $Signature.TimeStamperCertificate) {
        $problems.Add("it isn't timestamped, so it would stop verifying when the certificate expires")
    }
    return , $problems.ToArray()
}

# Throws unless every file is signed as Get-PicachoSignatureProblems wants.
function Assert-PicachoSigned {
    param([Parameter(Mandatory)][string[]]$Files, [string]$Subject = "", [string]$Thumbprint = "")
    $failures = @()
    foreach ($file in $Files) {
        $signature = Get-AuthenticodeSignature -LiteralPath $file
        $problems = Get-PicachoSignatureProblems -Signature $signature -Subject $Subject -Thumbprint $Thumbprint
        if ($problems.Count -gt 0) {
            $failures += "${file}: $($problems -join '; ')"
        } else {
            Write-Host "Verified ${file}: signed by $($signature.SignerCertificate.Subject), timestamped by $($signature.TimeStamperCertificate.Subject)"
        }
    }
    if ($failures.Count -gt 0) { throw "Signature check failed:`n$($failures -join "`n")" }
}

# The newest x64 signtool.exe of the installed Windows SDKs, at least
# $Minimum, or PICACHO_SIGNTOOL's.
function Find-PicachoSignTool {
    param([string]$Override = "", [version]$Minimum = [version]"10.0.0.0")
    if ($Override) {
        if (-not (Test-Path -LiteralPath $Override -PathType Leaf)) { throw "PICACHO_SIGNTOOL isn't a file: $Override" }
        return (Resolve-Path -LiteralPath $Override).Path
    }
    $kits = Join-Path ${env:ProgramFiles(x86)} "Windows Kits\10\bin"
    $found = Get-ChildItem -LiteralPath $kits -Directory -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -match '^\d+\.\d+\.\d+\.\d+$' -and [version]$_.Name -ge $Minimum } |
        Sort-Object { [version]$_.Name } -Descending |
        ForEach-Object { Join-Path $_.FullName "x64\signtool.exe" } |
        Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } |
        Select-Object -First 1
    if (-not $found) {
        throw "signtool.exe (x64, Windows SDK $Minimum or later) wasn't found: install the Windows SDK or set PICACHO_SIGNTOOL"
    }
    return $found
}

# The Artifact Signing dlib, downloaded once into $CacheDir, its package
# checked against the pinned SHA-256 and the dlib against Microsoft's
# Authenticode signature (again on every use, as the cache could change).
function Get-PicachoArtifactSigningDlib {
    param([Parameter(Mandatory)][string]$CacheDir)
    $id = $script:ArtifactSigningPackage.ToLowerInvariant()
    $version = $script:ArtifactSigningVersion
    $dir = Join-Path $CacheDir "$id.$version"
    $dlib = Join-Path $dir "bin\x64\Azure.CodeSigning.Dlib.dll"
    if (-not (Test-Path -LiteralPath $dlib -PathType Leaf)) {
        New-Item -ItemType Directory -Force $CacheDir | Out-Null
        $staging = Join-Path $CacheDir ("download-" + [Guid]::NewGuid().ToString("N"))
        New-Item -ItemType Directory $staging | Out-Null
        try {
            $nupkg = Join-Path $staging "package.zip"
            $url = "https://api.nuget.org/v3-flatcontainer/$id/$version/$id.$version.nupkg"
            $previous = [Net.ServicePointManager]::SecurityProtocol
            try {
                # Windows PowerShell 5.1 may default to TLS 1.0; nuget.org wants 1.2.
                [Net.ServicePointManager]::SecurityProtocol = $previous -bor [Net.SecurityProtocolType]::Tls12
                Invoke-WebRequest -UseBasicParsing -MaximumRedirection 2 -TimeoutSec 300 -OutFile $nupkg -Uri $url
            } finally {
                [Net.ServicePointManager]::SecurityProtocol = $previous
            }
            $hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $nupkg).Hash
            if ($hash -ne $script:ArtifactSigningSha256) {
                throw "$($script:ArtifactSigningPackage) $version doesn't match its known SHA-256 ($hash)"
            }
            $unpacked = Join-Path $staging "package"
            Expand-Archive -LiteralPath $nupkg -DestinationPath $unpacked
            if (Test-Path -LiteralPath $dir) { Remove-Item -Recurse -Force -LiteralPath $dir }
            Move-Item -LiteralPath $unpacked -Destination $dir
        } finally {
            Remove-Item -Recurse -Force -LiteralPath $staging -ErrorAction SilentlyContinue
        }
        if (-not (Test-Path -LiteralPath $dlib -PathType Leaf)) {
            throw "Azure.CodeSigning.Dlib.dll wasn't found in $($script:ArtifactSigningPackage) $version"
        }
    }
    $signature = Get-AuthenticodeSignature -LiteralPath $dlib
    $problems = Get-PicachoSignatureProblems -Signature $signature
    $signer = ""
    if ($null -ne $signature.SignerCertificate) { $signer = [string]$signature.SignerCertificate.Subject }
    if ($problems.Count -gt 0 -or $signer -notmatch '(^|,\s*)O=Microsoft Corporation(,|$)') {
        throw "The Artifact Signing dlib in $dir isn't signed by Microsoft ($signer): $($problems -join '; ')"
    }
    return $dlib
}

# Runs signtool, trying again after a pause when it fails: timestamp
# servers and the signing service fail now and then.
function Invoke-PicachoSignTool {
    param([Parameter(Mandatory)][string]$SignTool, [Parameter(Mandatory)][string[]]$Arguments, [int]$Attempts = 3)
    $shown = Format-PicachoSignToolArgs $Arguments
    for ($attempt = 1; $attempt -le $Attempts; $attempt++) {
        Write-Host "signtool $shown"
        & $SignTool @Arguments
        if ($LASTEXITCODE -eq 0) { return }
        if ($attempt -lt $Attempts) {
            $wait = $script:RetryDelaySeconds * $attempt
            Write-Warning "signtool failed (exit $LASTEXITCODE), trying again in $wait seconds"
            Start-Sleep -Seconds $wait
        }
    }
    throw "signtool failed (exit $LASTEXITCODE) for $($Arguments[-1])"
}

# Signs the files as the configuration says, then checks each signature.
function Invoke-PicachoSign {
    param(
        [Parameter(Mandatory)]$Config,
        [Parameter(Mandatory)][string[]]$Files,
        [Parameter(Mandatory)][string]$CacheDir
    )
    $paths = @($Files | ForEach-Object {
            if (-not (Test-Path -LiteralPath $_ -PathType Leaf)) { throw "Nothing to sign at $_" }
            (Resolve-Path -LiteralPath $_).Path
        })
    $minimum = [version]"10.0.0.0"
    if ($Config.Method -eq "artifact-signing") { $minimum = $script:ArtifactSigningMinSdk }
    $signtool = Find-PicachoSignTool -Override $Config.SignTool -Minimum $minimum

    $metadataFile = $null
    try {
        $dlib = ""
        if ($Config.Method -eq "artifact-signing") {
            $dlib = Get-PicachoArtifactSigningDlib -CacheDir $CacheDir
            $correlation = ""
            if ($env:GITHUB_RUN_ID) { $correlation = "github-$($env:GITHUB_RUN_ID)-$($env:GITHUB_RUN_ATTEMPT)" }
            $metadata = New-PicachoArtifactSigningMetadata -Config $Config -CorrelationId $correlation
            $metadataFile = Join-Path ([IO.Path]::GetTempPath()) ("picacho-signing-" + [Guid]::NewGuid().ToString("N") + ".json")
            # UTF-8 without a byte order mark, which the dlib's reader expects.
            [IO.File]::WriteAllText($metadataFile, ($metadata | ConvertTo-Json -Depth 4), (New-Object Text.UTF8Encoding($false)))
        }
        $arguments = Get-PicachoSignToolArgs -Config $Config -Files $paths -Dlib $dlib -Metadata $metadataFile
        Invoke-PicachoSignTool -SignTool $signtool -Arguments $arguments
    } finally {
        if ($metadataFile) { Remove-Item -Force -LiteralPath $metadataFile -ErrorAction SilentlyContinue }
    }
    Assert-PicachoSigned -Files $paths -Subject $Config.Subject -Thumbprint $Config.Thumbprint
}

Export-ModuleMember -Function Get-PicachoSigningConfig, New-PicachoArtifactSigningMetadata,
    Get-PicachoSignToolArgs, Format-PicachoSignToolArgs, Get-PicachoSignatureProblems,
    Assert-PicachoSigned, Find-PicachoSignTool, Get-PicachoArtifactSigningDlib,
    Invoke-PicachoSign, Test-PicachoTimestampUrl, Test-PicachoArtifactSigningEndpoint
