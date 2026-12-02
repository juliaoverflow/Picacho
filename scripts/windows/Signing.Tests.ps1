# Tests for scripts\windows\Signing.psm1, without Pester:
#
#   pwsh -NoProfile -File scripts/windows/Signing.Tests.ps1
#
# The configuration, signtool's arguments and the signature checks run on
# any system; on Windows, a Microsoft-signed signtool.exe is also checked
# for real. Nothing is signed and nothing is downloaded.
$ErrorActionPreference = "Stop"
Set-StrictMode -Version 3.0
Import-Module (Join-Path $PSScriptRoot "Signing.psm1") -Force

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
    if ($Expected -is [array] -or $Actual -is [array]) {
        $e = @($Expected) -join "|"
        $a = @($Actual) -join "|"
        if ($e -cne $a) { throw "$What`: expected [$e], got [$a]" }
    } elseif ($Expected -cne $Actual) {
        throw "$What`: expected <$Expected>, got <$Actual>"
    }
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

$artifact = @{
    PICACHO_ARTIFACT_SIGNING_ENDPOINT = "https://eus.codesigning.azure.net/"
    PICACHO_ARTIFACT_SIGNING_ACCOUNT = "pinaltech"
    PICACHO_ARTIFACT_SIGNING_PROFILE = "picacho-public"
    PICACHO_SIGN_SUBJECT = "CN=Pinal Tech, O=Pinal Tech, L=City, S=State, C=US"
}
function With([hashtable]$Base, [hashtable]$Changes) {
    $copy = $Base.Clone()
    foreach ($key in $Changes.Keys) {
        if ($null -eq $Changes[$key]) { $copy.Remove($key) } else { $copy[$key] = $Changes[$key] }
    }
    return $copy
}

function New-Signature($Status = "Valid", $Subject = "CN=Pinal Tech, O=Pinal Tech, C=US", $Thumbprint = ("A" * 40), [bool]$Timestamped = $true, [bool]$Signer = $true) {
    $cert = $null
    if ($Signer) { $cert = [pscustomobject]@{ Subject = $Subject; Thumbprint = $Thumbprint } }
    $stamp = $null
    if ($Timestamped) { $stamp = [pscustomobject]@{ Subject = "CN=Timestamp" } }
    return [pscustomobject]@{ Status = $Status; StatusMessage = "msg"; SignerCertificate = $cert; TimeStamperCertificate = $stamp }
}
# --- Choosing how to sign ---------------------------------------------------

