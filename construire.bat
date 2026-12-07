@echo off
rem Construit l'installeur Windows. Il faut Rust, Node.js et les Build Tools Visual Studio (C++).
cd /d "%~dp0"
where cargo >nul 2>nul || (echo Rust manque : https://rustup.rs & pause & exit /b 1)
where npm >nul 2>nul || (echo Node.js manque : https://nodejs.org & pause & exit /b 1)
pushd ui
call npm ci || (popd & pause & exit /b 1)
call npm run build || (popd & pause & exit /b 1)
popd
call ui\node_modules\.bin\tauri build || (pause & exit /b 1)
explorer target\release\bundle\nsis
