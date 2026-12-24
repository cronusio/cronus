<#
.SYNOPSIS
    Adds one version to releases.json, the list of releases that installed copies read.
.DESCRIPTION
    Takes the length and the digest from the installer itself. The list holds every published
    version, so give it the published list; it is begun when there is none. It does not sign.
.PARAMETER Version
    The version without "v", such as 0.2.0.
.PARAMETER Installer
    The signed installer of that version.
.PARAMETER List
    The releases.json to add to.
#>
param(
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    [Parameter(Mandatory)][string]$Installer,
    [Parameter(Mandatory)][string]$List
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$releases = 'https://github.com/cronusio/cronus/releases'
$file = Get-Item -LiteralPath $Installer
if ($file.Name -ne "cronus-$Version-x64-setup.exe") { throw "$($file.Name) is not the installer of $Version" }
$List = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($List)

$published = @()
if (Test-Path -LiteralPath $List) {
    $published = @((Get-Content -LiteralPath $List -Raw -Encoding UTF8 | ConvertFrom-Json).releases)
}
if ($published | Where-Object version -EQ $Version) { throw "the list has $Version already" }

$entry = [ordered]@{
    version    = $Version
    notes      = "$releases/tag/v$Version"
    installers = [ordered]@{
        'x86_64-pc-windows-msvc' = [ordered]@{
            address = "$releases/download/v$Version/$($file.Name)"
            length  = $file.Length
            sha256  = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
        }
    }
}

$json = [ordered]@{ releases = @($published) + $entry } | ConvertTo-Json -Depth 6
# Without a byte order mark, which the program does not read.
[IO.File]::WriteAllText($List, $json, [Text.UTF8Encoding]::new($false))
Write-Output "$List now names $($published.Count + 1) version(s), the last $Version"