Test "nothing set is unsigned" {
    Assert-Equal $null (Get-PicachoSigningConfig -Environment @{})
}
Test "nothing set but signing required fails" {
    Assert-Throws { Get-PicachoSigningConfig -Environment @{ PICACHO_REQUIRE_SIGNING = "1" } } "no way to sign"
}
Test "none overrides the variables set" {
    Assert-Equal $null (Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_SIGN_METHOD = "none" }))
}
Test "none with signing required fails" {
    Assert-Throws { Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_SIGN_METHOD = "NONE"; PICACHO_REQUIRE_SIGNING = "true" }) } "no way to sign"
}
Test "an unknown method fails" {
    Assert-Throws { Get-PicachoSigningConfig -Environment @{ PICACHO_SIGN_METHOD = "gpg" } } "must be one of"
}
Test "the endpoint chooses Artifact Signing" {
    $config = Get-PicachoSigningConfig -Environment $artifact
    Assert-Equal "artifact-signing" $config.Method
    Assert-Equal "https://eus.codesigning.azure.net" $config.Endpoint "endpoint"
    Assert-Equal "pinaltech" $config.Account
    Assert-Equal "picacho-public" $config.Profile
    Assert-Equal "http://timestamp.acs.microsoft.com" $config.TimestampUrl
    Assert-Equal 0 @($config.ExcludeCredentials).Count "excluded credentials"
    Assert-Equal $false $config.Required
}
Test "a subject is normalized as .NET writes it" {
    $config = Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_SIGN_SUBJECT = "CN=Pinal Tech,O=Pinal Tech,C=US" })
    Assert-Equal "CN=Pinal Tech, O=Pinal Tech, C=US" $config.Subject
}
Test "a subject that isn't a distinguished name fails" {
    Assert-Throws { Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_SIGN_SUBJECT = "Pinal Tech" }) } "distinguished name"
}
Test "an expected subject is normalized when checking too" {
    Assert-Equal 0 (Get-PicachoSignatureProblems -Signature (New-Signature) -Subject "CN=Pinal Tech,O=Pinal Tech,C=US").Count
}
Test "a thumbprint chooses the certificate store" {
    $config = Get-PicachoSigningConfig -Environment @{ PICACHO_SIGNTOOL_SHA1 = "ab:cd ef01 2345 6789 abcd ef01 2345 6789 abcd ef01" }
    Assert-Equal "certificate-store" $config.Method
    Assert-Equal "ABCDEF0123456789ABCDEF0123456789ABCDEF01" $config.CertificateSha1
    Assert-Equal "My" $config.Store
    Assert-Equal "http://timestamp.digicert.com/" $config.TimestampUrl
}
Test "the endpoint wins over a thumbprint and a pfx" {
    $config = Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_SIGNTOOL_SHA1 = ("a" * 40); PICACHO_SIGNTOOL_CERT = "x.pfx" })
    Assert-Equal "artifact-signing" $config.Method
}
Test "a pfx is read with its password untrimmed" {
    $pfx = [IO.Path]::GetTempFileName()
    try {
        $config = Get-PicachoSigningConfig -Environment @{ PICACHO_SIGNTOOL_CERT = $pfx; PICACHO_SIGNTOOL_PASSWORD = " secret " }
        Assert-Equal "pfx" $config.Method
        Assert-Equal (Resolve-Path -LiteralPath $pfx).Path $config.Pfx
        Assert-Equal " secret " $config.PfxPassword "password"
    } finally { Remove-Item -Force $pfx }
}
Test "a missing pfx fails" {
    Assert-Throws { Get-PicachoSigningConfig -Environment @{ PICACHO_SIGNTOOL_CERT = (Join-Path ([IO.Path]::GetTempPath()) "no-such-picacho.pfx") } } "isn't a file"
}

# --- Requiring an expected signer -------------------------------------------

Test "required signing needs the expected signer" {
    Assert-Throws { Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_SIGN_SUBJECT = $null; PICACHO_REQUIRE_SIGNING = "1" }) } "expected signer"
}
Test "required signing with a subject" {
    $config = Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_REQUIRE_SIGNING = "1" })
    Assert-Equal $true $config.Required
}
Test "Artifact Signing can't be pinned by thumbprint" {
    Assert-Throws { Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_SIGN_SHA1 = ("b" * 40) }) } "change every few days"
}
Test "a store certificate can be pinned by thumbprint" {
    $config = Get-PicachoSigningConfig -Environment @{ PICACHO_SIGNTOOL_SHA1 = ("c" * 40); PICACHO_SIGN_SHA1 = ("D" * 40); PICACHO_REQUIRE_SIGNING = "yes" }
    Assert-Equal ("D" * 40) $config.Thumbprint
}
Test "a malformed thumbprint fails" {
    Assert-Throws { Get-PicachoSigningConfig -Environment @{ PICACHO_SIGNTOOL_SHA1 = "1234" } } "40 hex digits"
    Assert-Throws { Get-PicachoSigningConfig -Environment @{ PICACHO_SIGNTOOL_SHA1 = ("g" * 40) } } "40 hex digits"
}
Test "a store with a path in its name fails" {
    Assert-Throws { Get-PicachoSigningConfig -Environment @{ PICACHO_SIGNTOOL_SHA1 = ("c" * 40); PICACHO_SIGNTOOL_STORE = "..\My" } } "store's name"
}

# --- Artifact Signing's settings --------------------------------------------

