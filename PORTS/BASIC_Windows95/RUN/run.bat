@echo off
setlocal
cd /d "%~dp0.."
where qbasic.exe >nul 2>nul
if errorlevel 1 (
  echo QBASIC.EXE was not found.
  echo Install or copy a compatible 16-bit QBASIC interpreter and add it to PATH.
  exit /b 1
)
qbasic /run RES\WORK\cat.bas
endlocal
