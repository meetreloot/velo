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
New-Item -ItemType Directory portable, release | Out-Null
Copy-Item -Path $exe, 'README.md', 'DOCS.md', 'examples/focus.velo' -Destination portable
New-Item -ItemType File portable/portable.flag | Out-Null
$zip = "release/Velo-$Version-Portable-x64.zip"
Compress-Archive -Path portable/* -DestinationPath $zip
& $compiler "/DAppVersion=$Version" installer/velo.iss
if ($LASTEXITCODE) { throw 'Inno Setup compilation failed' }

# Test the actual archive and the installed copy, not just staging files.
$test = Join-Path $env:RUNNER_TEMP 'Velo-check'
Expand-Archive $zip "$test/zip"
$hash = (Get-FileHash $exe).Hash
if (!(Test-Path "$test/zip/portable.flag") -or (Get-FileHash "$test/zip/velo.exe").Hash -ne $hash) {
    throw 'Invalid Portable distribution'
}
$dest = Join-Path $test 'installed'
$setup = "release/Velo-$Version-Setup-x64.exe"
$argsList = @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', '/CURRENTUSER', '/LANG=english', "/DIR=`"$dest`"")
$proc = Start-Process $setup -ArgumentList $argsList -Wait -PassThru
if ($proc.ExitCode -ne 0) { throw "Installer failed: $($proc.ExitCode)" }
if ((Test-Path "$dest/portable.flag") -or (Get-FileHash "$dest/velo.exe").Hash -ne $hash) {
    throw 'Invalid installed copy'
}
$proc = Start-Process "$dest/unins000.exe" -ArgumentList '/VERYSILENT /NORESTART' -Wait -PassThru
if ($proc.ExitCode -ne 0 -or (Test-Path "$dest/velo.exe")) { throw 'Uninstall failed' }
