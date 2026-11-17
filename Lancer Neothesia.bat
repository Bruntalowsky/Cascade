@echo off
rem Lance Neothesia (binaire release) depuis le dossier racine du projet.
if not exist "%~dp0target\release\neothesia.exe" (
    echo Binaire introuvable. Construisez d'abord :
    echo   ^& "%USERPROFILE%\.cargo\bin\cargo" build --release -p neothesia
    exit /b 1
)
start "" /D "%~dp0" "%~dp0target\release\neothesia.exe"
