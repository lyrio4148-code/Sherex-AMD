# Sherex AMD: sets the Sherex version and the VODKA base in every file that carries them.
# The Sherex version always ends in .28 (the title's "28" never changes): 1.3.28, 1.4.28, ...
#   .sherex\version.ps1 -Version 1.4.28 -VodkaBase 0.5.3
#   .sherex\version.ps1 -Next -VodkaBase 0.5.3      (the current minor + 1, patch 28)
param(
    [string]$Version,
    [Parameter(Mandatory = $true)][string]$VodkaBase,
    [switch]$Next
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot

function Read-Text([string]$path) { [IO.File]::ReadAllText($path) }
function Write-Text([string]$path, [string]$text) { [IO.File]::WriteAllText($path, $text, [Text.UTF8Encoding]::new($false)) }

$packageJson = Join-Path $root 'launcher\package.json'
$current = ([regex]::Match((Read-Text $packageJson), '"version"\s*:\s*"([^"]+)"')).Groups[1].Value
if ($Next) {
    $parts = $current.Split('.')
    $Version = '{0}.{1}.28' -f [int]$parts[0], ([int]$parts[1] + 1)
}
if ($Version -notmatch '^\d+\.\d+\.28$') { throw "A versao do Sherex tem que terminar em .28 (pedida: '$Version')." }
if ($VodkaBase -notmatch '^\d+\.\d+\.\d+$') { throw "Base VODKA invalida: '$VodkaBase'." }
$VodkaBase = $VodkaBase.TrimStart('v')

# launcher/package.json
$t = Read-Text $packageJson
$t = [regex]::Replace($t, '("version"\s*:\s*")[^"]+(")', "`${1}$Version`${2}", 1)
Write-Text $packageJson $t

# launcher/src-tauri/Cargo.toml (the [package] version)
$cargo = Join-Path $root 'launcher\src-tauri\Cargo.toml'
$t = Read-Text $cargo
$t = [regex]::Replace($t, '(?m)^(name = "sherex-launcher"\r?\nversion = ")[^"]+(")', "`${1}$Version`${2}", 1)
Write-Text $cargo $t

# launcher/src-tauri/Cargo.lock (the sherex-launcher package)
$lock = Join-Path $root 'launcher\src-tauri\Cargo.lock'
$t = Read-Text $lock
$t = [regex]::Replace($t, '(name = "sherex-launcher"\r?\nversion = ")[^"]+(")', "`${1}$Version`${2}", 1)
Write-Text $lock $t

# launcher/src-tauri/tauri.conf.json (version and window title)
$conf = Join-Path $root 'launcher\src-tauri\tauri.conf.json'
$t = Read-Text $conf
$t = [regex]::Replace($t, '("version"\s*:\s*")[^"]+(")', "`${1}$Version`${2}", 1)
$t = [regex]::Replace($t, 'Sherex AMD \d+\.\d+\.\d+ \(base VODKA \d+\.\d+\.\d+\)', "Sherex AMD $Version (base VODKA $VodkaBase)")
Write-Text $conf $t

# launcher/src/main.ts (the VODKA base and the rail's label)
$main = Join-Path $root 'launcher\src\main.ts'
$t = Read-Text $main
$t = [regex]::Replace($t, "const VODKA_BASE = '[^']+'", "const VODKA_BASE = '$VodkaBase'")
$t = [regex]::Replace($t, 'Sherex v\d+\.\d+\.\d+</span>', "Sherex v$Version</span>")
Write-Text $main $t

# Every file must now carry it.
$checks = @(
    @($packageJson, "`"version`": `"$Version`""),
    @($cargo, "version = `"$Version`""),
    @($lock, "version = `"$Version`""),
    @($conf, "Sherex AMD $Version (base VODKA $VodkaBase)"),
    @($main, "const VODKA_BASE = '$VodkaBase'"),
    @($main, "Sherex v$Version</span>")
)
foreach ($c in $checks) {
    if (-not (Read-Text $c[0]).Contains($c[1])) { throw "Nao consegui gravar '$($c[1])' em $($c[0])." }
}
"Sherex AMD $Version (base VODKA $VodkaBase)"
