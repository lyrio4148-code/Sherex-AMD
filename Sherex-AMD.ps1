# Sherex AMD - launcher. Acha o jogo sozinho, confere os arquivos e abre o motor (vodka.exe).
# Funciona no pacote do release (motor\vodka.exe) e no repositorio compilado (target\release\vodka.exe).
# Abra pelo JOGAR-Sherex-AMD.cmd. Opcoes:
#   -Jogo "C:\...\Game.exe"   usa esse executavel (ou a pasta dele) e guarda a escolha
#   -Escolher                 abre a janela para escolher o executavel de novo
#   -SoProcurar               so procura o jogo e confere os arquivos, sem abrir nada
param([string]$Jogo = '', [switch]$Escolher, [switch]$SoProcurar)
$ErrorActionPreference = 'Continue'
$versao = '0.28'
$tituloId = '7952987A'
$raiz = Split-Path -Parent $MyInvocation.MyCommand.Path
$base = Join-Path $env:LOCALAPPDATA 'sherex-amd'
$salvo = Join-Path $base 'jogo.txt'
New-Item -ItemType Directory -Force (Join-Path $base 'logs') | Out-Null

function Escreve([string]$texto, [string]$cor = 'Gray') { Write-Host " $texto" -ForegroundColor $cor }

Write-Host ''
Escreve "Sherex AMD $versao - motor da VODKA 0.4.14 + tradutor de shaders do larp AMD, para placas AMD" 'Cyan'
Write-Host ''

# --- onde esta o motor ------------------------------------------------------------------------------------
$motores = @(
    @{ Exe = (Join-Path $raiz 'motor\vodka.exe'); Shaders = (Join-Path $raiz 'motor\shader-replace-amd-wide') },
    @{ Exe = (Join-Path $raiz 'target\release\vodka.exe'); Shaders = (Join-Path $raiz 'target\shader-replace-amd-wide') }
)
$motor = $motores | Where-Object { Test-Path -LiteralPath $_.Exe } | Select-Object -First 1
if (-not $motor) {
    Escreve 'Nao achei o vodka.exe (nem motor\vodka.exe nem target\release\vodka.exe).' 'Red'
    Escreve 'Baixe o zip do release inteiro e extraia numa pasta, ou compile o repositorio (README.md).' 'Red'
    exit 1
}
$pastaMotor = Split-Path -Parent $motor.Exe

# --- o jogo -----------------------------------------------------------------------------------------------
# Uma pasta e a do jogo quando tem o MicrosoftGame.Config com o TitleId do GTA VI; o executavel e o que o
# config lista (game_scarlett_master.exe) ou, se tiver sido renomeado, o Game.exe.
function Exe-DaPasta([string]$pasta) {
    if (-not $pasta) { return $null }
    $cfg = Join-Path $pasta 'MicrosoftGame.Config'
    if (-not [IO.File]::Exists($cfg)) { return $null }
    try { $texto = [IO.File]::ReadAllText($cfg) } catch { return $null }
    if ($texto -notmatch "<TitleId>\s*$tituloId\s*</TitleId>") { return $null }
    $nomes = @([regex]::Matches($texto, '<Executable\s+Name="([^"]+)"') | ForEach-Object { $_.Groups[1].Value }) + @('Game.exe')
    foreach ($n in $nomes) {
        $exe = Join-Path $pasta $n
        if ([IO.File]::Exists($exe)) { return $exe }
    }
    return $null
}

function Exe-DeCaminho([string]$caminho) {
    if (-not $caminho) { return $null }
    $caminho = $caminho.Trim().Trim('"')
    if ([IO.Directory]::Exists($caminho)) { return (Exe-DaPasta $caminho) }
    if ([IO.File]::Exists($caminho)) {
        $achado = Exe-DaPasta (Split-Path -Parent $caminho)
        if ($achado) { return $caminho }
    }
    return $null
}

