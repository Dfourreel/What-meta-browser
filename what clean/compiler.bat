@echo off
cd /d "%~dp0"
where cargo >nul 2>nul
if errorlevel 1 goto :norust

set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
set "HASVC="
if exist "%VSWHERE%" for /f "usebackq tokens=*" %%i in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath`) do set "HASVC=%%i"
if not defined HASVC goto :novc

echo   Compilation de what... la premiere fois ca prend quelques minutes.
cargo build --release
if errorlevel 1 goto :fail
if not exist "dist" mkdir "dist"
if exist "dist\what.exe" del /q "dist\what.exe"
powershell -NoProfile -ExecutionPolicy Bypass -Command "$ErrorActionPreference = 'Stop'; $v = ((Get-Content 'Cargo.toml' | Where-Object { $_ -match '^version\s*=' } | Select-Object -First 1) -split [char]34)[1]; $l = $v -replace '(\.0)+$', ''; $n = 'whatV' + $l + '.exe'; $d = Join-Path (Get-Location) 'dist'; $f = Join-Path $d $n; Copy-Item 'target\release\what.exe' $f -Force; $s = (Get-Item $f).Length; $h = (Get-FileHash $f -Algorithm SHA256).Hash.ToLower(); $j = [ordered]@{ version = $v; url = 'https://whatbrowser.app/dl/' + $n; octets = $s; sha256 = $h; date = (Get-Date -Format 'yyyy-MM-dd'); notes = '' } | ConvertTo-Json -Compress; [IO.File]::WriteAllText((Join-Path $d 'version.json'), $j); Write-Host ''; Write-Host ('   C''est bon : dist\' + $n + ' est pret (version ' + $v + ', ' + [math]::Round($s / 1MB, 1) + ' Mo).'); Write-Host '   C''est lui que tu lances ou que tu donnes.'; Write-Host ''; Write-Host '   Pour le site whatbrowser.app :'; Write-Host ('     - mets ' + $n + ' dans le dossier /dl/'); Write-Host '     - mets version.json a la racine du site'; Write-Host '   what verifie la taille, l''empreinte et la version avant d''installer.'"
if errorlevel 1 goto :fail
echo.
pause
exit /b

:novc
echo.
echo   Il manque les outils C++ de Microsoft : Rust en a besoin pour fabriquer l'exe.
echo   Installation possible maintenant via winget, environ 3 a 5 Go.
echo   Windows va demander l'autorisation administrateur.
echo.
choice /c ON /m "   Installer maintenant"
if errorlevel 2 exit /b
winget install --id Microsoft.VisualStudio.2022.BuildTools --source winget --accept-package-agreements --accept-source-agreements --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
echo.
echo   Fini. Redemarre le PC si l'installeur le demande, puis relance compiler.bat.
echo.
pause
exit /b

:norust
echo.
echo   Rust n'est pas installe. Installe-le depuis https://rustup.rs puis relance.
echo.
pause
exit /b

:fail
echo.
echo   La compilation a plante. Copie le message d'erreur au-dessus et envoie-le.
echo.
pause
exit /b
