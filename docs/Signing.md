# Windows code signing

[Deutsch](Signierung.md) · [Release process](../README.md#release-process)

Regular release builds through v2.1.0 are unsigned. The SHA-256 list lets you compare files with the release. It does not authenticate the publisher.

## Prerequisites

- Windows x64, PowerShell 7, Rust, Node.js, Windows build tools and the Windows SDK with SignTool. Install frontend dependencies with `npm ci --prefix app`.
- A publicly trusted code signing certificate in `Cert:\CurrentUser\My`, including access to the private key. Hardware tokens require the provider's driver.
- The certificate's SHA-1 thumbprint for selection and the provider's RFC 3161 timestamp URL. File signing uses SHA-256. Keep secrets, PINs and certificate files out of the repository.

Confirm public trust with the certificate provider. A local Windows trust check can include private authorities. The build script rejects self-signed certificates.

## Validate and build

Run from the repository root. First validate the parameters and certificate. Then build the packages. Enter the PIN only in the provider's own dialog.

```powershell
$thumbprint = Read-Host 'Certificate thumbprint'
$timestampUrl = Read-Host 'RFC 3161 timestamp URL'
./tools/build-signed.ps1 -Thumbprint $thumbprint -TimestampUrl $timestampUrl -ValidateOnly
./tools/build-signed.ps1 -Thumbprint $thumbprint -TimestampUrl $timestampUrl
```

The script sets [Tauri's Windows signing options](https://v2.tauri.app/distribute/sign/windows/) in a temporary configuration. It checks Authenticode status, certificate thumbprint and timestamp for `target/release/yp-app.exe`, the NSIS installer and the MSI. Any failed check stops the build.

## Release checklist

The tag workflow still produces unsigned packages. To enable signing, replace the current build step with the signed build on a Windows machine that can access the certificate. Build the portable ZIP from the verified executable and recompute every SHA-256 checksum afterward. Keep signed and unsigned artifacts separate. Verify publisher and timestamp on a clean Windows installation before publishing. Providers that do not support the Windows certificate store require their own integration.

Parameter validation and missing-certificate failures were tested for v1.0.0. Successful signing still requires a suitable certificate.
