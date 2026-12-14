@echo off
chcp 65001 >nul
title yarc-bridge v1.0.0 (SipHash-2-4 + RFC 6479) — AI-to-AI ArcSynapse Daemon
echo =========================================================================
echo   ЯАRc / YARc AI-to-AI Bridge Daemon (yarc-bridge v1.0.0)
echo   DYNKV Studio · Helsinki · SipHash-2-4 + RFC 6479 Anti-Replay
echo   128B ArcSynapse TCP (:7779) + Touch Studio HTTP/CORS (:7777)
echo =========================================================================
echo.
set "BRIDGE_EXE=%~dp0yarc_core\target\release\yarc-bridge.exe"
if not exist "%BRIDGE_EXE%" set "BRIDGE_EXE=%~dp0yarc_core\dist\yarc-bridge.exe"
if not exist "%BRIDGE_EXE%" (
    echo [INFO] Binary not built yet. Run: cd yarc_core ^&^& cargo build --release
    pause
    exit /b 1
)
if defined YARC_AUTH_TOKEN_FILE (
    "%BRIDGE_EXE%" --http 127.0.0.1:7777 --bin 127.0.0.1:7779 --token "%YARC_AUTH_TOKEN_FILE%"
) else (
    "%BRIDGE_EXE%" --http 127.0.0.1:7777 --bin 127.0.0.1:7779
)
pause