foreach ($bad in @(
        "http://eus.codesigning.azure.net",
        "https://eus.codesigning.azure.net.evil.example",
        "https://evil.example/eus.codesigning.azure.net",
        "https://eus.codesigning.azure.net/path",
        "https://eus.codesigning.azure.net:8443",
        "https://user:pass@eus.codesigning.azure.net",
        "https://eus.codesigning.azure.net/?x=1",
        "https://codesigning.azure.net",
        "eus.codesigning.azure.net")) {
    Test "endpoint $bad is refused" {
        Assert-Throws { Test-PicachoArtifactSigningEndpoint $bad } "ENDPOINT"
    }.GetNewClosure()
}
Test "an endpoint's host is lower-cased" {
    Assert-Equal "https://wus2.codesigning.azure.net" (Test-PicachoArtifactSigningEndpoint "https://WUS2.CodeSigning.Azure.NET")
}
foreach ($bad in @("ab", "1account", "has space", "a--b", "trailing-", ("a" * 25), 'quo"te')) {
    Test "account $bad is refused" {
        Assert-Throws { Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_ARTIFACT_SIGNING_ACCOUNT = $bad }) } "ACCOUNT"
    }.GetNewClosure()
}
Test "a short profile is refused" {
    Assert-Throws { Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_ARTIFACT_SIGNING_PROFILE = "abcd" }) } "PROFILE"
}
Test "a missing account is refused" {
    Assert-Throws { Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_ARTIFACT_SIGNING_ACCOUNT = $null }) } "needs"
}
Test "Artifact Signing keeps its own timestamp server" {
    Assert-Throws { Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_TIMESTAMP_URL = "http://timestamp.digicert.com" }) } "leave PICACHO_TIMESTAMP_URL unset"
    $config = Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_TIMESTAMP_URL = "http://timestamp.acs.microsoft.com/" })
    Assert-Equal "http://timestamp.acs.microsoft.com" $config.TimestampUrl
}
Test "one credential excludes the others" {
    $config = Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_ARTIFACT_SIGNING_CREDENTIAL = "azureclicredential" })
    Assert-Equal 9 @($config.ExcludeCredentials).Count "excluded"
    if (@($config.ExcludeCredentials) -contains "AzureCliCredential") { throw "the chosen credential was excluded" }
    if (@($config.ExcludeCredentials) -notcontains "ManagedIdentityCredential") { throw "managed identity wasn't excluded" }
}
Test "an unknown credential is refused" {
    Assert-Throws { Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_ARTIFACT_SIGNING_CREDENTIAL = "Password" }) } "must be one of"
}
Test "the metadata names the account and leaves out what isn't set" {
    $config = Get-PicachoSigningConfig -Environment $artifact
    $json = New-PicachoArtifactSigningMetadata -Config $config | ConvertTo-Json -Depth 4 | ConvertFrom-Json
    Assert-Equal "https://eus.codesigning.azure.net" $json.Endpoint
    Assert-Equal "pinaltech" $json.CodeSigningAccountName
    Assert-Equal "picacho-public" $json.CertificateProfileName
    Assert-Equal "CertificateProfileName|CodeSigningAccountName|Endpoint" (($json.PSObject.Properties.Name | Sort-Object) -join "|") "keys"
}
Test "the metadata lists excluded credentials and the correlation id" {
    $config = Get-PicachoSigningConfig -Environment (With $artifact @{ PICACHO_ARTIFACT_SIGNING_CREDENTIAL = "AzureCliCredential" })
    $json = New-PicachoArtifactSigningMetadata -Config $config -CorrelationId "github-123-1" | ConvertTo-Json -Depth 4 | ConvertFrom-Json
    Assert-Equal "github-123-1" $json.CorrelationId
    Assert-Equal 9 @($json.ExcludeCredentials).Count
    Assert-Throws { New-PicachoArtifactSigningMetadata -Config $config -CorrelationId "a b" } "correlation"
}

# --- Timestamp servers ------------------------------------------------------

foreach ($bad in @("ftp://timestamp.example", "timestamp.example", "http://user:pw@timestamp.example", "file:///c:/x", "http://timestamp.example/a b")) {
    Test "timestamp URL $bad is refused" {
        Assert-Throws { Test-PicachoTimestampUrl $bad } "PICACHO_TIMESTAMP_URL"
    }.GetNewClosure()
}
Test "https and http timestamp servers are taken" {
    Assert-Equal "https://ts.example/rfc3161" (Test-PicachoTimestampUrl "https://ts.example/rfc3161")
    Assert-Equal "http://timestamp.sectigo.com/" (Test-PicachoTimestampUrl "http://timestamp.sectigo.com")
}

# --- signtool's arguments ---------------------------------------------------

