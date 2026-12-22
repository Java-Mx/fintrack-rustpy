<#
.SYNOPSIS
    Signs and verifies FinTrack-Rustpy Windows release artifacts (.exe, .msix).

.DESCRIPTION
    Supports production Authenticode signing via environment variables
    (FINTRACK_SIGN_PFX_PATH + FINTRACK_SIGN_PFX_PASSWORD or FINTRACK_SIGN_THUMBPRINT)
    without ever storing private keys or passwords in the repository or printing secrets.

    When no production signing credentials are configured, reports unsigned status clearly
    and exits cleanly unless -RequireSignature is passed.

    Optional -TestSign mode is clearly labelled for local developer testing ONLY and must
    never be distributed as a publicly trusted production signature.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string[]]$Artifacts,

    [string]$SignToolPath = "",

    [string]$TimestampUrl = "http://timestamp.digicert.com",

    [switch]$RequireSignature,

    [switch]$TestSign
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

function Resolve-SignTool {
    param([string]$ExplicitPath)
    if ($ExplicitPath -and (Test-Path $ExplicitPath)) { return $ExplicitPath }
    $cmd = Get-Command signtool.exe -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $kits = "C:\Program Files (x86)\Windows Kits\10\bin"
    if (Test-Path $kits) {
        $found = Get-ChildItem -Path $kits -Filter "signtool.exe" -Recurse -ErrorAction SilentlyContinue |
            Where-Object { $_.FullName -match "\\x64\\" } |
            Sort-Object FullName -Descending |
            Select-Object -First 1
        if ($found) { return $found.FullName }
    }
    return $null
}

$signTool = Resolve-SignTool -ExplicitPath $SignToolPath
$pfxPath = $env:FINTRACK_SIGN_PFX_PATH
$pfxPassword = $env:FINTRACK_SIGN_PFX_PASSWORD
$thumbprint = $env:FINTRACK_SIGN_THUMBPRINT

if (-not $TestSign -and -not $pfxPath -and -not $thumbprint) {
    Write-Warning "No production signing credentials configured (FINTRACK_SIGN_PFX_PATH or FINTRACK_SIGN_THUMBPRINT)."
    Write-Warning "Artifacts remain UNSIGNED. Do not distribute unsigned MSIX packages as trusted production releases."
    if ($RequireSignature) {
        throw "Signing was required (-RequireSignature) but no signing credentials were supplied."
    }
    exit 0
}

if (-not $signTool) {
    throw "signtool.exe not found. Provide -SignToolPath or install Windows SDK Build Tools."
}

$tempCert = $null
try {
    if ($TestSign) {
        Write-Warning "=== TEST-SIGNING MODE (DEVELOPER TESTING ONLY — NOT PUBLICLY TRUSTED) ==="
        $subject = "CN=Ashwin Chhawaniya (Java-Mx)"
        $tempCert = New-SelfSignedCertificate `
            -Type Custom `
            -Subject $subject `
            -KeyUsage DigitalSignature `
            -FriendlyName "FinTrack-Rustpy Local Test Signing (DO NOT DISTRIBUTE)" `
            -CertStoreLocation "Cert:\CurrentUser\My" `
            -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}")
        $thumbprint = $tempCert.Thumbprint
        Write-Host "Created ephemeral test certificate in Cert:\CurrentUser\My (Thumbprint: $thumbprint)"
    }

    foreach ($artifact in $Artifacts) {
        if (-not (Test-Path $artifact)) {
            throw "Artifact not found: $artifact"
        }

        $signArgs = @("sign", "/fd", "SHA256")
        if ($pfxPath) {
            $signArgs += @("/f", $pfxPath)
            if ($pfxPassword) {
                $signArgs += @("/p", $pfxPassword)
            }
        } elseif ($thumbprint) {
            $signArgs += @("/sha1", $thumbprint)
        }

        if (-not $TestSign -and $TimestampUrl) {
            $signArgs += @("/tr", $TimestampUrl, "/td", "SHA256")
        }

        $signArgs += $artifact
        Write-Host "Signing $(Split-Path -Leaf $artifact) with SHA-256..."
        & $signTool @signArgs
        if ($LASTEXITCODE -ne 0) {
            throw "signtool sign failed for $artifact with exit code $LASTEXITCODE"
        }

        $sig = Get-AuthenticodeSignature -FilePath $artifact
        Write-Host "  Signature Status : $($sig.Status)"
        Write-Host "  Signer Subject   : $($sig.SignerCertificate.Subject)"
        Write-Host "  Digest Algorithm : $($sig.SignerCertificate.SignatureAlgorithm.FriendlyName)"
        if (-not $TestSign -and $sig.Status -ne "Valid") {
            throw "Signature verification failed for $artifact (Status: $($sig.Status))"
        }
    }
} finally {
    if ($tempCert) {
        Write-Host "Note: Ephemeral test certificate $($tempCert.Thumbprint) remains in Cert:\CurrentUser\My for test verification; remove manually with Remove-Item Cert:\CurrentUser\My\$($tempCert.Thumbprint) when finished."
    }
}
