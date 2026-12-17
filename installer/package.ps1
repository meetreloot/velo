param([Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path $PSScriptRoot -Parent)
$compiler = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
if (!(Test-Path $compiler)) {
    choco install innosetup --version=6.4.3 --yes --no-progress
    if ($LASTEXITCODE) { throw 'Inno Setup 6 installation failed' }
}
$exe = 'target/x86_64-pc-windows-msvc/release/velo.exe'
$bytes = [IO.File]::ReadAllBytes((Resolve-Path $exe).Path)
$pe = [BitConverter]::ToInt32($bytes, 60)
if ([BitConverter]::ToUInt16($bytes, $pe + 4) -ne 0x8664) { throw 'Expected AMD64 executable' }
# Optional Authenticode signing: set VELO_SIGN_THUMBPRINT to a certificate in the CurrentUser store.
if ($env:VELO_SIGN_THUMBPRINT) {
    $signtool = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\*\x64\signtool.exe" |
        Sort-Object FullName -Descending | Select-Object -First 1
    if (!$signtool) { throw 'signtool.exe not found (install the Windows SDK)' }
    & $signtool.FullName sign /sha1 $env:VELO_SIGN_THUMBPRINT /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 $exe
    if ($LASTEXITCODE) { throw 'Signing failed' }
}
New-Item -ItemType Directory portable, release | Out-Null
Copy-Item -Path $exe, 'README.md', 'DOCS.md', 'examples/focus.velo' -Destination portable
New-Item -ItemType File portable/portable.flag | Out-Null
$zip = "release/Velo-$Version-Portable-x64.zip"
Compress-Archive -Path portable/* -DestinationPath $zip
& $compiler "/DAppVersion=$Version" installer/velo.iss
if ($LASTEXITCODE) { throw 'Inno Setup compilation failed' }

# Test the actual archive and the installed copy, not just staging files.
$test = Join-Path $env:RUNNER_TEMP 'Velo-check'
function Test-VeloVersion([string]$exePath, [string]$label) {
    $out = Join-Path $env:RUNNER_TEMP ('Velo-version-' + [IO.Path]::GetRandomFileName())
    $proc = Start-Process $exePath -ArgumentList '--version' -RedirectStandardOutput $out -Wait -PassThru
    $text = (Get-Content $out -Raw).Trim()
    Remove-Item $out
    if ($proc.ExitCode -ne 0 -or $text -ne "Velo $Version") {
        throw "$label smoke test failed: exit $($proc.ExitCode), output '$text'"
    }
}
Expand-Archive $zip "$test/zip"
$hash = (Get-FileHash $exe).Hash
if (!(Test-Path "$test/zip/portable.flag") -or (Get-FileHash "$test/zip/velo.exe").Hash -ne $hash) {
    throw 'Invalid Portable distribution'
}
Test-VeloVersion "$test/zip/velo.exe" 'Portable'
$dest = Join-Path $test 'installed'
$setup = "release/Velo-$Version-Setup-x64.exe"
$argsList = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER', '/LANG=english', "/DIR=`"$dest`"")
$proc = Start-Process $setup -ArgumentList $argsList -Wait -PassThru
if ($proc.ExitCode -ne 0) { throw "Installer failed: $($proc.ExitCode)" }
if ((Test-Path "$dest/portable.flag") -or (Get-FileHash "$dest/velo.exe").Hash -ne $hash) {
    throw 'Invalid installed copy'
}
Test-VeloVersion "$dest/velo.exe" 'Installed'
$proc = Start-Process "$dest/unins000.exe" -ArgumentList '/VERYSILENT /NORESTART' -Wait -PassThru
if ($proc.ExitCode -ne 0 -or (Test-Path "$dest/velo.exe")) { throw 'Uninstall failed' }
