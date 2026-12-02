@echo off
rem Pack the app folder of a release build into one portable ZIP with its SHA-256, and check the
rem ZIP, from cmd.exe: the cmd.exe entry of ops\package-app.ps1, with the same steps, files and last
rem lines (IMP-013, the owner's decision C of judgment J112: a portable ZIP; no installer, no
rem signature).
rem
rem   ops\package-app.cmd
rem
rem Everything it writes is below target\ of the tree it lies in (whatever the current folder; the
rem calling session keeps its folder and its environment), in this order:
rem   1. Runs ops\build-app.cmd with no argument: a release build laid out anew in target\app\. So
rem      the ZIP always holds the release build of this tree as it is now, never a dev build. When it
rem      fails, nothing is packed.
rem   2. Reads the version: the value of version in [workspace.package] of the tree's Cargo.toml,
rem      which every product executable reports as its own (CARGO_PKG_VERSION). Git is not asked. It
rem      must be made of the letters A-Z and a-z, the digits and . + - only.
rem   3. Writes target\dist\hbstudio-<version>.zip with tar.exe of Windows (the files of target\app\
rem      at their paths with /, no folder above them) and target\dist\hbstudio-<version>.zip.sha256
rem      with certutil.exe: the SHA-256 of the ZIP in 64 lowercase hex digits, two spaces and the
rem      ZIP's name, ASCII, no line end. A file of either name that is there is replaced.
rem   4. Checks the ZIP: removes target\dist\check\ (that folder only; rd does not follow a link) and
rem      unpacks the ZIP into it anew with tar.exe; the unpacked files must be the files of
rem      target\app\, the same paths and the same bytes (fc.exe /b); no .exe or .dll there may hold
rem      the name of a DLL of the VC++ runtime or the UCRT in its bytes (findstr.exe, any case:
rem      vcruntime, msvcp1, msvcr1, concrt1, vccorlib1, ucrtbase, api-ms-win-crt-): the C runtime is
rem      linked statically (.cargo\config.toml, +crt-static), so the folder runs on a PC without
rem      the VC++ Redistributable; then target\dist\check\hbs.exe help, started there by its path,
rem      must end with exit 0. target\dist\check\ stays: it is the copy that was checked.
rem      (cmd.exe has no reader of the PE import table: a name an executable imports is in its
rem      bytes, so this finds every such import, and also such a name anywhere else in the bytes;
rem      ops\package-app.ps1 reads the import tables. cmd.exe has no time bound for the start of
rem      hbs.exe; ops\package-app.ps1 has one of 60 s.)
rem
rem No option, no setting, no environment variable of its own; no other output folder. The programs
rem it starts are those of %SystemRoot%\System32 (tar.exe, certutil.exe, fc.exe, findstr.exe), by
rem their paths.
rem Exit code: 0 when the ZIP is written and checked; 1 when a program of Windows is missing, or the
rem build, the version, the writing or the check fails, with a last line "[package-app] REFUSED:
rem ..." or "[package-app] FAILED: ..." that says why; 2 when it is given an argument (it takes
rem none, an empty one ("") among them).
rem
rem Keep this file ASCII only, with CRLF line ends (the gate's format stage checks both).
setlocal EnableExtensions DisableDelayedExpansion
if not "%~1"=="" goto :argument
rem An empty argument ("") is one too: the line above drops its quotes, the line below keeps them.
set "_hbs_argument=%1"
if defined _hbs_argument goto :argument
for %%I in ("%~dp0..") do set "_hbs_root=%%~fI"
if "%_hbs_root:~-1%"=="\" set "_hbs_root=%_hbs_root%."
set "_hbs_app=%_hbs_root%\target\app"
set "_hbs_dist=%_hbs_root%\target\dist"
set "_hbs_check=%_hbs_root%\target\dist\check"
set "_hbs_tar=%SystemRoot%\System32\tar.exe"
set "_hbs_certutil=%SystemRoot%\System32\certutil.exe"
set "_hbs_fc=%SystemRoot%\System32\fc.exe"
set "_hbs_findstr=%SystemRoot%\System32\findstr.exe"
for %%P in ("%_hbs_tar%" "%_hbs_certutil%" "%_hbs_fc%" "%_hbs_findstr%") do if not exist "%%~P" (set "_hbs_lacking=%%~P" & goto :no_program)

rem setlocal saved the current folder: the end of this script gives it back.
cd /d "%_hbs_root%"
if errorlevel 1 goto :no_root

rem 1. The release build, laid out anew.
call "%_hbs_root%\ops\build-app.cmd"
set "_hbs_code=%ERRORLEVEL%"
if not "%_hbs_code%"=="0" goto :build_failed

rem 2. The version.
set "_hbs_version="
set "_hbs_found="
set "_hbs_section="
for /f "usebackq eol=# delims=" %%L in ("%_hbs_root%\Cargo.toml") do (
    set "_hbs_line=%%L"
    call :version_line
)
if not defined _hbs_found goto :no_version
call :check_version
if defined _hbs_bad goto :bad_version
set "_hbs_name=hbstudio-%_hbs_version%.zip"
set "_hbs_zip=%_hbs_dist%\%_hbs_name%"

rem 3. The ZIP and its SHA-256.
if not exist "%_hbs_dist%\" mkdir "%_hbs_dist%"
if not exist "%_hbs_dist%\" (set "_hbs_why=target\dist\ could not be made" & goto :write_failed)
if exist "%_hbs_zip%\" (set "_hbs_why=target\dist\%_hbs_name% is a folder, not a file" & goto :write_failed)
if exist "%_hbs_zip%.sha256\" (set "_hbs_why=target\dist\%_hbs_name%.sha256 is a folder, not a file" & goto :write_failed)
if exist "%_hbs_zip%" del /f /q "%_hbs_zip%"
if exist "%_hbs_zip%.sha256" del /f /q "%_hbs_zip%.sha256"
if exist "%_hbs_zip%" (set "_hbs_why=the old ZIP could not be removed" & goto :write_failed)
if exist "%_hbs_zip%.sha256" (set "_hbs_why=the old .sha256 could not be removed" & goto :write_failed)
set "_hbs_entries="
for /f "delims=" %%n in ('dir /b /a "%_hbs_app%"') do call :add_entry "%%n"
set "_hbs_files=0"
for /f "delims=" %%f in ('dir /b /s /a-d "%_hbs_app%"') do set /a _hbs_files+=1 >nul
"%_hbs_tar%" -a -c -f "%_hbs_zip%" -C "%_hbs_app%" %_hbs_entries%
if errorlevel 1 (set "_hbs_why=tar.exe failed, the lines above say why" & goto :write_failed)
set "_hbs_hex="
rem The program's path stays out of quotes: a for /f command that starts with a quote loses its first
rem and last quote, and quoting them again would leave the parentheses of a folder name unquoted.
rem %SystemRoot% holds no space.
for /f "skip=1 delims=" %%h in ('%_hbs_certutil% -hashfile "%_hbs_zip%" SHA256') do if not defined _hbs_hex set "_hbs_hex=%%h"
call :check_hex
if defined _hbs_bad (set "_hbs_why=certutil.exe gave no SHA-256" & goto :write_failed)
<nul set /p "=%_hbs_hex%  %_hbs_name%" >"%_hbs_zip%.sha256"
if not exist "%_hbs_zip%.sha256" (set "_hbs_why=target\dist\%_hbs_name%.sha256 could not be written" & goto :write_failed)
echo [package-app] target\dist\%_hbs_name% (%_hbs_files% files of target\app\)
echo [package-app] target\dist\%_hbs_name%.sha256 (%_hbs_hex%)

rem 4. The check: unpacked into an empty folder, the same files and bytes, and hbs.exe help.
if exist "%_hbs_check%\" rd /s /q "%_hbs_check%"
if exist "%_hbs_check%" (set "_hbs_why=target\dist\check could not be removed or is a file" & goto :unpack_failed)
mkdir "%_hbs_check%"
if errorlevel 1 (set "_hbs_why=target\dist\check\ could not be made" & goto :unpack_failed)
"%_hbs_tar%" -x -f "%_hbs_zip%" -C "%_hbs_check%"
if errorlevel 1 (set "_hbs_why=tar.exe failed, the lines above say why" & goto :unpack_failed)
set "_hbs_differ="
for /f "delims=" %%f in ('dir /b /s /a-d "%_hbs_app%"') do call :compare_app "%%f"
for /f "delims=" %%f in ('dir /b /s /a-d "%_hbs_check%"') do call :compare_check "%%f"
if defined _hbs_differ goto :differ
echo [package-app] target\dist\check\ (the ZIP unpacked: the %_hbs_files% files of target\app\, the same bytes)
rem The C runtime: no .exe or .dll of the copy names a DLL of the VC++ runtime or the UCRT.
set "_hbs_images=0"
set "_hbs_importing="
set "_hbs_unreadable="
for /f "delims=" %%f in ('dir /b /s /a-d "%_hbs_check%"') do call :check_runtime "%%f"
if defined _hbs_unreadable goto :unreadable
if defined _hbs_importing goto :runtime
echo [package-app] target\dist\check\ (%_hbs_images% executables, none imports a DLL of the VC++ runtime or the UCRT)
cd /d "%_hbs_check%"
if errorlevel 1 (set "_hbs_code=no folder" & goto :help_failed)
"%_hbs_check%\hbs.exe" help >nul 2>&1
set "_hbs_code=%ERRORLEVEL%"
cd /d "%_hbs_root%"
if not "%_hbs_code%"=="0" (set "_hbs_code=exit %_hbs_code%" & goto :help_failed)
echo [package-app] target\dist\check\hbs.exe help (exit 0)
echo [package-app] OK: target\dist\%_hbs_name% holds the app folder of a release build, version %_hbs_version%; its SHA-256 is in target\dist\%_hbs_name%.sha256
exit /b 0

:argument
echo [package-app] REFUSED: ops\package-app.cmd takes no argument.
exit /b 2

:no_program
setlocal EnableDelayedExpansion
echo [package-app] REFUSED: this PC has no !_hbs_lacking! ^(Windows 10 version 1803 and later have it^); nothing was built.
exit /b 1

:no_root
setlocal EnableDelayedExpansion
echo [package-app] REFUSED: cannot change to the tree's root folder !_hbs_root!; nothing was built.
exit /b 1

:build_failed
echo [package-app] FAILED: ops\build-app.cmd ended with exit %_hbs_code% (the lines above say why); nothing was packed.
exit /b 1

:no_version
echo [package-app] FAILED: the tree's Cargo.toml has no version line in [workspace.package]; nothing was packed.
exit /b 1

:bad_version
setlocal EnableDelayedExpansion
echo [package-app] FAILED: the version '!_hbs_version!' of the tree's Cargo.toml has other characters than A-Z, a-z, 0-9 and . + -; nothing was packed.
exit /b 1

:write_failed
setlocal EnableDelayedExpansion
echo [package-app] FAILED: writing target\dist\!_hbs_name! failed: !_hbs_why!
exit /b 1

:unpack_failed
setlocal EnableDelayedExpansion
echo [package-app] FAILED: unpacking target\dist\!_hbs_name! into target\dist\check\ failed: !_hbs_why!
exit /b 1

:differ
setlocal EnableDelayedExpansion
echo [package-app] FAILED: target\dist\check\ ^(the ZIP unpacked^) is not target\app\: !_hbs_differ!
exit /b 1

:unreadable
setlocal EnableDelayedExpansion
echo [package-app] FAILED: the imports of target\dist\check\!_hbs_unreadable! cannot be read ^(findstr.exe ended with exit !_hbs_why!^); target\dist\check\ holds the unpacked copy.
exit /b 1

:runtime
setlocal EnableDelayedExpansion
echo [package-app] FAILED: !_hbs_importing! of target\dist\check\ import a DLL of the VC++ runtime or the UCRT ^(the C runtime is not linked statically^); target\dist\check\ holds the unpacked copy.
exit /b 1

:help_failed
echo [package-app] FAILED: target\dist\check\hbs.exe help did not end with exit 0 (%_hbs_code%); target\dist\check\ holds the unpacked copy.
exit /b 1

rem ---- subroutines ---------------------------------------------------------------------------

:version_line
rem Reads the line of Cargo.toml in _hbs_line: a line that opens a table sets _hbs_section (1 for
rem [workspace.package]); in that table, the first line version = "<value>" (one quote at each end
rem of the value, none inside) sets _hbs_found and _hbs_version to the value.
if defined _hbs_found exit /b 0
setlocal EnableDelayedExpansion
set "line=!_hbs_line!"
set "section=!_hbs_section!"
if "!line:~0,1!"=="[" set "section=0"
if "!line!"=="[workspace.package]" set "section=1"
set "value="
if "!section!"=="1" if "!line:~0,10!"=="version = " set "value=!line:~10!"
rem The quotes become # to be looked at.
if defined value set "value=!value:"=#!"
set "found="
set "inner="
if defined value if not "!value!"=="#" if "!value:~0,1!"=="#" if "!value:~-1!"=="#" (
    set "inner=!value:~1,-1!"
    set "found=1"
)
if defined inner if not "!inner!"=="!inner:#=!" set "found="
if not defined found set "inner="
endlocal & set "_hbs_section=%section%" & set "_hbs_found=%found%" & set "_hbs_version=%inner%"
exit /b 0

:check_version
rem Sets _hbs_bad when _hbs_version is empty or has another character than A-Z, a-z, 0-9 and
rem . + - (the A in front keeps for /f from taking a first character for its end of line).
set "_hbs_bad="
if not defined _hbs_version (set "_hbs_bad=1" & exit /b 0)
setlocal EnableDelayedExpansion
set "rest="
for /f "delims=ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789.+-" %%x in ("A!_hbs_version!") do set "rest=%%x"
if defined rest (endlocal & set "_hbs_bad=1" & exit /b 0)
endlocal
exit /b 0

:check_hex
rem Takes the spaces out of _hbs_hex and writes its letters in lower case; sets _hbs_bad when it is
rem not 64 hex digits (the 0 in front keeps for /f from taking a first character for its end of
rem line).
set "_hbs_bad="
if not defined _hbs_hex (set "_hbs_bad=1" & exit /b 0)
set "_hbs_hex=%_hbs_hex: =%"
rem cmd.exe replaces letters without regard to case: each of A-F becomes the lower-case letter.
for %%c in (a b c d e f) do call set "_hbs_hex=%%_hbs_hex:%%c=%%c%%"
if "%_hbs_hex:~63,1%"=="" (set "_hbs_bad=1" & exit /b 0)
if not "%_hbs_hex:~64%"=="" (set "_hbs_bad=1" & exit /b 0)
set "_hbs_rest="
for /f "delims=0123456789abcdef" %%x in ("0%_hbs_hex%") do set "_hbs_rest=%%x"
if defined _hbs_rest set "_hbs_bad=1"
exit /b 0

:add_entry
rem Appends the name %1 of target\app\, quoted, to _hbs_entries.
set "_hbs_entries=%_hbs_entries% "%~1""
exit /b 0

:compare_app
rem The file %1 of target\app\ must be in target\dist\check\ at its path with its bytes.
set "_hbs_file=%~1"
set "_hbs_item="
setlocal EnableDelayedExpansion
set "rel=!_hbs_file:*%_hbs_app%\=!"
set "item="
if not exist "!_hbs_check!\!rel!" (
    set "item=!rel! is missing"
) else (
    "!_hbs_fc!" /b "!_hbs_file!" "!_hbs_check!\!rel!" >nul 2>&1
    if errorlevel 1 set "item=!rel! has other bytes"
)
for /f "delims=" %%i in ("!item!") do (endlocal & set "_hbs_item=%%i")
if defined _hbs_item call :add_difference
exit /b 0

:compare_check
rem The file %1 of target\dist\check\ must be a file of target\app\.
set "_hbs_file=%~1"
set "_hbs_item="
setlocal EnableDelayedExpansion
set "rel=!_hbs_file:*%_hbs_check%\=!"
set "item="
if not exist "!_hbs_app!\!rel!" set "item=!rel! is not in target\app\"
for /f "delims=" %%i in ("!item!") do (endlocal & set "_hbs_item=%%i")
if defined _hbs_item call :add_difference
exit /b 0

:check_runtime
rem The file %1 of target\dist\check\: when it is a .exe or a .dll, counts it in _hbs_images, and
rem when its bytes hold the name of a DLL of the VC++ runtime or the UCRT (any case) appends its path
rem below that folder to _hbs_importing, after ", " when it holds one already. When findstr.exe
rem cannot read it, sets _hbs_unreadable to that path and _hbs_why to the exit code.
if defined _hbs_unreadable exit /b 0
if /i not "%~x1"==".exe" if /i not "%~x1"==".dll" exit /b 0
set /a _hbs_images+=1 >nul
"%_hbs_findstr%" /i /m /l /c:"vcruntime" /c:"msvcp1" /c:"msvcr1" /c:"concrt1" /c:"vccorlib1" /c:"ucrtbase" /c:"api-ms-win-crt-" "%~1" >nul 2>&1
set "_hbs_found=%ERRORLEVEL%"
if "%_hbs_found%"=="1" exit /b 0
set "_hbs_file=%~1"
set "_hbs_item="
setlocal EnableDelayedExpansion
set "rel=!_hbs_file:*%_hbs_check%\=!"
for /f "delims=" %%i in ("!rel!") do (endlocal & set "_hbs_item=%%i")
if not "%_hbs_found%"=="0" (set "_hbs_unreadable=%_hbs_item%" & set "_hbs_why=%_hbs_found%" & exit /b 0)
if not defined _hbs_importing (set "_hbs_importing=%_hbs_item%" & exit /b 0)
set "_hbs_importing=%_hbs_importing%, %_hbs_item%"
exit /b 0

:add_difference
rem Appends _hbs_item to _hbs_differ, after "; " when it holds one already.
if not defined _hbs_differ goto :first_difference
set "_hbs_differ=%_hbs_differ%; %_hbs_item%"
exit /b 0
:first_difference
set "_hbs_differ=%_hbs_item%"
exit /b 0
