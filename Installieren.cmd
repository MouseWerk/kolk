@echo off
setlocal
if not exist "%~dp0scripts\ki.ps1" (
  echo Bitte die ZIP-Datei zuerst entpacken: Rechtsklick, "Alle extrahieren".
  pause
  exit /b 1
)
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\ki.ps1" installieren %*
if errorlevel 1 pause
