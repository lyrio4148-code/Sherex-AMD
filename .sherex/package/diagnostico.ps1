$ErrorActionPreference='SilentlyContinue'
Write-Host ' Ultimas linhas do log (sem o envio do relatorio):'
Get-Content -LiteralPath $env:LOG | Where-Object { $_ -notmatch 'BacktraceBreakpad|http_upload' } | Select-Object -Last 12 | ForEach-Object { Write-Host "   $_" }
$c = Join-Path $env:LARP_DATA_DIR '7952987A\crashes.log'
$t = ''
if ((Test-Path -LiteralPath $c) -and ((Get-Date) - (Get-Item -LiteralPath $c).LastWriteTime).TotalMinutes -lt 5) {
  $t = (Get-Content -LiteralPath $c | Select-Object -Last 24) -join "`n"
  Write-Host ''
  Write-Host " crashes.log ($c):"
  $t -split "`n" | Select-Object -Last 10 | ForEach-Object { Write-Host "   $_" }
}
$all = ($t + "`n" + ((Get-Content -LiteralPath $env:LOG -Tail 400) -join "`n")).ToLower()
$m = ''
if ($all -match '\+0x19f4f58|os error 1455|paging file') { $m = 'Faltou memoria virtual do Windows (arquivo de paginacao). Deixe o arquivo de paginacao "Gerenciado pelo sistema" com 20 GB livres no disco, feche navegador e programas pesados e abra de novo.' }
elseif ($all -match '\+0x2237178|\+0x2237320') { $m = 'Falta ou esta corrompido o appdata0.rpf: o game_scarlett_master.exe tem que estar na mesma pasta dos arquivos .rpf do jogo.' }
elseif ($all -match '\+0x3e42541') { $m = 'Falta o arquivo data\ttdb\graphics\ttdb_graphics.ttpf na pasta do jogo: confira os arquivos do jogo.' }
elseif ($all -match '\+0x1ce6e13|\+0x29defb1') { $m = 'Um arquivo .rpf do jogo esta corrompido ou incompleto: copie os arquivos do jogo de novo.' }
elseif ($all -match '\+0x2219650') { $m = 'O Series S nao aceita o upscaler em Nativo/DLAA: use Qualidade ou Desempenho.' }
elseif ($all -match '\+0x2215c35|\+0x23cf683') { $m = 'O jogo ficou mais de 30 s compilando shaders na primeira vez: abra de novo (o que ja compilou fica salvo).' }
elseif ($all -match 'enhanced barriers') { $m = 'A placa ou o driver nao tem as barreiras do DirectX 12 que o Sherex precisa: atualize o driver AMD Adrenalin.' }
if (-not (Test-Path -LiteralPath (Join-Path $env:JOGO 'appdata0.rpf'))) { $m = "Nao achei o appdata0.rpf em `"$env:JOGO`": escolha a pasta que tem o game_scarlett_master.exe junto com os arquivos .rpf." }
Write-Host ''
if ($m) { Write-Host " Provavel causa: $m" -ForegroundColor Yellow }
else { Write-Host ' Causa nao reconhecida. Mande para o suporte estes 2 arquivos:' -ForegroundColor Yellow; Write-Host "   $env:LOG"; Write-Host "   $c" }
