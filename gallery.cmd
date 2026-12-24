@echo off
rem Run the Bisque gallery: every component with its variants, side by side.
rem   gallery            download the newest one GitHub built from main, and run it (nothing is compiled)
rem   gallery --offline  run the one downloaded last
rem   gallery --build    build what is checked out here and run that (needs Rust; into target\gallery)
setlocal
set "DIR=%~dp0target\gallery-download"
set "EXE=%DIR%\bisque-gallery.exe"
set "URL=https://github.com/sidekickbrowserteam/bisque/releases/download/gallery-latest/bisque-gallery-windows.exe"
if /i "%~1"=="--build" goto build
if /i "%~1"=="--offline" goto run
if not exist "%DIR%" mkdir "%DIR%"
curl.exe -fsSL --retry 2 -o "%EXE%.new" "%URL%"
if errorlevel 1 (
  echo gallery: the download failed.
  del "%EXE%.new" 2>nul
) else (
  move /y "%EXE%.new" "%EXE%" >nul || echo gallery: close the gallery that is running to get the new one.
)
:run
if not exist "%EXE%" (
  echo gallery: nothing downloaded yet. Try again with a connection, or: gallery --build
  exit /b 1
)
start "" "%EXE%"
exit /b 0
:build
set CARGO_TARGET_DIR=%~dp0target\gallery
call "%~dp0vc.cmd" cargo run -p bisque-gallery --profile fast
