@echo off
setlocal
cd /d "%~dp0"
"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe" -NoProfile -ExecutionPolicy Bypass -File "%~dp0tools\start.ps1" -Check
set "rc=%errorlevel%"
if not "%rc%"=="0" echo Check the message above and read RECOVERY.md before retrying.
pause
exit /b %rc%
