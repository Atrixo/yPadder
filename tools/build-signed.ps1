[CmdletBinding()]
param(
    [Parameter(Mandatory)]
    [ValidatePattern('^[0-9A-Fa-f]{40}$')]
    [string]$Thumbprint,
    [Parameter(Mandatory)]
    [uri]$TimestampUrl,
    [switch]$ValidateOnly
)

$ErrorActionPreference = 'Stop'
if (-not $IsWindows -or $PSVersionTable.PSVersion.Major -lt 7) { throw 'PowerShell 7 on Windows is required.' }
if (-not $TimestampUrl.IsAbsoluteUri -or $TimestampUrl.Scheme -notin @('http','https') -or $TimestampUrl.UserInfo) {
    throw 'Enter the timestamp URL supplied by your certificate provider.'
}
$certificate = Get-ChildItem -LiteralPath 'Cert:\CurrentUser\My' -CodeSigningCert |
    Where-Object { $_.Thumbprint -eq $Thumbprint } | Select-Object -First 1
if (-not $certificate -or -not $certificate.HasPrivateKey) {
    throw 'No code signing certificate with a private key was found for this user.'
}
if ($certificate.Subject -eq $certificate.Issuer -or -not $certificate.Verify()) {
    throw 'Self-signed and untrusted certificates are not accepted.'
}
if ($ValidateOnly) {
    Write-Output 'Windows trusts the selected code signing certificate.'
    return
}

$root = Split-Path -Parent $PSScriptRoot
$settings = @{
    bundle = @{
        windows = @{
            certificateThumbprint = $certificate.Thumbprint
            digestAlgorithm = 'sha256'
            timestampUrl = $TimestampUrl.AbsoluteUri
            tsp = $true
        }
    }
}
$config = New-Item -ItemType File -Path (Join-Path ([System.IO.Path]::GetTempPath()) ("ypad-sign-" + [guid]::NewGuid().ToString("N") + ".json"))
Push-Location -LiteralPath (Join-Path $root 'app')
try {
    $settings | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $config.FullName -Encoding utf8NoBOM
    npm run tauri build -- --config $config.FullName
    if ($LASTEXITCODE) { throw 'Signed build failed.' }
    $version = (Get-Content -Raw -LiteralPath 'src-tauri/tauri.conf.json' | ConvertFrom-Json).version
    $folder = Join-Path $root 'target/release'
    $expected = @('yp-app.exe', "bundle/nsis/yPadder_${version}_x64-setup.exe", "bundle/msi/yPadder_${version}_x64_en-US.msi")
    foreach ($name in $expected) {
        $file = Get-Item -LiteralPath (Join-Path $folder $name)
        $signature = Get-AuthenticodeSignature -LiteralPath $file.FullName
        if ($signature.Status -ne 'Valid' -or $signature.SignerCertificate.Thumbprint -ne $certificate.Thumbprint -or -not $signature.TimeStamperCertificate) {
            throw "Invalid or incomplete signature for $name."
        }
        Write-Output "Verified $name"
    }
} finally {
    Pop-Location
    Remove-Item -LiteralPath $config.FullName
}
