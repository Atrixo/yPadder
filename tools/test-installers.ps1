$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:YPADDER_TEST_RUNNER -ne 'github-hosted' -or !$IsWindows) {
    throw 'Only run this test on a disposable GitHub-hosted Windows runner.'
}
function Invoke-InstallerTest([string]$File, [string[]]$Arguments) {
    $process = Start-Process -FilePath $File -ArgumentList $Arguments -PassThru -WindowStyle Hidden
    if (!$process.WaitForExit(240000)) { throw "$File did not exit within four minutes." }
    if ($process.ExitCode -notin 0,3010) { throw "$File failed with exit code $($process.ExitCode)." }
}
$msi = (Get-Item target/distribution/*.msi).FullName
$setup = (Get-Item target/distribution/*-setup.exe).FullName
$zip = (Get-Item target/distribution/*-portable.zip).FullName
$destination = Join-Path $env:RUNNER_TEMP 'portable-check'
Expand-Archive $zip -DestinationPath $destination
foreach ($file in 'yPadder.portable', 'yPadder.exe', 'THIRD-PARTY-NOTICES.txt', 'docs/Guide.md', 'docs/Handbuch.md') {
    if (!(Test-Path (Join-Path $destination $file) -PathType Leaf)) { throw "Missing $file" }
}
$expected = (Get-Item "$destination/yPadder.exe").VersionInfo.ProductVersion
if (!$expected) { throw 'Missing version metadata in the portable application.' }
Invoke-InstallerTest 'msiexec.exe' @('/i', ('"{0}"' -f $msi), '/qn', '/norestart')
Invoke-InstallerTest 'msiexec.exe' @('/x', ('"{0}"' -f $msi), '/qn', '/norestart')
$folder = Join-Path $env:RUNNER_TEMP 'nsis-check'
Invoke-InstallerTest $setup @('/S', "/D=$folder")
$installed = @(Get-ChildItem $folder -Filter '*.exe' -Recurse | Where-Object { $_.VersionInfo.ProductVersion -eq $expected -and $_.Length -gt 1MB })
if (!$installed.Count) { throw 'Installed application version did not match the portable application.' }
Write-Output 'MSI installation and removal, NSIS installation and portable payload verified.'
