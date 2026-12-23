@echo off
setlocal
title Youby Client Build
cd /d "%~dp0"

if not exist "Cargo.toml" (
    echo [ERROR] Cargo.toml not found. Put build.bat inside the youby-client folder.
    goto :fail
)

set "PATH=%PATH%;%USERPROFILE%\.cargo\bin"
where cargo >nul 2>nul
if errorlevel 1 (
    echo [ERROR] Rust is not installed. Get it from https://rustup.rs
    goto :fail
)

echo Building Youby Client... the first build takes a while.
cargo build --release
if errorlevel 1 goto :fail

if not exist "dist" mkdir "dist"
copy /y "target\release\youby-client.exe" "dist\youby-client.exe" >nul
if errorlevel 1 (
    echo [ERROR] Could not copy youby-client.exe. Close Youby Client if it is running.
    goto :fail
)

echo.
echo [OK] Done: %~dp0dist\youby-client.exe
pause
exit /b 0

:fail
echo.
echo [FAILED] Build did not finish.
pause
exit /b 1
