@echo off
rem Prepare this cmd.exe session for building hbstudio: the cmd.exe entry of ops\env.ps1.
rem
rem   ops\env.cmd           at a cmd.exe prompt
rem   call ops\env.cmd      in another batch file
rem
rem Run it with the current folder inside your own worktree. It makes the checks of ops\env.ps1
rem (docs\process\setup.md, section 4), in the same order:
rem   1. cargo.exe is in %USERPROFILE%\.cargo\bin, the fixed place (it is not on PATH here).
rem   2. CARGO_TARGET_DIR and RUSTUP_TOOLCHAIN are not set.
rem   3. A rustup override for 1.98.1-x86_64-pc-windows-msvc covers the current folder (that folder
rem      or one above it). Without one rustc is not started: rustup would follow
rem      rust-toolchain.toml with the machine default host (GNU) and begin installing that.
rem   4. rustc -vV says release 1.98.1 and host x86_64-pc-windows-msvc.
rem When one does not hold it prints "[env.cmd] REFUSED: <reason>", exits 1 and leaves the session
rem as it was; it never repairs anything (ops\setup.cmd says what to do). When all hold it puts the
rem cargo bin folder first on PATH, sets GIT_TERMINAL_PROMPT=0 and GCM_INTERACTIVE=never (git opens
rem no credential prompt), keeps that in the calling session, and prints the line of ops\env.ps1:
rem   hbstudio env OK: release: 1.98.1, host: x86_64-pc-windows-msvc, cwd=<folder>
rem
rem Keep this file ASCII only, with CRLF line ends (the gate's format stage checks both).
setlocal EnableExtensions DisableDelayedExpansion
set "_hbs_want=1.98.1-x86_64-pc-windows-msvc"
set "_hbs_bin=%USERPROFILE%\.cargo\bin"

set "_hbs_why=cargo.exe not found in %_hbs_bin%"
if not exist "%_hbs_bin%\cargo.exe" goto :refuse
set "_hbs_why=CARGO_TARGET_DIR is set (%CARGO_TARGET_DIR%). Every worktree must use its own target folder."
if defined CARGO_TARGET_DIR goto :refuse
set "_hbs_why=RUSTUP_TOOLCHAIN is set (%RUSTUP_TOOLCHAIN%). This repository selects the toolchain with a per-directory rustup override."
if defined RUSTUP_TOOLCHAIN goto :refuse

rem rustc must not start before this check (see 3 above).
set "_hbs_here=%CD%"
if "%_hbs_here:~-1%"=="\" set "_hbs_here=%_hbs_here:~0,-1%"
"%_hbs_bin%\rustup.exe" override list >nul 2>&1
set "_hbs_code=%ERRORLEVEL%"
set "_hbs_why=rustup override list failed (exit %_hbs_code%)"
if not "%_hbs_code%"=="0" goto :refuse
rem Lines are "<folder><spaces><TAB><toolchain>". The command runs in a child cmd.exe that expands
rem the doubled percent signs, so no folder name is parsed here.
set "_hbs_covered="
for /f "usebackq tokens=1,2 delims=	" %%a in (`""%%_hbs_bin%%\rustup.exe" override list"`) do (
    set "_hbs_root=%%a"
    set "_hbs_tc=%%b"
    call :covers
)
set "_hbs_why=No rustup override for %_hbs_want% covers this folder (%_hbs_here%). Run env.cmd with the current folder inside your own worktree. rustc was not started."
if not defined _hbs_covered goto :refuse

"%_hbs_bin%\rustc.exe" -vV >nul 2>&1
set "_hbs_code=%ERRORLEVEL%"
set "_hbs_why=rustc -vV failed (exit %_hbs_code%)"
if not "%_hbs_code%"=="0" goto :refuse
set "_hbs_release="
set "_hbs_host="
for /f "usebackq tokens=1,*" %%a in (`""%%_hbs_bin%%\rustc.exe" -vV"`) do (
    if "%%a"=="release:" if not defined _hbs_release set "_hbs_release=release: %%b"
    if "%%a"=="host:" if not defined _hbs_host set "_hbs_host=host: %%b"
)
set "_hbs_why=Wrong toolchain (%_hbs_release% / %_hbs_host%). This folder needs: rustup override set %_hbs_want%"
if /i not "%_hbs_host%"=="host: x86_64-pc-windows-msvc" goto :refuse
if /i not "%_hbs_release%"=="release: 1.98.1" goto :refuse

rem The cargo bin folder goes first on PATH unless it is first already.
set "_hbs_first="
call :first_on_path
set "_hbs_path=%_hbs_bin%;%PATH%"
if defined _hbs_first set "_hbs_path=%PATH%"
setlocal EnableDelayedExpansion
echo hbstudio env OK: !_hbs_release!, !_hbs_host!, cwd=!CD!
endlocal
endlocal & set "PATH=%_hbs_path%" & set "GIT_TERMINAL_PROMPT=0" & set "GCM_INTERACTIVE=never"
exit /b 0

:refuse
setlocal EnableDelayedExpansion
echo [env.cmd] REFUSED: !_hbs_why!
endlocal
exit /b 1

:covers
rem Sets _hbs_covered when the entry _hbs_root/_hbs_tc names the pinned toolchain and _hbs_here
rem is that folder or below it (compared without letter case, like ops\env.ps1).
setlocal EnableDelayedExpansion
if not defined _hbs_root goto :covers_no
:covers_trim
if "!_hbs_root:~-1!"==" " set "_hbs_root=!_hbs_root:~0,-1!" & goto :covers_trim
if "!_hbs_root:~-1!"=="\" set "_hbs_root=!_hbs_root:~0,-1!"
if not defined _hbs_tc goto :covers_no
:covers_trim_tc
if "!_hbs_tc:~-1!"==" " set "_hbs_tc=!_hbs_tc:~0,-1!" & goto :covers_trim_tc
if /i not "!_hbs_tc!"=="!_hbs_want!" goto :covers_no
if /i "!_hbs_here!"=="!_hbs_root!" goto :covers_yes
set "_hbs_prefix=!_hbs_root!\"
call :length _hbs_prefix _hbs_n
set "_hbs_head=!_hbs_here:~0,%_hbs_n%!"
if /i "!_hbs_head!"=="!_hbs_prefix!" goto :covers_yes
:covers_no
endlocal
exit /b 0
:covers_yes
endlocal
set "_hbs_covered=1"
exit /b 0

:first_on_path
rem Sets _hbs_first when PATH starts with the cargo bin folder followed by a semicolon or its end.
setlocal EnableDelayedExpansion
set "_hbs_entry=!_hbs_bin!;"
set "_hbs_list=!PATH!;"
call :length _hbs_entry _hbs_n
set "_hbs_head=!_hbs_list:~0,%_hbs_n%!"
if /i "!_hbs_head!"=="!_hbs_entry!" (endlocal & set "_hbs_first=1" & exit /b 0)
endlocal
exit /b 0

:length
rem Sets the variable named by %2 to the number of characters of the variable named by %1.
setlocal EnableDelayedExpansion
set "_hbs_s=!%~1!#"
set "_hbs_len=0"
for %%p in (4096 2048 1024 512 256 128 64 32 16 8 4 2 1) do (
    if not "!_hbs_s:~%%p,1!"=="" (
        set /a "_hbs_len+=%%p"
        set "_hbs_s=!_hbs_s:~%%p!"
    )
)
endlocal & set "%~2=%_hbs_len%"
exit /b 0
