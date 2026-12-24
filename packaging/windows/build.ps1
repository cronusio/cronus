<#
.SYNOPSIS
    Makes the installer of Cronus for Windows: target\installer\cronus-<version>-x64-setup.exe.
.DESCRIPTION
    Builds the programs, tests what the installer decides, and packs them. The first run fetches Inno
    Setup into target\tools, checks it, and leaves nothing in the system.
.PARAMETER SignCommand
    The command that signs one file, with $f in place of its name and $q in place of a quote.
    Without it the installer is unsigned and for trials only.
.PARAMETER Trial
    Makes cronus-<version>-x64-trial-setup.exe, a Cronus that takes its releases from this device: from
    the address in CRONUS_TRIAL_RELEASES, signed with the key in CRONUS_TRIAL_KEY.
#>
param([string]$SignCommand, [switch]$Trial)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$InnoVersion = '7.1.1'
$InnoSha256 = '8a5a6711c3766a6e5fb74f280ba0e3551e719ce94538d901fdbd1f8f9920b3f0'
$InnoAddress = 'https://github.com/jrsoftware/issrc/releases/download/is-7_1_1/innosetup-7.1.1-x64.exe'
$Triple = 'x86_64-pc-windows-msvc'

function Assert-Success([string]$What) {
    if ($LASTEXITCODE -ne 0) { throw "$What failed with exit code $LASTEXITCODE" }
}

# Starts a program with a window of its own and waits for it.
function Invoke-Waiting([string]$Path, [string[]]$Arguments) {
    (Start-Process -FilePath $Path -ArgumentList $Arguments -Wait -PassThru).ExitCode
}

function Get-InnoSetup([string]$Tools) {
    $folder = Join-Path $Tools "inno-setup-$InnoVersion"
    $compiler = Join-Path $folder 'ISCC.exe'
    if (Test-Path $compiler) { return $compiler }

    New-Item -ItemType Directory -Force $Tools | Out-Null
    $setup = Join-Path $Tools "innosetup-$InnoVersion.exe"
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    Invoke-WebRequest -Uri $InnoAddress -OutFile $setup -UseBasicParsing
    $digest = (Get-FileHash $setup -Algorithm SHA256).Hash
    if ($digest -ne $InnoSha256) {
        Remove-Item $setup
        throw "the downloaded Inno Setup is not the expected file: its SHA-256 is $digest"
    }
    $code = Invoke-Waiting $setup @(
        '/PORTABLE=1', '/CURRENTUSER', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART', "/DIR=`"$folder`"")
    Remove-Item $setup
    if ($code -ne 0 -or -not (Test-Path $compiler)) { throw "Inno Setup could not be unpacked: exit code $code" }
    $compiler
}

# The largest picture of the icon, for the corner of the wizard. An icon file lists its pictures, 16
# bytes each, after a head of 6; the largest ones are whole PNG files.
function Save-Picture([string]$Icon, [string]$To) {
    $bytes = [IO.File]::ReadAllBytes($Icon)
    $largest = 0..([BitConverter]::ToUInt16($bytes, 4) - 1) | ForEach-Object {
        $entry = 6 + 16 * $_
        $width = if ($bytes[$entry]) { [int]$bytes[$entry] } else { 256 }
        [pscustomobject]@{
            Width  = $width
            Length = [BitConverter]::ToInt32($bytes, $entry + 8)
            Offset = [BitConverter]::ToInt32($bytes, $entry + 12)
        }
    } | Sort-Object Width | Select-Object -Last 1
    $picture = New-Object byte[] $largest.Length
    [Array]::Copy($bytes, $largest.Offset, $picture, 0, $largest.Length)
    if ([BitConverter]::ToString($picture, 0, 4) -ne '89-50-4E-47') { throw "the largest picture of $Icon is not a PNG" }
    [IO.File]::WriteAllBytes($To, $picture)
}

Push-Location (Join-Path $PSScriptRoot '..\..')
try {
    $metadata = cargo metadata --no-deps --format-version 1 --locked | Out-String | ConvertFrom-Json
    Assert-Success 'cargo metadata'
    $version = ($metadata.packages | Where-Object name -EQ 'cronus-desktop').version
    $target = $metadata.target_directory
    $out = Join-Path $target 'installer'
    New-Item -ItemType Directory -Force $out | Out-Null

    $compiler = Get-InnoSetup (Join-Path $target 'tools')

    & $compiler /Qp "/O$out" (Join-Path $PSScriptRoot 'tests.iss')
    Assert-Success 'compiling the tests'
    $results = Join-Path $out 'tests.txt'
    if (Test-Path $results) { Remove-Item $results }
    # It ends before installing, which is an exit code of its own; the results say how it went.
    Invoke-Waiting (Join-Path $out 'tests.exe') @('/VERYSILENT', '/SUPPRESSMSGBOXES', "/RESULTS=`"$results`"") | Out-Null
    if (-not (Test-Path $results)) { throw 'the tests of the installer did not finish' }
    $lines = @(Get-Content $results -Encoding UTF8)
    $failed = @($lines | Where-Object { $_ -notlike 'ok *' })
    if ($failed.Count -gt 0) { throw "tests of the installer:`n$($failed -join "`n")" }
    Write-Output "$($lines.Count) tests of the installer passed"

    $picture = Join-Path $out 'icon.png'
    Save-Picture (Resolve-Path 'crates\cronus-desktop\assets\icon.ico').Path $picture

    $name = "cronus-$version-x64-setup"
    $features = @()
    if ($Trial) {
        $name = "cronus-$version-x64-trial-setup"
        $features = '--features', 'cronus-desktop/trial'
    }

    # The C runtime goes into the programs: a fresh Windows does not have its library. A target named
    # on the command line has a folder of its own, so the usual builds stay as they are.
    cargo build --release --locked -p cronus-desktop -p cronus-cli --target $Triple @features `
        --config "target.$Triple.rustflags=['-C','target-feature=+crt-static']"
    Assert-Success 'cargo build'

    $arguments = @(
        '/Qp', "/O$out", "/F$name", "/DAppVersion=$version", "/DPicture=$picture",
        "/DPrograms=$(Join-Path $target "$Triple\release")")
    if ($SignCommand) { $arguments += '/DSigned', "/Sproduct=$SignCommand" }
    & $compiler @arguments (Join-Path $PSScriptRoot 'cronus.iss')
    Assert-Success 'compiling the installer'

    Write-Output "made $(Join-Path $out "$name.exe")"
    if (-not $SignCommand) { Write-Output 'it is unsigned: for trials only, not for publishing' }
}
finally {
    Pop-Location
}
