@echo off
rem Lance Cascade (binaire release) depuis le dossier racine du projet.
if not exist "%~dp0target\release\cascade.exe" (
    echo Binaire introuvable. Construisez d'abord :
    echo   ^& "%USERPROFILE%\.cargo\bin\cargo" build --release -p cascade
    exit /b 1
)
start "" /D "%~dp0" "%~dp0target\release\cascade.exe"