Test "Artifact Signing's arguments" {
    $config = Get-PicachoSigningConfig -Environment $artifact
    $arguments = Get-PicachoSignToolArgs -Config $config -Files @("a.exe", "b.msi") -Dlib "C:\d\Azure.CodeSigning.Dlib.dll" -Metadata "C:\t\m.json"
    Assert-Equal @("sign", "/fd", "SHA256", "/td", "SHA256", "/tr", "http://timestamp.acs.microsoft.com",
        "/d", "Picacho", "/du", "https://github.com/pinaltech/Picacho",
        "/dlib", "C:\d\Azure.CodeSigning.Dlib.dll", "/dmdf", "C:\t\m.json", "a.exe", "b.msi") $arguments "arguments"
    Assert-Throws { Get-PicachoSignToolArgs -Config $config -Files @("a.exe") } "dlib"
}
Test "a store certificate's arguments" {
    $config = Get-PicachoSigningConfig -Environment @{ PICACHO_SIGNTOOL_SHA1 = ("e" * 40); PICACHO_TIMESTAMP_URL = "http://timestamp.sectigo.com" }
    $arguments = Get-PicachoSignToolArgs -Config $config -Files @("a.exe")
    Assert-Equal @("sign", "/fd", "SHA256", "/td", "SHA256", "/tr", "http://timestamp.sectigo.com/",
        "/d", "Picacho", "/du", "https://github.com/pinaltech/Picacho",
        "/s", "My", "/sha1", ("E" * 40), "a.exe") $arguments "arguments"
}
Test "a pfx's password is passed and never shown" {
    $pfx = [IO.Path]::GetTempFileName()
    try {
        $config = Get-PicachoSigningConfig -Environment @{ PICACHO_SIGNTOOL_CERT = $pfx; PICACHO_SIGNTOOL_PASSWORD = "hunter 2" }
        $arguments = Get-PicachoSignToolArgs -Config $config -Files @("C:\out dir\a.exe")
        $i = [array]::IndexOf($arguments, "/p")
        Assert-Equal "hunter 2" $arguments[$i + 1] "password argument"
        $shown = Format-PicachoSignToolArgs $arguments
        if ($shown -match "hunter") { throw "the password was shown: $shown" }
        if ($shown -notmatch '/p \*{8}') { throw "the password's place isn't marked: $shown" }
        if ($shown -notmatch '"C:\\out dir\\a.exe"') { throw "a path with a space isn't quoted: $shown" }
        $config.PfxPassword = ""
        $arguments = Get-PicachoSignToolArgs -Config $config -Files @("a.exe")
        if ($arguments -contains "/p") { throw "an empty password was passed" }
    } finally { Remove-Item -Force $pfx }
}

# --- Checking signatures ----------------------------------------------------

Test "a valid, timestamped signature by the expected signer passes" {
    Assert-Equal 0 (Get-PicachoSignatureProblems -Signature (New-Signature) -Subject "CN=Pinal Tech, O=Pinal Tech, C=US" -Thumbprint ("A" * 40)).Count
}
Test "a signer's subject is compared as a distinguished name" {
    Assert-Equal 0 (Get-PicachoSignatureProblems -Signature (New-Signature -Subject "CN=Pinal Tech,O=Pinal Tech,C=US") -Subject "CN=Pinal Tech, O=Pinal Tech, C=US").Count
}
Test "another signer fails" {
    $problems = Get-PicachoSignatureProblems -Signature (New-Signature -Subject "CN=Pinal Tech Evil, O=Pinal Tech, C=US") -Subject "CN=Pinal Tech, O=Pinal Tech, C=US"
    Assert-Equal 1 $problems.Count
    if ($problems[0] -notmatch "not") { throw $problems[0] }
}
Test "a subject differing only in case fails" {
    Assert-Equal 1 (Get-PicachoSignatureProblems -Signature (New-Signature -Subject "CN=pinal tech, O=Pinal Tech, C=US") -Subject "CN=Pinal Tech, O=Pinal Tech, C=US").Count
}
Test "another thumbprint fails" {
    Assert-Equal 1 (Get-PicachoSignatureProblems -Signature (New-Signature) -Thumbprint ("B" * 40)).Count
}
Test "an invalid signature fails" {
    foreach ($status in @("NotSigned", "HashMismatch", "UnknownError", "NotTrusted")) {
        $problems = Get-PicachoSignatureProblems -Signature (New-Signature -Status $status)
        Assert-Equal 1 $problems.Count $status
    }
}
Test "an untimestamped signature fails" {
    $problems = Get-PicachoSignatureProblems -Signature (New-Signature -Timestamped $false)
    Assert-Equal 1 $problems.Count
    if ($problems[0] -notmatch "timestamped") { throw $problems[0] }
}
Test "an unsigned file has every problem" {
    $problems = Get-PicachoSignatureProblems -Signature (New-Signature -Status "NotSigned" -Signer $false -Timestamped $false) -Subject "CN=Pinal Tech"
    Assert-Equal 3 $problems.Count
}

