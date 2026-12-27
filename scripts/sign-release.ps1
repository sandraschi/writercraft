#Requires -Version 5.1
<#
.SYNOPSIS
    Authenticode-signs the staged executables and installer in dist\ and refreshes SHA256SUMS.txt.

.DESCRIPTION
    Uses Windows SDK signtool.exe with SHA-256 and an RFC 3161 timestamp server.
    Picks the certificate by -Thumbprint, $env:WRITERCRAFT_SIGN_THUMBPRINT, or the newest
    valid CodeSigningCert in Cert:\CurrentUser\My for Sandra Schipal.
    Never stores or reads private keys from the repository.
#>
param(
    [string]$Thumbprint = $env:WRITERCRAFT_SIGN_THUMBPRINT,
    [string]$TimestampUrl = 'http://timestamp.digicert.com',
    [switch]$NoTimestamp
)

$ErrorActionPreference = 'Stop'
$RepoRoot = Split-Path -Parent $PSScriptRoot
$Dist = Join-Path $RepoRoot 'dist'
if (-not (Test-Path -LiteralPath $Dist)) {
    throw "dist\ folder not found at $Dist. Run scripts\release.ps1 first."
}

$signtool = (Get-Command signtool.exe -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty Source)
if (-not $signtool) {
    $signtool = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin' -Recurse -Filter signtool.exe -ErrorAction SilentlyContinue |
        Where-Object { $_.FullName -like '*\x64\signtool.exe' } |
        Sort-Object FullName -Descending |
        Select-Object -First 1 -ExpandProperty FullName
}
if (-not $signtool) {
    throw 'signtool.exe not found (install Windows 10/11 SDK).'
}

if (-not $Thumbprint) {
    $cert = Get-ChildItem Cert:\CurrentUser\My -CodeSigningCert |
        Where-Object { $_.NotAfter -gt (Get-Date) -and $_.Subject -like '*Sandra Schipal*' } |
        Sort-Object NotAfter -Descending |
        Select-Object -First 1
    if (-not $cert) {
        throw 'No valid code-signing certificate found in Cert:\CurrentUser\My. Pass -Thumbprint or create one with New-SelfSignedCertificate -Type CodeSigningCert.'
    }
    $Thumbprint = $cert.Thumbprint
}

Write-Host "Using signtool: $signtool" -ForegroundColor Cyan
Write-Host "Using certificate thumbprint: $Thumbprint" -ForegroundColor Cyan

$targets = Get-ChildItem -LiteralPath $Dist -File -Filter '*.exe' | Sort-Object Name
if ($targets.Count -eq 0) {
    throw "No .exe files found in $Dist."
}

foreach ($exe in $targets) {
    $argsList = @('sign', '/sha1', $Thumbprint, '/fd', 'SHA256')
    if (-not $NoTimestamp) {
        $argsList += @('/tr', $TimestampUrl, '/td', 'SHA256')
    }
    $argsList += $exe.FullName
    & $signtool @argsList | Out-Host
    if ($LASTEXITCODE -ne 0) {
        throw "signtool failed on $($exe.Name) with exit code $LASTEXITCODE"
    }
    $sig = Get-AuthenticodeSignature -FilePath $exe.FullName
    Write-Host ("  [signed] {0} -> Status={1}, Subject={2}" -f $exe.Name, $sig.Status, $sig.SignerCertificate.Subject) -ForegroundColor Green
}

# Refresh SHA256SUMS.txt so hashes match the signed artifacts
$sumFile = Join-Path $Dist 'SHA256SUMS.txt'
$assets = Get-ChildItem -LiteralPath $Dist -File | Where-Object { $_.Name -ne 'SHA256SUMS.txt' } | Sort-Object Name
$sums = foreach ($a in $assets) {
    "{0}  {1}" -f (Get-FileHash -LiteralPath $a.FullName -Algorithm SHA256).Hash.ToLower(), $a.Name
}
[IO.File]::WriteAllText($sumFile, (($sums -join "`n") + "`n"), (New-Object Text.UTF8Encoding $false))
Write-Host "Refreshed $sumFile ($($assets.Count) entries)." -ForegroundColor Cyan