function Procura-Jogo {
    $pular = @('windows', 'program files', 'program files (x86)', 'programdata', '$recycle.bin', 'system volume information',
        'appdata', 'node_modules', '.git', 'target', 'windowsapps', 'recovery', 'perflogs', 'msocache', 'config.msi',
        'onedrivetemp', 'intel', 'amd', 'nvidia', 'drivers')
    $raizes = New-Object System.Collections.Generic.List[string]
    foreach ($p in @([Environment]::GetFolderPath('UserProfile'), (Join-Path $env:USERPROFILE 'Downloads'),
            [Environment]::GetFolderPath('Desktop'), [Environment]::GetFolderPath('MyDocuments'))) {
        if ($p -and [IO.Directory]::Exists($p) -and -not $raizes.Contains($p)) { $raizes.Add($p) }
    }
    foreach ($d in [IO.DriveInfo]::GetDrives()) {
        if ($d.DriveType -eq 'Fixed' -and $d.IsReady -and -not $raizes.Contains($d.RootDirectory.FullName)) { $raizes.Add($d.RootDirectory.FullName) }
    }
    $relogio = [Diagnostics.Stopwatch]::StartNew()
    $vistas = New-Object 'System.Collections.Generic.HashSet[string]' ([StringComparer]::OrdinalIgnoreCase)
    foreach ($r in $raizes) {
        Escreve "procurando em $r ..." 'DarkGray'
        $fila = New-Object 'System.Collections.Generic.Queue[object]'
        $fila.Enqueue(@($r, 0))
        while ($fila.Count -gt 0) {
            if ($relogio.Elapsed.TotalSeconds -gt 90) { return $null }
            $item = $fila.Dequeue(); $pasta = $item[0]; $nivel = $item[1]
            if (-not $vistas.Add($pasta)) { continue }
            $exe = Exe-DaPasta $pasta
            if ($exe) { return $exe }
            if ($nivel -ge 4) { continue }
            try { $filhas = [IO.Directory]::EnumerateDirectories($pasta) } catch { continue }
            try {
                foreach ($f in $filhas) {
                    $nome = [IO.Path]::GetFileName($f).ToLowerInvariant()
                    if ($pular -contains $nome -or $nome.StartsWith('.')) { continue }
                    $fila.Enqueue(@($f, ($nivel + 1)))
                }
            } catch { continue }
        }
    }
    return $null
}

function Escolhe-Jogo {
    Add-Type -AssemblyName System.Windows.Forms
    $d = New-Object System.Windows.Forms.OpenFileDialog
    $d.Title = 'Escolha o executavel do GTA VI (game_scarlett_master.exe ou Game.exe)'
    $d.Filter = 'Executavel do jogo (*.exe)|*.exe'
    if ($d.ShowDialog() -ne 'OK') { return $null }
    $exe = Exe-DeCaminho $d.FileName
    if (-not $exe) {
        Escreve 'Essa pasta nao tem o MicrosoftGame.Config do GTA VI (TitleId 7952987A) ao lado do exe.' 'Yellow'
        Escreve 'Escolha o exe que fica na pasta principal do jogo.' 'Yellow'
        return $null
    }
    return $exe
}

$exeJogo = $null
if ($Jogo) {
    $exeJogo = Exe-DeCaminho $Jogo
    if (-not $exeJogo) { Escreve "Nao e a pasta do GTA VI: $Jogo" 'Red'; exit 1 }
}
if (-not $exeJogo -and -not $Escolher -and [IO.File]::Exists($salvo)) {
    $exeJogo = Exe-DeCaminho ([IO.File]::ReadAllText($salvo))
}
if (-not $exeJogo -and -not $Escolher) {
    Escreve 'Procurando o jogo (ate 1 min e meio)...'
    $exeJogo = Procura-Jogo
}
if (-not $exeJogo) {
    Escreve 'Nao achei sozinho: escolha o executavel do jogo na janela que vai abrir.' 'Yellow'
    $exeJogo = Escolhe-Jogo
}
if (-not $exeJogo) { Escreve 'Sem o jogo, nada aberto.' 'Red'; exit 1 }
[IO.File]::WriteAllText($salvo, $exeJogo)
Escreve "Jogo: $exeJogo" 'Green'

# --- conferencias -----------------------------------------------------------------------------------------
$falta = @()
$d3d = Join-Path $pastaMotor 'D3D12\D3D12Core.dll'
if (-not (Test-Path -LiteralPath $d3d)) { $falta += 'D3D12\D3D12Core.dll (Microsoft Agility SDK 1.621.0)' }
elseif ((Get-Item -LiteralPath $d3d).VersionInfo.FileVersion -notmatch '^1\.621\.') {
    $falta += "D3D12\D3D12Core.dll na versao 1.621 (esta e a $((Get-Item -LiteralPath $d3d).VersionInfo.FileVersion))"
}
foreach ($f in 'amd_fidelityfx_loader_dx12.dll', 'amd_fidelityfx_upscaler_dx12.dll', 'amd_fidelityfx_framegeneration_dx12.dll') {
    if (-not (Test-Path -LiteralPath (Join-Path $pastaMotor "fsr\$f"))) { $falta += "fsr\$f (AMD FidelityFX SDK 2.4.0)" }
}
$nShaders = @(Get-ChildItem -LiteralPath $motor.Shaders -Filter '*.dxil' -ErrorAction SilentlyContinue).Count
if ($nShaders -lt 87) { $falta += "shader-replace-amd-wide com os 87 shaders (tem $nShaders)" }
if ($falta.Count -gt 0) {
    Escreve 'Faltam arquivos ao lado do vodka.exe:' 'Red'
    $falta | ForEach-Object { Escreve "  - $_" 'Red' }
    exit 1
}
Escreve 'Arquivos do motor: ok' 'Green'

