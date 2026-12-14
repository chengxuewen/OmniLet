@echo off
REM omnilet.bat — the Windows front door (T9.2). Mirrors omnilet.sh: pure pass-through
REM to pixi tasks; the task list lives in pixi.toml and nowhere else.
REM
REM Syntax-verified only: no Windows machine has run it. Do not cite it as working.
setlocal
cd /d "%~dp0"

where pixi >nul 2>nul
if errorlevel 1 (
    if exist "%USERPROFILE%\.pixi\bin\pixi.exe" (
        set "PATH=%USERPROFILE%\.pixi\bin;%PATH%"
    ) else (
        echo omnilet.bat: pixi not found ^(install: https://pixi.sh^)
        exit /b 127
    )
)

pixi run %*
exit /b %ERRORLEVEL%
