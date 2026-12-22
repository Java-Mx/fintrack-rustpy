<#
.SYNOPSIS
    End-to-end reproducible Windows v0.1.0 release builder for FinTrack-Rustpy.
#>
[CmdletBinding()]
param(
    [string]$Version = "0.1.0",
    [string]$IsccPath = "",
    [string]$MakeAppxPath = "",
    [string]$SignToolPath = "",
    [switch]$SkipCargoBuild,
    [switch]$TestSignMsix
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$ReleaseRoot = Join-Path $RepoRoot "release\v$Version"
$InstallersDir = Join-Path $ReleaseRoot "Installers"
$PortableDir = Join-Path $ReleaseRoot "Portable"
$DocsDir = Join-Path $ReleaseRoot "Documentation"
$ChecksumsDir = Join-Path $ReleaseRoot "Checksums"
$MetadataDir = Join-Path $ReleaseRoot "Metadata"
$StagingDir = Join-Path $PSScriptRoot "staging"
$MsixStageDir = Join-Path $StagingDir "msix"
$PortableStageDir = Join-Path $StagingDir "portable"

foreach ($d in @($InstallersDir, $PortableDir, $DocsDir, $ChecksumsDir, $MetadataDir, $StagingDir)) {
    New-Item -ItemType Directory -Force -Path $d | Out-Null
}

function Resolve-Tool {
    param([string]$Explicit, [string]$ExeName, [string[]]$SearchPaths)
    if ($Explicit -and (Test-Path $Explicit)) { return $Explicit }
    $cmd = Get-Command $ExeName -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    foreach ($sp in $SearchPaths) {
        if (Test-Path $sp) {
            $hit = Get-ChildItem -Path $sp -Filter $ExeName -Recurse -ErrorAction SilentlyContinue |
                Sort-Object FullName -Descending |
                Select-Object -First 1
            if ($hit) { return $hit.FullName }
        }
    }
    return $null
}

Write-Host "=== [1/7] Generating Windows branding assets ==="
python (Join-Path $PSScriptRoot "generate_assets.py")
if ($LASTEXITCODE -ne 0) { throw "Asset generation failed." }

Write-Host "=== [2/7] Generating Official Editorial PDF Documentation Suite ==="
python (Join-Path $RepoRoot "docs\manual\build_all_pdfs.py")
if ($LASTEXITCODE -ne 0) { throw "Official PDF documentation generation failed." }
Copy-Item (Join-Path $PSScriptRoot "docs\INSTALLATION_GUIDE.md") (Join-Path $DocsDir "INSTALLATION_GUIDE.md") -Force
Copy-Item (Join-Path $PSScriptRoot "docs\BACKUP_AND_RESTORE.md") (Join-Path $DocsDir "BACKUP_AND_RESTORE.md") -Force

if (-not $SkipCargoBuild) {
    Write-Host "=== [3/7] Building optimized Windows x64 Rust executable ==="
    Push-Location $RepoRoot
    try {
        cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed." }
    } finally {
        Pop-Location
    }
}

$BuiltExe = Join-Path $RepoRoot "target\release\personal-finance-manager.exe"
if (-not (Test-Path $BuiltExe)) { throw "Built executable not found: $BuiltExe" }
$StagedExe = Join-Path $StagingDir "FinTrack.exe"
Copy-Item $BuiltExe $StagedExe -Force

# Sign FinTrack.exe BEFORE packaging into installer, MSIX, and portable ZIP when signing creds exist
$SignScript = Join-Path $PSScriptRoot "sign-release.ps1"
& $SignScript -Artifacts @($StagedExe) -SignToolPath $SignToolPath

Write-Host "=== [4/7] Building Per-User Windows Installer (.exe) via Inno Setup ==="
$Iscc = Resolve-Tool -Explicit $IsccPath -ExeName "ISCC.exe" -SearchPaths @(
    "$env:LOCALAPPDATA\Programs\Inno Setup 6",
    "C:\Program Files (x86)\Inno Setup 6",
    "C:\Program Files\Inno Setup 6"
)
if (-not $Iscc) { throw "Inno Setup (ISCC.exe) not found." }
& $Iscc (Join-Path $PSScriptRoot "FinTrack.iss")
if ($LASTEXITCODE -ne 0) { throw "Inno Setup compilation failed." }
$SetupExe = Join-Path $InstallersDir "FinTrack-v$Version-Windows-x64-Setup.exe"
& $SignScript -Artifacts @($SetupExe) -SignToolPath $SignToolPath

Write-Host "=== [5/7] Building MSIX Package ==="
if (Test-Path $MsixStageDir) { Remove-Item $MsixStageDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path (Join-Path $MsixStageDir "Assets") | Out-Null
Copy-Item $StagedExe (Join-Path $MsixStageDir "FinTrack.exe") -Force
Copy-Item (Join-Path $PSScriptRoot "msix\AppxManifest.xml") (Join-Path $MsixStageDir "AppxManifest.xml") -Force
Copy-Item (Join-Path $PSScriptRoot "assets\msix\*") (Join-Path $MsixStageDir "Assets") -Force

$MakeAppx = Resolve-Tool -Explicit $MakeAppxPath -ExeName "makeappx.exe" -SearchPaths @(
    "C:\Program Files (x86)\Windows Kits\10\bin"
)
if (-not $MakeAppx) { throw "makeappx.exe not found. Pass -MakeAppxPath or install Windows SDK." }
$MsixFile = Join-Path $InstallersDir "FinTrack-v$Version-Windows-x64.msix"
if (Test-Path $MsixFile) { Remove-Item $MsixFile -Force }
& $MakeAppx pack /d $MsixStageDir /p $MsixFile /o
if ($LASTEXITCODE -ne 0) { throw "makeappx pack failed." }

if ($TestSignMsix) {
    & $SignScript -Artifacts @($MsixFile) -SignToolPath $SignToolPath -TestSign
} else {
    & $SignScript -Artifacts @($MsixFile) -SignToolPath $SignToolPath
}

Write-Host "=== [6/7] Building Portable Edition (.zip) ==="
if (Test-Path $PortableStageDir) { Remove-Item $PortableStageDir -Recurse -Force }
New-Item -ItemType Directory -Force -Path `
    (Join-Path $PortableStageDir "assets"),
    (Join-Path $PortableStageDir "documentation"),
    (Join-Path $PortableStageDir "licenses") | Out-Null

Copy-Item $StagedExe (Join-Path $PortableStageDir "FinTrack.exe") -Force
Copy-Item (Join-Path $PSScriptRoot "assets\fintrack-midnight.ico") (Join-Path $PortableStageDir "assets\") -Force
Copy-Item (Join-Path $RepoRoot "FinTrack Logo\fintrack-midnight-icon.png") (Join-Path $PortableStageDir "assets\") -Force
Copy-Item (Join-Path $DocsDir "FinTrack-v$Version-Official-Documentation.pdf") (Join-Path $PortableStageDir "documentation\") -Force
Copy-Item (Join-Path $DocsDir "FinTrack-v$Version-Installation-Guide.pdf") (Join-Path $PortableStageDir "documentation\") -Force
Copy-Item (Join-Path $DocsDir "FinTrack-v$Version-Troubleshooting-Guide.pdf") (Join-Path $PortableStageDir "documentation\") -Force
Copy-Item (Join-Path $DocsDir "FinTrack-v$Version-Developer-Reference.pdf") (Join-Path $PortableStageDir "documentation\") -Force
Copy-Item (Join-Path $DocsDir "INSTALLATION_GUIDE.md") (Join-Path $PortableStageDir "documentation\") -Force
Copy-Item (Join-Path $DocsDir "BACKUP_AND_RESTORE.md") (Join-Path $PortableStageDir "documentation\") -Force
Copy-Item (Join-Path $RepoRoot "LICENSE") (Join-Path $PortableStageDir "licenses\LICENSE.txt") -Force
Copy-Item (Join-Path $RepoRoot "ACKNOWLEDGMENTS.md") (Join-Path $PortableStageDir "licenses\") -Force
Copy-Item (Join-Path $PSScriptRoot "docs\PORTABLE_README.txt") (Join-Path $PortableStageDir "README.txt") -Force

@"
@echo off
setlocal
set "FINTRACK_DATA_DIR=%~dp0data"
"%~dp0FinTrack.exe" %*
"@ | Set-Content -Path (Join-Path $PortableStageDir "Launch-Portable-LocalData.bat") -Encoding ASCII

$PortableZip = Join-Path $PortableDir "FinTrack-v$Version-Windows-x64-Portable.zip"
if (Test-Path $PortableZip) { Remove-Item $PortableZip -Force }
Add-Type -AssemblyName System.IO.Compression.FileSystem
[System.IO.Compression.ZipFile]::CreateFromDirectory(
    $PortableStageDir,
    $PortableZip,
    [System.IO.Compression.CompressionLevel]::Optimal,
    $false
)

Write-Host "=== [6.5/7] Populating release Metadata ==="
Copy-Item (Join-Path $PSScriptRoot "docs\RELEASE_NOTES.md") (Join-Path $MetadataDir "RELEASE_NOTES.md") -Force
Copy-Item (Join-Path $PSScriptRoot "docs\SIGNING_AND_VERIFICATION.md") (Join-Path $MetadataDir "SIGNING_AND_VERIFICATION.md") -Force

$rustcVer = (& rustc --version)
$gitSha = (& git -C $RepoRoot rev-parse HEAD)
$buildInfo = [ordered]@{
    product        = "FinTrack-Rustpy"
    release_tag    = "v$Version"
    version        = $Version
    platform       = "Windows 10 / Windows 11 (x64)"
    architecture   = "x86_64"
    publisher      = "Ashwin Chhawaniya (Java-Mx)"
    license        = "MIT"
    repository     = "https://github.com/Java-Mx/fintrack-rustpy"
    rustc_version  = $rustcVer
    git_commit     = $gitSha
    built_at_utc   = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    signed         = [bool]($env:FINTRACK_SIGN_PFX_PATH -or $env:FINTRACK_SIGN_THUMBPRINT)
}
$buildInfo | ConvertTo-Json -Depth 4 | Set-Content -Path (Join-Path $MetadataDir "VERSION_INFO.json") -Encoding UTF8

@"
# FinTrack-Rustpy v$Version — Build Information

- **Product:** FinTrack-Rustpy
- **Release Tag:** v$Version
- **Target Platform:** Windows 10 / Windows 11 (x64)
- **Compiler:** $rustcVer
- **Source Commit:** ``$gitSha``
- **Built At (UTC):** $($buildInfo.built_at_utc)
- **Production Code Signing:** $(if ($buildInfo.signed) { "Signed via configured certificate" } else { "Unsigned (no production code-signing certificate configured)" })
- **Runtime Dependencies:** Self-contained native Windows binary (built-in OS DLLs only; SQLite 3 bundled statically)
"@ | Set-Content -Path (Join-Path $MetadataDir "BUILD_INFO.md") -Encoding UTF8

Write-Host "=== [7/7] Generating and verifying SHA-256 checksums ==="
$PdfOfficial = Join-Path $DocsDir "FinTrack-v$Version-Official-Documentation.pdf"
$PdfInstall = Join-Path $DocsDir "FinTrack-v$Version-Installation-Guide.pdf"
$PdfTroubleshoot = Join-Path $DocsDir "FinTrack-v$Version-Troubleshooting-Guide.pdf"
$PdfDev = Join-Path $DocsDir "FinTrack-v$Version-Developer-Reference.pdf"
$ArtifactList = @($SetupExe, $MsixFile, $PortableZip, $PdfOfficial, $PdfInstall, $PdfTroubleshoot, $PdfDev)
$ChecksumLines = foreach ($f in $ArtifactList) {
    $h = (Get-FileHash -Path $f -Algorithm SHA256).Hash.ToLowerInvariant()
    "$h  $(Split-Path -Leaf $f)"
}
$ChecksumFile = Join-Path $ChecksumsDir "FinTrack-v$Version-SHA256SUMS.txt"
$ChecksumLines | Set-Content -Path $ChecksumFile -Encoding UTF8

# Independently verify every checksum written
foreach ($line in Get-Content $ChecksumFile) {
    $parts = $line -split "\s+", 2
    $expected = $parts[0]
    $fname = $parts[1]
    $match = $ArtifactList | Where-Object { (Split-Path -Leaf $_) -eq $fname } | Select-Object -First 1
    $actual = (Get-FileHash -Path $match -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actual -ne $expected) {
        throw "Checksum verification mismatch for $fname!"
    }
    Write-Host "  [OK] $fname  ($actual)"
}

Write-Host "Release v$Version build complete: $ReleaseRoot"
