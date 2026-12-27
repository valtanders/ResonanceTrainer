@echo off
setlocal
cd /d "%~dp0"
where cargo >nul 2>nul
if errorlevel 1 (
  echo Falta Rust y Cargo. Instalalos desde https://rustup.rs/
  pause
  exit /b 1
)
echo Verificando el target Windows x64...
rustup target add x86_64-pc-windows-msvc
if errorlevel 1 goto error
echo Ejecutando pruebas unitarias...
cargo test --target x86_64-pc-windows-msvc
if errorlevel 1 goto error
echo Compilando trainer de 64 bits...
cargo build --release --target x86_64-pc-windows-msvc
if errorlevel 1 goto error
copy /Y "target\x86_64-pc-windows-msvc\release\resonance-trainer.exe" "ResonanceTrainer.exe" >nul
if errorlevel 1 goto error
echo Listo: "%cd%\ResonanceTrainer.exe"
pause
exit /b 0
:error
echo No se pudo compilar. Copia el mensaje de error en el chat.
pause
exit /b 1
