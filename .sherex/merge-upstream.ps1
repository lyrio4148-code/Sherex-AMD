# Sherex AMD: brings one VODKA release's changes onto the Sherex sources, keeping every Sherex
# change (the AMD translator, the AMD shaders, the AMD safeguards, the launcher).
#
#   .sherex\merge-upstream.ps1 -From v0.5.2 -To v0.5.3
#
# It fetches both tags from skuza-oss/vodka and applies the difference between them with a
# three-way merge (git apply --3way). VODKA's .github/ and scripts/ (its CI and its NVIDIA
# packaging) and the launcher's version files (Sherex has its own version) are left out.
#
# Exit codes: 0 applied cleanly (staged, not committed); 2 conflicts (the files are listed, the
# tree is left with the conflict markers for a person to resolve); 3 the release needs a person
# for another reason (it changes the Agility SDK the engine asks for, whose DLLs ship in the
# package); 4 nothing to apply.
param(
    [Parameter(Mandatory = $true)][string]$From,
    [Parameter(Mandatory = $true)][string]$To,
    [string]$Upstream = 'https://github.com/skuza-oss/vodka.git'
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

function Invoke-Git([Parameter(ValueFromRemainingArguments = $true)][string[]]$GitArgs) {
    & git.exe @GitArgs
    if ($LASTEXITCODE -ne 0) { throw "git $($GitArgs -join ' ') saiu com $LASTEXITCODE" }
}

Invoke-Git fetch --no-tags --quiet $Upstream "+refs/tags/${From}:refs/sherex-upstream/from" "+refs/tags/${To}:refs/sherex-upstream/to"

$exclude = @(
    ':(exclude).github',
    ':(exclude)scripts',
    # Taken whole from VODKA below: its change log, and its README (README-VODKA.md here; the
    # README.md of this repository is Sherex's).
    ':(exclude)CHANGELOG.md',
    ':(exclude)README.md',
    ':(exclude)launcher/package.json',
    ':(exclude)launcher/src-tauri/Cargo.toml',
    ':(exclude)launcher/src-tauri/Cargo.lock',
    ':(exclude)launcher/src-tauri/tauri.conf.json'
)
$changed = & git diff --name-only refs/sherex-upstream/from refs/sherex-upstream/to -- . @exclude
if (-not $changed) { "Nada da VODKA $To para aplicar."; exit 4 }
"VODKA $From -> ${To}: $(@($changed).Count) arquivo(s)"

# The engine asks for one Agility SDK version (apps/larp/src/agility.rs); its DLLs come in the
# package from the previous release, so a release that moves it needs a person.
$agility = & git diff refs/sherex-upstream/from refs/sherex-upstream/to -- apps/larp/src/agility.rs
if ($agility) { "A VODKA $To muda a versao do Agility SDK (apps/larp/src/agility.rs): precisa de revisao."; exit 3 }

$patch = Join-Path ([IO.Path]::GetTempPath()) "sherex-vodka-$To.patch"
& git diff --binary --full-index --output="$patch" refs/sherex-upstream/from refs/sherex-upstream/to -- . @exclude
if ($LASTEXITCODE -ne 0) { throw 'git diff falhou' }

# (cmd keeps git's messages on stderr from stopping a Windows PowerShell 5.1 script.)
$ErrorActionPreference = 'Continue'
cmd /c "git apply --3way --index --whitespace=nowarn `"$patch`" 2>&1" | ForEach-Object { "  $_" }
$applied = $LASTEXITCODE
$ErrorActionPreference = 'Stop'

foreach ($pair in @(@('CHANGELOG.md', 'CHANGELOG.md'), @('README.md', 'README-VODKA.md'))) {
    $text = & git show "refs/sherex-upstream/to:$($pair[0])"
    if ($LASTEXITCODE -eq 0) {
        [IO.File]::WriteAllText((Join-Path $root $pair[1]), (($text -join "`n") + "`n"), [Text.UTF8Encoding]::new($false))
        & git add -- $pair[1]
    }
}
$conflicts = & git diff --name-only --diff-filter=U
if ($applied -ne 0 -or $conflicts) {
    "CONFLITOS ao aplicar a VODKA ${To}:"
    $conflicts | ForEach-Object { "  $_" }
    exit 2
}
"VODKA $To aplicada sem conflitos (alteracoes no indice, sem commit)."
exit 0
