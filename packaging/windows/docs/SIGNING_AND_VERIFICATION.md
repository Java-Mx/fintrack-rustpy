# FinTrack-Rustpy v0.1.0 — Signing & Integrity Verification Guide

## 1. Verifying SHA-256 Checksums (All Users)

Before running any downloaded package, verify its SHA-256 digest against `FinTrack-v0.1.0-SHA256SUMS.txt`:

```powershell
# Compare every file in the current directory against the manifest
Get-Content .\FinTrack-v0.1.0-SHA256SUMS.txt | ForEach-Object {
    $expected, $file = $_ -split '\s+', 2
    if (Test-Path $file) {
        $actual = (Get-FileHash -Path $file -Algorithm SHA256).Hash.ToLowerInvariant()
        $status = if ($actual -eq $expected) { "OK" } else { "MISMATCH" }
        Write-Host "[$status] $file"
    }
}
```

## 2. Verifying Authenticode Signatures (When Signed)

```powershell
Get-AuthenticodeSignature .\FinTrack-v0.1.0-Windows-x64-Setup.exe | Format-List Status, SignerCertificate, TimeStamperCertificate
Get-AuthenticodeSignature .\FinTrack-v0.1.0-Windows-x64.msix | Format-List Status, SignerCertificate, TimeStamperCertificate
```

## 3. Production Signing Workflow (Release Maintainer)

Private keys and certificate passwords must **never** be committed to Git, embedded in installers, or printed in logs. Supply credentials exclusively via environment variables (or GitHub Actions encrypted secrets):

```powershell
$env:FINTRACK_SIGN_PFX_PATH = "C:\SecureVault\fintrack-codesign.pfx"
$env:FINTRACK_SIGN_PFX_PASSWORD = "<secret-from-vault>"
powershell -ExecutionPolicy Bypass -File packaging\windows\build-release.ps1
```

Alternatively, sign using a certificate installed in `Cert:\CurrentUser\My`:

```powershell
$env:FINTRACK_SIGN_THUMBPRINT = "<40-char-sha1-thumbprint>"
powershell -ExecutionPolicy Bypass -File packaging\windows\build-release.ps1
```

## 4. Current Signing Status (`v0.1.0`)

- If no publicly trusted Authenticode certificate was supplied during the build, `FinTrack-v0.1.0-Windows-x64-Setup.exe` and `FinTrack-v0.1.0-Windows-x64.msix` are **unsigned**.
- **EXE Installer:** Unsigned per-user installers run on Windows 10/11 without administrator privileges, though Windows SmartScreen may display an unrecognized-publisher prompt until signed with a trusted EV/OV code-signing certificate.
- **MSIX Package:** Windows requires every `.msix` package to be signed by a trusted certificate matching the manifest `Publisher` (`CN=Ashwin Chhawaniya (Java-Mx)`). Do not distribute a self-signed `.msix` as a publicly trusted production release.

## 5. Developer Test-Signing Workflow (Local QA Only — Do Not Distribute)

For local Windows MSIX installation testing only:

```powershell
powershell -ExecutionPolicy Bypass -File packaging\windows\sign-release.ps1 `
    -Artifacts @("release\v0.1.0\Installers\FinTrack-v0.1.0-Windows-x64.msix") `
    -TestSign
```

A self-signed certificate is **not** trusted by Windows by default and is never equivalent to a publicly trusted CA certificate.