# --- Signing, with a stand-in signtool --------------------------------------

# Get-AuthenticodeSignature is replaced (a function is found before a
# cmdlet) and signtool is a script that records what it was asked.
$work = Join-Path ([IO.Path]::GetTempPath()) ("picacho-signing-tests-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory $work | Out-Null
& (Get-Module Signing) { $script:RetryDelaySeconds = 0 }
$fakeSignTool = Join-Path $work "signtool.ps1"
Set-Content -LiteralPath $fakeSignTool -Value @'
$log = Join-Path $PSScriptRoot "calls.txt"
Add-Content -LiteralPath $log -Value ($args -join "`t")
$failures = Join-Path $PSScriptRoot "fail-times.txt"
if (Test-Path -LiteralPath $failures) {
    $left = [int](Get-Content -LiteralPath $failures)
    if ($left -gt 0) { Set-Content -LiteralPath $failures -Value ($left - 1); exit 1 }
}
exit 0
'@
$script:signatureFor = @{}
function global:Get-AuthenticodeSignature {
    param([string]$LiteralPath)
    $script:signatureFor[[IO.Path]::GetFileName($LiteralPath)]
}
$exe = Join-Path $work "picacho.exe"
$msi = Join-Path $work "Picacho 1.0.0.msi"
$pfx = Join-Path $work "test.pfx"
foreach ($f in @($exe, $msi, $pfx)) { Set-Content -LiteralPath $f -Value "x" }
$pfxEnvironment = @{
    PICACHO_SIGNTOOL_CERT = $pfx; PICACHO_SIGNTOOL_PASSWORD = "pw"; PICACHO_SIGNTOOL = $fakeSignTool
    PICACHO_SIGN_SUBJECT = "CN=Pinal Tech, O=Pinal Tech, C=US"; PICACHO_REQUIRE_SIGNING = "1"
}
function Reset-Fake([int]$FailTimes = 0) {
    Remove-Item -LiteralPath (Join-Path $work "calls.txt") -ErrorAction SilentlyContinue
    Set-Content -LiteralPath (Join-Path $work "fail-times.txt") -Value $FailTimes
    $script:signatureFor["picacho.exe"] = New-Signature -Subject "CN=Pinal Tech, O=Pinal Tech, C=US"
    $script:signatureFor["Picacho 1.0.0.msi"] = New-Signature -Subject "CN=Pinal Tech, O=Pinal Tech, C=US"
}
function Get-Calls {
    $calls = New-Object System.Collections.Generic.List[object]
    foreach ($line in Get-Content -LiteralPath (Join-Path $work "calls.txt")) { $calls.Add([string[]]($line -split "`t")) }
    return , $calls.ToArray()
}
try {
    Test "both files are signed in one call and checked" {
        Reset-Fake
        $config = Get-PicachoSigningConfig -Environment $pfxEnvironment
        Invoke-PicachoSign -Config $config -Files @($exe, $msi) -CacheDir (Join-Path $work "cache") 6>$null
        $calls = Get-Calls
        Assert-Equal 1 $calls.Count "calls"
        $call = $calls[0]
        Assert-Equal "sign" $call[0]
        Assert-Equal "pw" $call[[array]::IndexOf($call, "/p") + 1] "password"
        Assert-Equal @($exe, $msi) @($call[-2], $call[-1]) "files"
    }
    Test "signtool is tried again after failing" {
        Reset-Fake -FailTimes 2
        $config = Get-PicachoSigningConfig -Environment $pfxEnvironment
        Invoke-PicachoSign -Config $config -Files @($exe) -CacheDir (Join-Path $work "cache") 6>$null 3>$null
        Assert-Equal 3 (Get-Calls).Count "calls"
    }
    Test "signtool failing three times fails" {
        Reset-Fake -FailTimes 3
        $config = Get-PicachoSigningConfig -Environment $pfxEnvironment
        Assert-Throws { Invoke-PicachoSign -Config $config -Files @($exe) -CacheDir (Join-Path $work "cache") 6>$null 3>$null } "signtool failed"
    }
    Test "a file signed by someone else after signing fails" {
        Reset-Fake
        $script:signatureFor["Picacho 1.0.0.msi"] = New-Signature -Subject "CN=Someone Else"
        $config = Get-PicachoSigningConfig -Environment $pfxEnvironment
        Assert-Throws { Invoke-PicachoSign -Config $config -Files @($exe, $msi) -CacheDir (Join-Path $work "cache") 6>$null } "Someone Else"
    }
    Test "a file left unsigned fails" {
        Reset-Fake
        $script:signatureFor["picacho.exe"] = New-Signature -Status "NotSigned" -Signer $false -Timestamped $false
        $config = Get-PicachoSigningConfig -Environment $pfxEnvironment
        Assert-Throws { Invoke-PicachoSign -Config $config -Files @($exe) -CacheDir (Join-Path $work "cache") 6>$null } "isn't valid"
    }
    Test "a missing file fails before signtool runs" {
        Reset-Fake
        $config = Get-PicachoSigningConfig -Environment $pfxEnvironment
        Assert-Throws { Invoke-PicachoSign -Config $config -Files @((Join-Path $work "none.exe")) -CacheDir (Join-Path $work "cache") } "Nothing to sign"
        if (Test-Path -LiteralPath (Join-Path $work "calls.txt")) { throw "signtool ran" }
    }
    Test "a missing signtool fails" {
        $config = Get-PicachoSigningConfig -Environment (With $pfxEnvironment @{ PICACHO_SIGNTOOL = (Join-Path $work "none.exe") })
        Assert-Throws { Invoke-PicachoSign -Config $config -Files @($exe) -CacheDir (Join-Path $work "cache") } "PICACHO_SIGNTOOL isn't a file"
    }
} finally {
    Remove-Item -LiteralPath Function:\Get-AuthenticodeSignature
    Remove-Item -Recurse -Force -LiteralPath $work -ErrorAction SilentlyContinue
}

# --- On Windows: a real signature -------------------------------------------

if ($IsWindows -or $PSVersionTable.PSEdition -eq "Desktop") {
    $signtool = $null
    try { $signtool = Find-PicachoSignTool } catch { Write-Host "skipped: no Windows SDK signtool.exe to check" }
    if ($signtool) {
        Test "Microsoft's signtool.exe verifies as Microsoft's" {
            $signature = Get-AuthenticodeSignature -LiteralPath $signtool
            Assert-Equal 0 (Get-PicachoSignatureProblems -Signature $signature -Subject $signature.SignerCertificate.SubjectName.Name).Count
            Assert-PicachoSigned -Files @($signtool) -Subject $signature.SignerCertificate.SubjectName.Name
        }
        Test "Microsoft's signtool.exe isn't Pinal Tech's" {
            Assert-Throws { Assert-PicachoSigned -Files @($signtool) -Subject "CN=Pinal Tech, O=Pinal Tech, C=US" } "not"
        }
        Test "an unsigned copy fails" {
            $copy = Join-Path ([IO.Path]::GetTempPath()) ("picacho-unsigned-" + [Guid]::NewGuid().ToString("N") + ".exe")
            try {
                [IO.File]::WriteAllBytes($copy, [byte[]](0x4D, 0x5A) + (New-Object byte[] 510))
                Assert-Throws { Assert-PicachoSigned -Files @($copy) } "isn't valid"
            } finally { Remove-Item -Force -LiteralPath $copy -ErrorAction SilentlyContinue }
        }
    }
}

Write-Host "$script:passed passed, $script:failed failed"
if ($script:failed -gt 0) { exit 1 }
