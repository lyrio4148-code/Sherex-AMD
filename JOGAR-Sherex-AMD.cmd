@echo off
rem Sherex AMD: abre o launcher (Sherex-AMD.ps1), que acha o jogo sozinho, confere os arquivos e abre o motor.
rem Para escolher o jogo de novo: JOGAR-Sherex-AMD.cmd -Escolher
powershell -NoProfile -STA -ExecutionPolicy Bypass -File "%~dp0Sherex-AMD.ps1" %*
echo.
pause
