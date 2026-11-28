@echo off
rem Run cargo under the build-token rules from cmd.exe: the cmd.exe entry of tools\cargo.ps1.
rem
rem   ops\env.cmd                       (once per cmd.exe session, inside your own worktree)
rem   tools\cargo.cmd test -p hbs_text --all-features
rem   tools\cargo.cmd clippy -p hbs_text --all-targets --all-features -- -D warnings
rem
rem The rules are those of tools\cargo.ps1 (tools\README.md, "Build tokens"), on the same two
rem build slots: a build started here and one started by the .ps1 tools count together.
rem   - A building subcommand takes one of the two slots shared by all worktrees (it waits up to
rem     60 minutes and says who holds them), refuses when the worktree's drive has less than 30 GB
rem     free, and releases the slot when cargo ends. While it holds the slot, ending the helper
rem     that holds it (also without its process tree) ends cargo.
rem   - "-j 2" is inserted for building subcommands; any other -j value and +toolchain are refused.
rem   - CARGO_BUILD_JOBS=2 and CARGO_INCREMENTAL=0, like the gate.
rem   - Subcommands that never compile (fmt, metadata, tree, deny, clean, ...) run without a slot.
rem When it refuses it prints "[cargo.cmd] REFUSED: <reason>" and exits 2; otherwise the exit code
rem is cargo's. Quote an argument that holds a character cmd.exe treats specially (& | < > ^).
rem
rem How: the slots, the job object and the cargo plan are in tools\lib\TokenNative.cs. This script
rem compiles that file with the C# compiler of the .NET Framework 4 (a part of Windows) into
rem target\hbs-tools\hbs-cargo.exe of this tree, again whenever the file changes, and asks the
rem helper ("check") whether the arguments need a slot. Without a slot this script runs cargo
rem itself, so that no running helper keeps cargo clean from removing target\; with one, the
rem helper ("run") takes the slot, runs cargo and holds the slot until cargo ends.
rem cargo is %USERPROFILE%\.cargo\bin\cargo.exe, the fixed place that ops\env.cmd checks.
rem
rem Keep this file ASCII only, with CRLF line ends (the gate's format stage checks both).
setlocal EnableExtensions DisableDelayedExpansion
for %%I in ("%~dp0..") do set "_hbs_repo=%%~fI"
if "%_hbs_repo:~-1%"=="\" set "_hbs_repo=%_hbs_repo%."
set "_hbs_src=%~dp0lib\TokenNative.cs"
set "_hbs_dir=%_hbs_repo%\target\hbs-tools"
set "_hbs_exe=%_hbs_dir%\hbs-cargo.exe"
set "_hbs_copy=%_hbs_dir%\hbs-cargo.source.cs"
set "_hbs_csc=%SystemRoot%\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
set "_hbs_cargo=%USERPROFILE%\.cargo\bin\cargo.exe"
if not exist "%_hbs_cargo%" goto :no_cargo
rem The helper is current when the copy of the source it was built from equals the source.
if not exist "%_hbs_exe%" goto :build
if not exist "%_hbs_copy%" goto :build
"%SystemRoot%\System32\fc.exe" /b "%_hbs_src%" "%_hbs_copy%" >nul 2>&1
if errorlevel 1 goto :build
goto :check

:build
if not exist "%_hbs_csc%" goto :no_csc
if not exist "%_hbs_dir%\" mkdir "%_hbs_dir%" 2>nul
if not exist "%_hbs_dir%\" goto :no_dir
rem A name of its own: another cargo.cmd of this tree may be building at the same time.
set "_hbs_new=%_hbs_dir%\hbs-cargo-%RANDOM%%RANDOM%.new"
"%_hbs_csc%" /nologo /noconfig /target:exe /optimize+ /warnaserror+ /define:HBS_CARGO_EXE /r:System.dll /r:System.Web.Extensions.dll "/out:%_hbs_new%" "%_hbs_src%"
if errorlevel 1 goto :build_failed
move /y "%_hbs_new%" "%_hbs_exe%" >nul 2>&1
if errorlevel 1 goto :replace_failed
copy /b /y "%_hbs_src%" "%_hbs_copy%" >nul 2>&1
if errorlevel 1 goto :replace_failed

:check
set "CARGO_BUILD_JOBS=2"
set "CARGO_INCREMENTAL=0"
"%_hbs_exe%" check %*
set "_hbs_code=%ERRORLEVEL%"
if "%_hbs_code%"=="3" goto :slot
if not "%_hbs_code%"=="0" goto :checked
rem No slot needed: the arguments are unchanged, and cargo runs from here.
"%_hbs_cargo%" %*
exit /b %ERRORLEVEL%

:slot
"%_hbs_exe%" run "%_hbs_repo%" "%_hbs_cargo%" %*
exit /b %ERRORLEVEL%

:checked
rem 2: the helper refused and said why.
if "%_hbs_code%"=="2" exit /b 2
echo [cargo.cmd] REFUSED: the token helper target\hbs-tools\hbs-cargo.exe failed (exit %_hbs_code%).
exit /b 2

:no_cargo
setlocal EnableDelayedExpansion
echo [cargo.cmd] REFUSED: cargo.exe not found at !_hbs_cargo!; ops\setup.cmd says what to install.
exit /b 2

:no_csc
setlocal EnableDelayedExpansion
echo [cargo.cmd] REFUSED: the C# compiler of the .NET Framework 4 is not at !_hbs_csc!; cargo.cmd builds its token helper with it.
exit /b 2

:no_dir
setlocal EnableDelayedExpansion
echo [cargo.cmd] REFUSED: cannot create !_hbs_dir! for the token helper.
exit /b 2

:build_failed
if exist "%_hbs_new%" del /f /q "%_hbs_new%" >nul 2>&1
echo [cargo.cmd] REFUSED: the C# compiler could not build tools\lib\TokenNative.cs into the token helper (its messages are above).
exit /b 2

:replace_failed
if exist "%_hbs_new%" del /f /q "%_hbs_new%" >nul 2>&1
rem Another cargo.cmd of this tree may have put the same build in place meanwhile.
"%SystemRoot%\System32\fc.exe" /b "%_hbs_src%" "%_hbs_copy%" >nul 2>&1
if not errorlevel 1 if exist "%_hbs_exe%" goto :check
echo [cargo.cmd] REFUSED: could not put the rebuilt token helper in place of target\hbs-tools\hbs-cargo.exe; another cargo.cmd of this tree may be running it. Run again when it ends.
exit /b 2
