@echo off
setlocal
cd /d "%~dp0"
set "CARGO_PROFILE_RELEASE_LTO=false"
set "CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16"
set "CARGO_PROFILE_RELEASE_OPT_LEVEL=2"
set "CARGO_TARGET_DIR=%CD%\target"
if not exist dist mkdir dist
call Build-Manager.cmd || exit /b 1
cargo build --manifest-path cat-cursor-main\Cargo.toml --locked --release --features eco -p cat-app || exit /b 1
copy /Y target\release\cat-cursor.exe dist\PetCursor.exe || exit /b 1
pushd smooth
cargo build --locked --release -p smooth-shell
if errorlevel 1 (popd & exit /b 1)
popd
copy /Y target\release\smooth.exe dist\smooth.exe || exit /b 1
copy /Y smooth\LICENSE dist\LICENSE || exit /b 1
copy /Y cat-cursor-main\LICENSE dist\PetCursor-LICENSE.txt || exit /b 1
for %%F in (README.md README.vi.md TODO.md PetCursor-Manager.exe) do copy /Y "%%F" "dist\%%F" || exit /b 1
xcopy /E /I /Y docs dist\docs >nul || exit /b 1
powershell.exe -NoProfile -Command "$ErrorActionPreference='Stop'; Set-Location dist; Get-FileHash -Algorithm SHA256 -Path smooth.exe,PetCursor.exe,PetCursor-Manager.exe | ForEach-Object { $_.Hash.ToLowerInvariant() + '  ' + (Split-Path -Leaf $_.Path) } | Set-Content -Encoding ascii SHA256SUMS.txt" || exit /b 1
echo Built SmoothPet in dist.
exit /b 0
