@echo off
setlocal
title Building quietwin.exe

echo ==============================================
echo   quietwin — Windows Release Builder
echo ==============================================
echo.

where cargo >nul 2>nul
if %errorlevel% neq 0 (
    echo [!] Rust ^(cargo^) is not installed on this PC yet.
    echo.
    where winget >nul 2>nul
    if %errorlevel% equ 0 (
        echo Installing Rustup via winget...
        winget install --id Rustlang.Rustup -e --accept-source-agreements --accept-package-agreements
        echo.
        echo Finish the Rust installer, close this window, and double-click build.bat again.
        pause
        exit /b 1
    ) else (
        echo Download and install Rust from: https://rustup.rs/
        echo ^(Choose option 1 for the MSVC toolchain, including Visual Studio Build Tools.^)
        echo Then close this window and double-click build.bat again.
        start "" "https://rustup.rs/"
        pause
        exit /b 1
    )
)

REM Check whether Visual Studio C++ Build Tools ^(link.exe^) are installed
set "HAS_MSVC=0"
where link.exe >nul 2>nul && set "HAS_MSVC=1"
if exist "%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" (
    "%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe" -latest -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath >nul 2>nul
    if %errorlevel% equ 0 set "HAS_MSVC=1"
)

if "%HAS_MSVC%"=="0" (
    echo [!] Missing MSVC linker ^(link.exe^). Visual Studio C++ Build Tools are required to compile Rust on Windows.
    echo.
    where winget >nul 2>nul
    if %errorlevel% equ 0 (
        echo Installing Visual Studio 2022 Build Tools ^(Desktop development with C++^)...
        echo This is a ~2-4 GB Microsoft download and may take a few minutes.
        echo.
        winget install --id Microsoft.VisualStudio.2022.BuildTools -e --accept-source-agreements --accept-package-agreements --override "--passive --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
        if %errorlevel% neq 0 (
            echo.
            echo [X] Automatic install failed or was cancelled.
            echo     Install manually from: https://visualstudio.microsoft.com/visual-cpp-build-tools/
            echo     and check "Desktop development with C++".
            pause
            exit /b 1
        )
        echo.
        echo [OK] Build Tools installed! Close this window and double-click build.bat again.
        pause
        exit /b 0
    ) else (
        echo Download Build Tools from: https://visualstudio.microsoft.com/visual-cpp-build-tools/
        echo Check "Desktop development with C++", finish install, then re-run build.bat.
        start "" "https://visualstudio.microsoft.com/visual-cpp-build-tools/"
        pause
        exit /b 1
    )
)

echo [1/2] Compiling release binary ^(first build takes 1-3 minutes^)...
cargo build --release
if %errorlevel% neq 0 (
    echo.
    echo [X] Build failed. Check the error output above.
    pause
    exit /b 1
)

echo.
echo [2/2] Copying quietwin.exe to project folder...
copy /Y "target\release\quietwin.exe" "quietwin.exe" >nul
echo.
echo Done! Your executable is ready: %CD%\quietwin.exe
explorer /select,"%CD%\quietwin.exe"
pause
