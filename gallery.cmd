@echo off
rem Run the Bisque gallery: every component with its variants, side by side.
rem It builds into its own folder (target\gallery), so it never waits on, or locks, other builds.
rem   gallery            build if needed and run
rem   gallery --release  the same, optimized (slower to build, smoother to use)
setlocal
set CARGO_TARGET_DIR=%~dp0target\gallery
if /i "%~1"=="--release" (
  call "%~dp0vc.cmd" cargo run -p bisque-gallery --release
) else (
  call "%~dp0vc.cmd" cargo run -p bisque-gallery --profile fast
)
