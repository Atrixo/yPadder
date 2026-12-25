[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$Tag,
    [switch]$CheckOnly,
    [string]$Syft
)

$ErrorActionPreference = 'Stop'
if ($Tag -notmatch '^v\d+\.\d+\.\d+$') { throw 'Use a stable vMAJOR.MINOR.PATCH tag.' }
$version = $Tag.Substring(1)
$manifest = Get-Content app/src-tauri/tauri.conf.json -Raw | ConvertFrom-Json
$npm = Get-Content app/package.json -Raw | ConvertFrom-Json
$lock = Get-Content app/package-lock.json -Raw | ConvertFrom-Json -AsHashtable
$cargo = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"').Matches[0].Groups[1].Value
foreach ($value in $manifest.version, $npm.version, $lock['version'], $lock['packages']['']['version'], $cargo) {
    if ($value -ne $version) { throw "Expected $version, found $value" }
}
if (!(Test-Path "docs/releases/$Tag.md" -PathType Leaf)) { throw "Missing release notes for $Tag" }
if ($CheckOnly) { return }

$out = 'target/distribution'
$portable = 'target/portable'
$inventory = 'target/inventory'
foreach ($dir in $out, $portable, $inventory) {
    if (Test-Path $dir) { throw "Use a clean staging folder. $dir already exists." }
    New-Item -ItemType Directory -Path $dir | Out-Null
}
foreach ($file in 'Guide.md', 'Compatibility.md', 'Hardware.md', 'Signing.md', 'Handbuch.md', 'Compatibility.de.md', 'Hardware.de.md', 'Signierung.md') {
    if (!(Test-Path "docs/$file" -PathType Leaf)) { throw "Missing documentation file $file" }
}
Copy-Item target/release/yp-app.exe "$portable/yPadder.exe"
New-Item -ItemType File -Path "$portable/yPadder.portable" | Out-Null
Copy-Item README.md, README.de.md, TESTING.md, TESTING.de.md, LICENSE-MIT, LICENSE-APACHE, THIRD-PARTY-NOTICES.txt, CHANGELOG.md, SECURITY.md, VISION.md, VISION.de.md $portable
Copy-Item docs -Recurse -Destination $portable
Copy-Item "target/release/bundle/nsis/yPadder_${version}_x64-setup.exe" $out
Copy-Item "target/release/bundle/msi/yPadder_${version}_x64_en-US.msi" $out
Compress-Archive -Path "$portable/*" -DestinationPath "$out/yPadder_${version}_x64-portable.zip"
Copy-Item Cargo.toml,Cargo.lock,app/package.json,app/package-lock.json $inventory
if (!$Syft) {
    $url = 'https://github.com/anchore/syft/releases/download/v1.58.0/syft_1.58.0_windows_amd64.zip'
    Invoke-WebRequest $url -OutFile target/syft.zip
    if ((Get-FileHash target/syft.zip).Hash -ne 'DED1DC54FFA38B527EC49D075AE3725ED1B772582C0388A848CFDAEBBAE73D5F') { throw 'Syft checksum mismatch.' }
    Expand-Archive target/syft.zip -DestinationPath target/syft
    $Syft = 'target/syft/syft.exe'
}
$env:SYFT_CHECK_FOR_APP_UPDATE = 'false'
$env:SYFT_JAVASCRIPT_INCLUDE_DEV_DEPENDENCIES = 'true'
$sbom = "$out/yPadder_${version}.cdx.json"
& $Syft scan "dir:$inventory" --source-name yPadder --source-version $version -o "cyclonedx-json=$sbom"
if ($LASTEXITCODE) { throw 'SBOM generation failed.' }
$components = (Get-Content $sbom -Raw | ConvertFrom-Json -AsHashtable).components.name
foreach ($required in 'tauri','svelte') {
    if ($required -notin $components) { throw "SBOM is missing $required." }
}
$checksums = Get-ChildItem "$out/*" -File | Sort-Object Name | ForEach-Object {
    "$((Get-FileHash $_ -Algorithm SHA256).Hash.ToLower())  $($_.Name)"
}
[IO.File]::WriteAllText("$out/SHA256SUMS.txt", ($checksums -join "`n") + "`n")
Get-Content "$out/SHA256SUMS.txt"
