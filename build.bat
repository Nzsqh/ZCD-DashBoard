@echo off
rem Builds the Windows installer. Needs Rust, Node.js 20+ and the Visual Studio C++ Build Tools.
cd /d "%~dp0"
where cargo >nul 2>nul || (echo Rust is missing: https://rustup.rs & pause & exit /b 1)
where npm >nul 2>nul || (echo Node.js is missing: https://nodejs.org & pause & exit /b 1)
pushd ui
call npm ci || (popd & pause & exit /b 1)
call npm run build || (popd & pause & exit /b 1)
popd
call ui\node_modules\.bin\tauri build || (pause & exit /b 1)
explorer target\release\bundle\nsis
