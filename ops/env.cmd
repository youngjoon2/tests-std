@echo off
rem Prepare this cmd.exe session for building hbstudio: the cmd.exe entry of ops\env.ps1.
rem
rem   ops\env.cmd           at a cmd.exe prompt
rem   call ops\env.cmd      in another batch file
rem
rem Run it with the current folder inside the tree it belongs to (the folder above ops\: a clone, a
rem worktree or a source bundle without .git). It makes the checks of ops\env.ps1
rem (docs\process\setup.md, section 4), in the same order:
rem   1. cargo.exe and rustup.exe are in %USERPROFILE%\.cargo\bin, the fixed place (it is not on
rem      PATH on the development PC).
rem   2. CARGO_TARGET_DIR and RUSTUP_TOOLCHAIN are not set.
rem   3. The current folder is the tree's root or below it. Outside the tree rustc is not started:
rem      rustup would follow whatever toolchain file or override is there and may begin installing
rem      that toolchain.
rem   4. rustup toolchain list (asked in the cargo bin folder) holds 1.98.1-x86_64-pc-windows-msvc:
rem      rustup 1.29.3 refuses a toolchain file whose channel names a host tuple of a toolchain that
rem      is not installed ("target tuple in channel name") and installs nothing for it, so the
rem      toolchain comes first, from ops\setup.cmd apply.
rem   5. rustup show active-toolchain names 1.98.1-x86_64-pc-windows-msvc for the current folder: the
rem      tree's rust-toolchain.toml names that toolchain, host included, so no rustup override is
rem      needed. rustup answers with RUSTUP_AUTO_INSTALL=0 and installs nothing; rustc is not started
rem      when the answer is another.
rem   6. rustc -vV says release 1.98.1 and host x86_64-pc-windows-msvc.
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
for %%I in ("%~dp0..") do set "_hbs_root=%%~fI"
if "%_hbs_root:~-1%"=="\" set "_hbs_root=%_hbs_root:~0,-1%"

set "_hbs_why=cargo.exe not found in %_hbs_bin%"
if not exist "%_hbs_bin%\cargo.exe" goto :refuse
set "_hbs_why=rustup.exe not found in %_hbs_bin%"
if not exist "%_hbs_bin%\rustup.exe" goto :refuse
set "_hbs_why=CARGO_TARGET_DIR is set (%CARGO_TARGET_DIR%). Every worktree must use its own target folder."
if defined CARGO_TARGET_DIR goto :refuse
set "_hbs_why=RUSTUP_TOOLCHAIN is set (%RUSTUP_TOOLCHAIN%). This repository selects the toolchain with rust-toolchain.toml."
if defined RUSTUP_TOOLCHAIN goto :refuse

rem rustc must not start before these checks (see 3 to 5 above).
set "_hbs_here=%CD%"
if "%_hbs_here:~-1%"=="\" set "_hbs_here=%_hbs_here:~0,-1%"
set "_hbs_inside="
call :inside
set "_hbs_why=The current folder (%_hbs_here%) is not inside this tree (%_hbs_root%). Run env.cmd with the current folder inside the tree. rustc was not started."
if not defined _hbs_inside goto :refuse
set "RUSTUP_AUTO_INSTALL=0"
rem The commands run in a child cmd.exe that expands the doubled percent signs, so no folder name is
rem parsed here. The toolchain list is asked in the cargo bin folder, where no toolchain file of the
rem tree applies (see 4 above).
set "_hbs_listed="
pushd "%_hbs_bin%"
for /f "usebackq tokens=1" %%t in (`""%%_hbs_bin%%\rustup.exe" toolchain list 2>nul"`) do if /i "%%t"=="%_hbs_want%" set "_hbs_listed=1"
popd
set "_hbs_why=The toolchain %_hbs_want% is not installed (rustup toolchain list). To do: ops\setup.cmd apply. rustc was not started."
if not defined _hbs_listed goto :refuse
rem rustup's answer for this folder is the first line, from stdout or stderr.
set "_hbs_active="
set "_hbs_answer="
for /f "usebackq tokens=1,*" %%a in (`""%%_hbs_bin%%\rustup.exe" show active-toolchain 2>&1"`) do (
    if not defined _hbs_active (set "_hbs_active=%%a" & set "_hbs_answer=%%a %%b")
)
if defined _hbs_answer if "%_hbs_answer:~-1%"==" " set "_hbs_answer=%_hbs_answer:~0,-1%"
set "_hbs_why=rustup show active-toolchain answers '%_hbs_answer%' for this folder, not %_hbs_want% (the tree's rust-toolchain.toml names it). rustc was not started."
if not "%_hbs_active%"=="%_hbs_want%" goto :refuse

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
set "_hbs_why=Wrong toolchain (%_hbs_release% / %_hbs_host%). This tree needs %_hbs_want%, which its rust-toolchain.toml names."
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

:inside
rem Sets _hbs_inside when _hbs_here is the tree's root _hbs_root or a folder below it (compared
rem without letter case, like ops\env.ps1).
setlocal EnableDelayedExpansion
if /i "!_hbs_here!"=="!_hbs_root!" goto :inside_yes
set "_hbs_prefix=!_hbs_root!\"
call :length _hbs_prefix _hbs_n
set "_hbs_head=!_hbs_here:~0,%_hbs_n%!"
if /i "!_hbs_head!"=="!_hbs_prefix!" goto :inside_yes
endlocal
exit /b 0
:inside_yes
endlocal
set "_hbs_inside=1"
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
