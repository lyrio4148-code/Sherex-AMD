@echo off
rem Sherex AMD: VODKA 0.4.14 (motor) + tradutor de shaders do larp AMD, para placas AMD de 8 GB (feito e jogado numa RX 6600).
rem Uso: jogar-sherex-amd.cmd "C:\caminho\do\jogo\Game.exe"   (ou defina SHEREX_GAME antes)
rem Antes: compile (README.md) e ponha D3D12\D3D12Core.dll (Agility SDK 1.621.0) e fsr\*.dll (FidelityFX SDK 2.4.0) ao lado
rem do vodka.exe, em target\release. Save, cache e log ficam em %LOCALAPPDATA%\sherex-amd (fora da pasta do codigo).
setlocal
set "RAIZ=%~dp0"
set "LARP_HOME=%RAIZ%target\release"
set "JOGO=%~1"
if "%JOGO%"=="" set "JOGO=%SHEREX_GAME%"
if "%JOGO%"=="" (
  echo  Diga onde esta o Game.exe: jogar-sherex-amd.cmd "C:\...\Game.exe"  ou  set SHEREX_GAME=C:\...\Game.exe
  pause
  exit /b 1
)
if not exist "%JOGO%" (
  echo  Nao achei o jogo em "%JOGO%".
  pause
  exit /b 1
)
if not exist "%LARP_HOME%\vodka.exe" (
  echo  Falta o vodka.exe em %LARP_HOME%: compile primeiro (README.md).
  pause
  exit /b 1
)
if not exist "%LARP_HOME%\D3D12\D3D12Core.dll" (
  echo  Falta %LARP_HOME%\D3D12\D3D12Core.dll (Microsoft Direct3D 12 Agility SDK 1.621.0, README.md).
  pause
  exit /b 1
)
if not exist "%RAIZ%target\shader-replace-amd-wide" (
  echo  Falta target\shader-replace-amd-wide: o build gera essa pasta (README.md).
  pause
  exit /b 1
)
set "BASE=%LOCALAPPDATA%\sherex-amd"
set "LARP_DATA_DIR=%BASE%\data"
set "LARP_CACHE_DIR=%BASE%\cache"
if not exist "%BASE%\logs" mkdir "%BASE%\logs"
rem Os shaders de substituicao do larp AMD compilados para a tabela de descritores da AMD (2.097.152): a correcao da trava.
set "LARP_SHADER_REPLACE=%RAIZ%target\shader-replace-amd-wide"
rem FSR 4.1.2 (FidelityFX SDK 2.4.0) em vez do FSR 3.1 que o runtime escolheria numa RX 6000.
set "LARP_FSR_PATH=%LARP_HOME%\fsr"
set "LARP_FSR_VERSION=4"
set "LARP_NO_MODS=1"
set "LARP_KEPT_MIPS_MB=256"
rem Funcoes da VODKA que mudam o trabalho da placa, desligadas na configuracao testada na AMD.
set "LARP_SEND_AS_PREPARED=0"
set "LARP_RT_FAST_TRACE=0"
set "LARP_ALIAS_DIRECT=0"
set "LARP_PLACE_MOVE=0"
rem Ray tracing segurado nos primeiros 300 quadros de cada entrada no mundo (as AMD travavam ali).
set "LARP_RT_HOLD_FRAMES=300"
for /f %%i in ('powershell -NoProfile -Command "Get-Date -Format yyyyMMdd-HHmmss"') do set "CARIMBO=%%i"
set "LOG=%BASE%\logs\sherex-amd-%CARIMBO%.log"
echo.
echo  Sherex AMD - VODKA 0.4.14 (motor) + tradutor do larp AMD.  F10 = menu.  F9 = desempenho.
echo  A 1a abertura compila os pipelines no menu (pode levar mais de meia hora): espere, feche pelo X e abra de novo.
echo  Se a placa cair (device removed), reinicie o PC antes de abrir de novo.
echo  Log: %LOG%
"%LARP_HOME%\vodka.exe" run "%JOGO%" --execute --console series-s --stream-budget=2500 > "%LOG%" 2>&1
echo  Saiu com o codigo %ERRORLEVEL%.
pause
