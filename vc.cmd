@echo off
rem Run a command inside the Visual Studio build environment:   vc cargo build --profile fast   /   vc cargo t
rem Needed on this machine: the VS installer lists no instances (vswhere finds nothing), so rustc and the cc crate
rem can't find MSVC by themselves, and Git's own link.exe shadows MSVC's. See docs/building.md.
call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul 2>nul
if errorlevel 1 (
  echo vc.cmd: vcvars64.bat not found or failed - is Visual Studio Build Tools 2022 installed?
  exit /b 1
)
cd /d "%~dp0"
%*
