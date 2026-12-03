@echo off
rem The gate from cmd.exe: the native gate hbs-gate.exe (ADR 0069), for a PC whose execution
rem policy refuses PowerShell scripts (AllSigned) and runs the executables that cargo builds there,
rem as the cmd path of ADR 0044 needs (docs\process\setup.md, section 11).
rem
rem   tools\gate.cmd -Mode core -Scope <scope.txt> [-Tree <path>]
rem   tools\gate.cmd -Mode full [-StageEnd] [-Tree <path>]
rem
rem Run it with the current folder inside this tree (ops\env.cmd checks that). It runs, in order:
rem   1. ops\env.cmd: the toolchain checks of the cmd path.
rem   2. tools\cargo.cmd build -p hbs_gate --locked, for this tree's Cargo.toml: the gate itself,
rem      under the build rules of the tree (a build slot in the multi-worktree arrangement).
rem   3. target\debug\hbs-gate.exe of this tree with the arguments as given. The policy and the
rem      scanners are those of this tree; -Tree says which working tree to check.
rem The last line and the exit code are the gate's: "[gate] PASS (...)" and 0, "[gate] FAIL
rem [<stage>]: <reason>" and 1, or "[gate] INCOMPLETE (not run here: <stages>)" and 2 while stages
rem of tools\gate.ps1 have not moved to hbs-gate.exe (it never says PASS then). When step 1 or 2
rem fails, the gate does not start: "[gate.cmd] REFUSED: <reason>" below the messages of that step,
rem and exit 3. Quote an argument that holds a character cmd.exe treats specially (& | < > ^).
rem
rem Keep this file ASCII only, with CRLF line ends (the gate's format stage checks both).
setlocal EnableExtensions DisableDelayedExpansion
for %%I in ("%~dp0..") do set "_hbs_repo=%%~fI"
if "%_hbs_repo:~-1%"=="\" set "_hbs_repo=%_hbs_repo:~0,-1%"
set "_hbs_gate=%_hbs_repo%\target\debug\hbs-gate.exe"
call "%_hbs_repo%\ops\env.cmd"
if errorlevel 1 goto :no_env
call "%_hbs_repo%\tools\cargo.cmd" build -p hbs_gate --locked --manifest-path "%_hbs_repo%\Cargo.toml"
set "_hbs_code=%ERRORLEVEL%"
if not "%_hbs_code%"=="0" goto :no_build
if not exist "%_hbs_gate%" goto :no_exe
"%_hbs_gate%" %*
exit /b %ERRORLEVEL%

:no_env
echo [gate.cmd] REFUSED: ops\env.cmd refused (its line is above); the gate did not start.
exit /b 3

:no_build
echo [gate.cmd] REFUSED: tools\cargo.cmd build -p hbs_gate --locked failed (exit %_hbs_code%; its messages are above); the gate did not start.
exit /b 3

:no_exe
setlocal EnableDelayedExpansion
echo [gate.cmd] REFUSED: the build ended without !_hbs_gate!; the gate did not start.
exit /b 3
