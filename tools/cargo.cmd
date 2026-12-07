@echo off
rem Run cargo under the rules of the tree it lies in, from cmd.exe: the cmd.exe entry of
rem tools\cargo.ps1.
rem
rem   ops\env.cmd                       (once per cmd.exe session, inside the tree)
rem   tools\cargo.cmd test -p hbs_text --all-features
rem   tools\cargo.cmd clippy -p hbs_text --all-targets --all-features -- -D warnings
rem
rem In the multi-worktree arrangement of the development PC (tools\README.md, "Build tokens"): the
rem tree is a git repository whose common git folder (git rev-parse --git-common-dir) is a folder
rem named .git, held by a folder named hbstudio (the integration tree) with a folder named
rem hbstudio-wt beside it (names compared without letter case). There the rules are those of
rem tools\cargo.ps1, on the same two build slots: a build started here and one started by the .ps1
rem tools count together.
rem   - A building subcommand takes one of the two slots shared by all worktrees (it waits up to
rem     60 minutes and says who holds them), refuses when the worktree's drive has less than 30 GB
rem     free, and releases the slot when cargo ends. While it holds the slot, ending the helper
rem     that holds it (also without its process tree) ends cargo.
rem   - "-j 4" is inserted for building subcommands; any other -j value and +toolchain are refused.
rem   - CARGO_BUILD_JOBS=4 and CARGO_INCREMENTAL=0, like the gate.
rem   - Subcommands that never compile (fmt, metadata, tree, deny, clean, ...) run without a slot.
rem Anywhere else (a clone in a folder of any name, on any branch, or a source bundle without .git)
rem it says so in one line and runs cargo with the arguments as given: no slot, no disk check, no
rem helper, and cargo's own number of jobs for the PC. There it refuses only no arguments, a
rem +toolchain first argument, CARGO_TARGET_DIR and RUSTUP_TOOLCHAIN set. git is asked only when the
rem tree has .git in it; git's answer is read in the console's code page (docs\process\setup.md,
rem section 11).
rem When it refuses it prints "[cargo.cmd] REFUSED: <reason>" and exits 2; otherwise the exit code
rem is cargo's. Quote an argument that holds a character cmd.exe treats specially (& | < > ^).
rem
rem How, in the arrangement: the slots, the job object and the cargo plan are in
rem tools\lib\TokenNative.cs. This script compiles that file with the C# compiler of the .NET
rem Framework 4 (a part of Windows) into target\hbs-tools\hbs-cargo.exe of this tree, again whenever
rem the file changes, and asks the helper ("check") whether the arguments need a slot. Without a slot
rem this script runs cargo itself, so that no running helper keeps cargo clean from removing
rem target\; with one, the helper ("run") takes the slot, runs cargo and holds the slot until cargo
rem ends. cargo is %USERPROFILE%\.cargo\bin\cargo.exe, the fixed place that ops\env.cmd checks.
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
call :arrangement
if defined _hbs_refusal goto :no_arrangement
if not defined _hbs_arranged goto :plain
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
set "CARGO_BUILD_JOBS=4"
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

:plain
rem Outside the arrangement: cargo with the arguments as given, after the refusals above.
set "_hbs_first=%1"
set "_hbs_why_not=No cargo arguments given."
if not defined _hbs_first goto :plain_refused
set "_hbs_first=%~1"
if defined _hbs_first if "%_hbs_first:~0,1%"=="+" goto :plain_toolchain
set "_hbs_why_not=CARGO_TARGET_DIR is set (%CARGO_TARGET_DIR%); the tree builds into its own target folder."
if defined CARGO_TARGET_DIR goto :plain_refused
set "_hbs_why_not=RUSTUP_TOOLCHAIN is set (%RUSTUP_TOOLCHAIN%); the tree's rust-toolchain.toml selects the toolchain."
if defined RUSTUP_TOOLCHAIN goto :plain_refused
setlocal EnableDelayedExpansion
echo [cargo.cmd] not the multi-worktree arrangement (!_hbs_why!): cargo runs as given, with no build slot, no disk check and cargo's own jobs
endlocal
echo ^> cargo %*
"%_hbs_cargo%" %*
exit /b %ERRORLEVEL%

:plain_toolchain
set "_hbs_why_not=Toolchain overrides (%_hbs_first%) are not allowed; the tree's rust-toolchain.toml selects the toolchain."
:plain_refused
setlocal EnableDelayedExpansion
echo [cargo.cmd] REFUSED: !_hbs_why_not!
exit /b 2

:no_arrangement
setlocal EnableDelayedExpansion
echo [cargo.cmd] REFUSED: !_hbs_refusal!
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

rem ---- subroutines ---------------------------------------------------------------------------

:arrangement
rem Sets _hbs_arranged when this tree belongs to the multi-worktree arrangement; otherwise _hbs_why
rem says why it does not, or _hbs_refusal why that cannot be told.
set "_hbs_arranged="
set "_hbs_refusal="
set "_hbs_why=this tree has no .git"
if not exist "%_hbs_repo%\.git" exit /b 0
set "_hbs_git="
for %%G in (git.exe) do set "_hbs_git=%%~$PATH:G"
set "_hbs_refusal=this tree has .git in it, and git.exe is in no folder of PATH; git's common folder tells whether it is the multi-worktree arrangement"
if not defined _hbs_git exit /b 0
rem The command runs in a child cmd.exe that expands the doubled percent signs.
set "_hbs_common="
for /f "usebackq delims=" %%c in (`""%%_hbs_git%%" -C "%%_hbs_repo%%" rev-parse --path-format=absolute --git-common-dir"`) do if not defined _hbs_common set "_hbs_common=%%c"
set "_hbs_refusal=git rev-parse --git-common-dir names no git folder for %_hbs_repo%"
if not defined _hbs_common exit /b 0
set "_hbs_common=%_hbs_common:/=\%"
if not exist "%_hbs_common%\" exit /b 0
set "_hbs_refusal="
for %%C in ("%_hbs_common%") do (set "_hbs_leaf=%%~nxC" & set "_hbs_main=%%~dpC")
set "_hbs_main=%_hbs_main:~0,-1%"
for %%M in ("%_hbs_main%") do (set "_hbs_name=%%~nxM" & set "_hbs_holder=%%~dpM")
set "_hbs_why=its common git folder %_hbs_common% is not a folder named .git"
if /i not "%_hbs_leaf%"==".git" exit /b 0
set "_hbs_why=its main working tree %_hbs_main% is not a folder named hbstudio"
if /i not "%_hbs_name%"=="hbstudio" exit /b 0
set "_hbs_why=no folder hbstudio-wt lies beside its main working tree %_hbs_main%"
if not exist "%_hbs_holder%hbstudio-wt\" exit /b 0
set "_hbs_why="
set "_hbs_arranged=1"
exit /b 0
