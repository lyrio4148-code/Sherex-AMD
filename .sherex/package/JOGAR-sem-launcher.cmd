@echo off
rem Sherex AMD {VERSION} (base VODKA {VODKA}): abre o jogo direto, sem o launcher, com a configuracao testada na AMD.
rem Uso: JOGAR-sem-launcher.cmd "C:\caminho\da\pasta\do\jogo"   (a pasta que tem o game_scarlett_master.exe)
rem Sem argumento: usa a pasta guardada em jogo.txt (criada na primeira vez).
setlocal
set "RAIZ=%~dp0"
set "JOGO=%~1"
if "%JOGO%"=="" if exist "%RAIZ%jogo.txt" set /p JOGO=<"%RAIZ%jogo.txt"
if "%JOGO%"=="" (
  echo  Diga a pasta do jogo:  JOGAR-sem-launcher.cmd "D:\...\pasta do jogo"
  pause
  exit /b 1
)
if not exist "%JOGO%\game_scarlett_master.exe" (
  echo  Nao achei game_scarlett_master.exe em "%JOGO%".
  pause
  exit /b 1
)
> "%RAIZ%jogo.txt" echo %JOGO%
set "BASE=%LOCALAPPDATA%\sherex-amd"
if not exist "%BASE%\logs" mkdir "%BASE%\logs"
set "LARP_DATA_DIR=%BASE%\data"
set "LARP_CACHE_DIR=%BASE%\cache"
set "LARP_GAME_DIR=%JOGO%"
set "LARP_SHADER_REPLACE=%RAIZ%shader-replace-amd-wide"
set "LARP_FSR_PATH=%RAIZ%fsr"
set "LARP_XESS_PATH=%RAIZ%xess"
set "LARP_FSR_VERSION=4"
set "LARP_NO_MODS=1"
set "LARP_KEPT_MIPS_MB=256"
rem VRAM por parte no log a cada 10 s.
set "LARP_MEM_LOG=1"
set "LARP_SEND_AS_PREPARED=0"
set "LARP_RT_FAST_TRACE=0"
set "LARP_ALIAS_DIRECT=0"
set "LARP_PLACE_MOVE=0"
set "LARP_ASYNC_COMPUTE=0"
set "LARP_DEFER_LISTS=1"
set "LARP_RT_HOLD_FRAMES=300"
rem Controle no slot do jogador (teclado e mouse desligados no jogo). Troque para 1 para jogar no teclado.
set "LARP_MNK=0"
for /f %%i in ('powershell -NoProfile -Command "Get-Date -Format yyyyMMdd-HHmmss"') do set "CARIMBO=%%i"
set "LOG=%BASE%\logs\sherex-amd-%CARIMBO%.log"
echo  Sherex AMD {VERSION} (base VODKA {VODKA}).  F10 = menu.  F9 = desempenho.
echo  Log: %LOG%
cd /d "%RAIZ%"
"%RAIZ%vodka.exe" run "%JOGO%\game_scarlett_master.exe" --execute --console series-s --stream-budget 2500 -- -skipToIIS > "%LOG%" 2>&1
echo  Saiu com o codigo %ERRORLEVEL%.
pause
