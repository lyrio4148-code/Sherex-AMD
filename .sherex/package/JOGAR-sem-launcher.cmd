@echo off
rem Sherex AMD {VERSION} (base VODKA {VODKA}): abre o jogo direto, sem o launcher, com a configuracao testada na AMD.
rem Uso: JOGAR-sem-launcher.cmd "C:\caminho\da\pasta\do\jogo"   (a pasta que tem o game_scarlett_master.exe)
rem Sem argumento: usa a pasta guardada em jogo.txt, senao a pasta do jogo que o launcher usa, senao pergunta.
setlocal EnableExtensions
title Sherex AMD {VERSION} - sem launcher
set "RAIZ=%~dp0"
cd /d "%RAIZ%"

if not exist "%RAIZ%vodka.exe" (
  echo.
  echo  Nao achei o vodka.exe ao lado deste arquivo.
  echo  Extraia o pacote do Sherex inteiro numa pasta ^(nao abra de dentro do zip^) e rode de la.
  echo.
  pause
  exit /b 1
)

set "JOGO=%~1"
if not defined JOGO if exist "%RAIZ%jogo.txt" set /p JOGO=<"%RAIZ%jogo.txt"
if not defined JOGO call :launcher_jogo
:pergunta
if defined JOGO if exist "%JOGO%\game_scarlett_master.exe" goto achou
if defined JOGO echo.
if defined JOGO echo  Nao achei game_scarlett_master.exe em "%JOGO%".
echo.
echo  Cole ou arraste aqui a pasta do jogo (a que tem o game_scarlett_master.exe) e aperte Enter:
set "JOGO="
set /p JOGO= Pasta:
if not defined JOGO goto pergunta
set "JOGO=%JOGO:"=%"
goto pergunta

:achou
> "%RAIZ%jogo.txt" echo %JOGO%
set "BASE=%LOCALAPPDATA%\sherex-amd"
if not exist "%BASE%\logs" mkdir "%BASE%\logs"
set "LARP_DATA_DIR=%BASE%\data"
set "LARP_CACHE_DIR=%BASE%\cache"
set "LARP_GAME_DIR=%JOGO%"
set "LARP_SHADER_REPLACE=%RAIZ%shader-replace-amd-wide"
set "LARP_FSR_PATH=%RAIZ%fsr"
set "LARP_XESS_PATH=%RAIZ%xess"
set "LARP_DLSS_PATH=%RAIZ%dlss"
set "LARP_FSR_VERSION=4"
set "LARP_NO_MODS=1"
set "LARP_LOG=info"
rem Resolucao de outro formato que o monitor: a imagem estica e cobre o monitor inteiro, sem bordas pretas.
set "LARP_BORDERLESS_STRETCH=1"
set "LARP_KEPT_MIPS_MB=256"
rem VRAM por parte no log a cada 10 s.
set "LARP_MEM_LOG=1"
rem Igual ao launcher: os pipelines que a preparacao e o jogo fizeram valem aqui tambem.
set "LARP_RT=hardware"
set "LARP_LAZY_PIPELINES=0"
set "LARP_ULTRAWIDE=0"
set "LARP_SUBRENDER_WORKERS=8"
rem Envio enquanto prepara: +1,5 fps (A/B numa RX 6600).
set "LARP_SEND_AS_PREPARED=1"
set "LARP_SEND_AS_PREPARED_MIN_WEIGHT=256"
set "LARP_RT_FAST_TRACE=0"
set "LARP_ALIAS_DIRECT=0"
set "LARP_PLACE_MOVE=0"
set "LARP_ASYNC_COMPUTE=0"
set "LARP_DEFER_LISTS=1"
set "LARP_RT_HOLD_FRAMES=300"
rem Placa de 8 GB: o alias pool sem prioridade alta.
set "LARP_RESIDENCY_ALIAS_POOL=0"
rem Economia de VRAM: tire o "rem" da linha abaixo so se a placa estourar a VRAM (pode voltar o brilho colorido em vidros e carros).
rem set "LARP_ALIAS_OVERLAP_LIMIT=0"
set "LARP_ANTILAG=1"
rem Controle no slot do jogador (teclado e mouse desligados no jogo). Troque para 1 para jogar no teclado.
set "LARP_MNK=0"
rem Para desligar o ray tracing no jogo inteiro (mais FPS, luz mais simples), tire o "rem" da linha abaixo.
rem set "LARP_RT=off"
set "CARIMBO="
for /f %%i in ('powershell -NoProfile -Command "Get-Date -Format yyyyMMdd-HHmmss"') do set "CARIMBO=%%i"
if not defined CARIMBO set "CARIMBO=sem-data"
set "LOG=%BASE%\logs\sherex-amd-%CARIMBO%.log"
echo.
echo  Sherex AMD {VERSION} (base VODKA {VODKA}).  F10 = menu.  F9 = desempenho.
echo  Jogo: "%JOGO%"
echo  Log:  "%LOG%"
echo  Deixe esta janela aberta enquanto joga.
"%RAIZ%vodka.exe" run "%JOGO%\game_scarlett_master.exe" --execute --console series-s --stream-budget 2500 -- -skipToIIS > "%LOG%" 2>&1
set "SAIDA=%ERRORLEVEL%"
echo.
echo  O jogo fechou (codigo %SAIDA%).
rem A causa do crash: as ultimas linhas do log sem o envio do relatorio, o crashes.log do jogo e a causa provavel.
if not "%SAIDA%"=="0" powershell -NoProfile -EncodedCommand {DIAG}
echo.
pause
exit /b %SAIDA%

:launcher_jogo
rem A pasta do jogo que o launcher guardou (ao lado do launcher, ou na pasta de configuracao dele).
for /f "usebackq delims=" %%p in (`powershell -NoProfile -Command "foreach($f in @((Join-Path $env:RAIZ 'launcher-config.json'), (Join-Path $env:APPDATA 'app.sherex.amd\launcher-config.json'))){ if(Test-Path -LiteralPath $f){ try { $d=(Get-Content -LiteralPath $f -Raw | ConvertFrom-Json).paths.gameDir; if($d){ $d; break } } catch {} } }"`) do set "JOGO=%%p"
exit /b 0
