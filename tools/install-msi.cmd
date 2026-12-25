@echo off
setlocal
set MSI=%~1
set LOG=%~2
msiexec /i "%MSI%" /qn /l*v "%LOG%"
echo msiexec_exit=%ERRORLEVEL%