$placa = @(Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | Where-Object { $_.Name -match 'Radeon|AMD' })
if ($placa.Count -eq 0) { Escreve 'Atencao: nao achei placa AMD. O Sherex AMD e feito para AMD (na NVIDIA use a VODKA original).' 'Yellow' }
$horas = [int]((Get-Date) - (Get-CimInstance Win32_OperatingSystem).LastBootUpTime).TotalHours
if ($horas -ge 12) { Escreve "Atencao: o PC esta ligado ha $horas horas. Reiniciar antes de jogar ajuda (use Reiniciar, nao Desligar)." 'Yellow' }
$abertos = @(Get-Process msedge, chrome, firefox, opera, brave, Discord -ErrorAction SilentlyContinue | Select-Object -ExpandProperty ProcessName -Unique)
if ($abertos.Count -gt 0) { Escreve ("Atencao: abertos agora: " + ($abertos -join ', ') + '. Eles tiram memoria da placa: feche antes de jogar.') 'Yellow' }
$limite = [math]::Round((Get-CimInstance Win32_OperatingSystem).TotalVirtualMemorySize / 1MB, 1)
if ($limite -lt 32) { Escreve "Atencao: memoria virtual do Windows em $limite GB. O jogo usa ~30 GB: aumente o arquivo de paginacao." 'Yellow' }

if ($SoProcurar) { Escreve 'So procurar: nada aberto.' 'Cyan'; exit 0 }

# --- abrir -----------------------------------------------------------------------------------------------
$env:LARP_DATA_DIR = Join-Path $base 'data'
$env:LARP_CACHE_DIR = Join-Path $base 'cache'
$env:LARP_SHADER_REPLACE = $motor.Shaders
$env:LARP_FSR_PATH = Join-Path $pastaMotor 'fsr'
$env:LARP_FSR_VERSION = '4'
$env:LARP_NO_MODS = '1'
$env:LARP_KEPT_MIPS_MB = '256'
$env:LARP_SEND_AS_PREPARED = '0'
$env:LARP_RT_FAST_TRACE = '0'
$env:LARP_ALIAS_DIRECT = '0'
$env:LARP_PLACE_MOVE = '0'
$env:LARP_RT_HOLD_FRAMES = '300'
$carimbo = Get-Date -Format 'yyyyMMdd-HHmmss'
$log = Join-Path $base "logs\sherex-amd-$carimbo.log"
Write-Host ''
Escreve 'F10 = menu (resolucao, FSR, detalhe; fica salvo).  F9 = desempenho.' 'Cyan'
Escreve 'A 1a abertura compila os pipelines no menu (pode passar de meia hora): espere, feche pelo X e abra de novo.' 'Cyan'
Escreve "Save, cache e log: $base" 'Cyan'
Escreve "Log desta partida: $log" 'Cyan'
Write-Host ''
# (cmd /c tira a primeira e a ultima aspas da linha quando ela comeca com aspas: a linha inteira vai entre aspas a mais)
$linha = "`"`"$($motor.Exe)`" run `"$exeJogo`" --execute --console series-s --stream-budget=2500 > `"$log`" 2>&1`""
$p = Start-Process cmd.exe -ArgumentList "/c $linha" -WorkingDirectory $pastaMotor -WindowStyle Hidden -PassThru
$null = $p.Handle  # (guarda o processo: sem isso o ExitCode pode vir vazio)
$p.WaitForExit()
$codigo = $p.ExitCode
$texto = (Get-Content -LiteralPath $log -Tail 400 -ErrorAction SilentlyContinue) -join "`n"
if ($texto -match '0x887A000[56]') {
    Escreve 'A placa caiu (device removed). REINICIE O PC antes de abrir de novo.' 'Red'
    Escreve "Se for pedir ajuda, mande o log: $log" 'Red'
} elseif ($codigo -ne 0) {
    Escreve "O jogo saiu com o codigo $codigo. Se for pedir ajuda, mande o log: $log" 'Yellow'
} else {
    Escreve 'O jogo fechou normalmente.' 'Green'
}
