@echo off
rem Build the product executables in release and lay out the app folder target\app\ of this tree,
rem from cmd.exe: the cmd.exe entry of ops\build-app.ps1, with the same layout and the same steps.
rem
rem   ops\build-app.cmd
rem
rem Then start target\app\hbstudio.exe. It builds the tree it lies in, whatever the current folder
rem (the calling session keeps its folder and its environment), and in this order:
rem   1. Runs ops\env.cmd in the tree's root folder; it stops when a check fails.
rem   2. tools\cargo.cmd build --release --locked, with -p and --bin for each executable below, under
rem      the build-token rules of tools\cargo.cmd (a shared slot, two jobs, the 30 GB disk check).
rem   3. Checks that the build left each executable in target\release\.
rem   4. Removes target\app\ when it is there (that folder only; rd does not follow a link) and
rem      lays it out anew:
rem        hbstudio.exe            the app
rem        hbs.exe                 beside hbstudio.exe (hbs_files::engine_path)
rem        hbs-sim.exe             beside hbs.exe (hbs_cli Install::sim_host)
rem        hbs-driver-std.exe      beside hbs.exe (Install::driver_std)
rem        hbs_knowledge_mcp.exe   beside hbs.exe (hbstudio AppInputs::conversation_places)
rem        hbs_control_mcp.exe     beside hbs.exe (the same)
rem        packs\                  a copy of packs\ of this tree (hbs_files::PRODUCT_PACKS)
rem        templates\              a copy of templates\ of this tree (the place Install::templates
rem                                forms; the manual says the driver template packs are there)
rem Not laid out: the test executables (hbs-sim-faults.exe, hbs-adapter-rig.exe, hbs-peer.exe), and
rem the debugger drivers hbs-driver-gdb.exe and hbs-driver-t32.exe: they run only as a file listed by
rem a debugger pack, from that pack's folder, never from beside hbs.exe.
rem tools\test-gate.ps1 checks that this layout is the one the code forms and that it equals the one
rem of ops\build-app.ps1.
rem
rem No option, no setting, no environment variable of its own; no other output folder.
rem Exit code: 0 when target\app\ is laid out; 1 when the shell check, the build or the layout fails,
rem with a last line "[build-app] REFUSED: ..." or "[build-app] FAILED: ..." that says why (target\app\
rem is not touched before the build has succeeded); 2 when it is given an argument (it takes none).
rem
rem Keep this file ASCII only, with CRLF line ends (the gate's format stage checks both).
setlocal EnableExtensions DisableDelayedExpansion
if not "%~1"=="" goto :argument
for %%I in ("%~dp0..") do set "_hbs_root=%%~fI"
if "%_hbs_root:~-1%"=="\" set "_hbs_root=%_hbs_root%."
set "_hbs_release=%_hbs_root%\target\release"
set "_hbs_app=%_hbs_root%\target\app"
rem The executables (<bin>.exe) and the packages that build them, in the same order.
set "_hbs_bins=hbstudio hbs hbs-sim hbs-driver-std hbs_knowledge_mcp hbs_control_mcp"
set "_hbs_packages=hbstudio hbs_cli hbs_simhost hbs_driver_std hbs_knowledge_mcp hbs_control_mcp"
rem The folders copied from the tree's root.
set "_hbs_folders=packs templates"

rem setlocal saved the current folder: the end of this script gives it back.
cd /d "%_hbs_root%"
if errorlevel 1 goto :no_root
call "%_hbs_root%\ops\env.cmd"
if errorlevel 1 goto :refused

set "_hbs_args=build --release --locked"
for %%p in (%_hbs_packages%) do call :append -p %%p
for %%b in (%_hbs_bins%) do call :append --bin %%b
call "%_hbs_root%\tools\cargo.cmd" %_hbs_args%
set "_hbs_code=%ERRORLEVEL%"
if not "%_hbs_code%"=="0" goto :build_failed
set "_hbs_missing="
for %%b in (%_hbs_bins%) do call :check_built %%b
if defined _hbs_missing goto :not_built
for %%f in (%_hbs_folders%) do call :check_folder %%f
if defined _hbs_missing goto :no_folder

if exist "%_hbs_app%\" goto :remove
if exist "%_hbs_app%" goto :app_is_file
goto :lay_out
:remove
rd /s /q "%_hbs_app%"
if exist "%_hbs_app%" goto :remove_failed
:lay_out
mkdir "%_hbs_app%"
if errorlevel 1 goto :mkdir_failed
set "_hbs_failed="
for %%b in (%_hbs_bins%) do if not defined _hbs_failed call :copy_exe %%b
if defined _hbs_failed goto :copy_failed
for %%f in (%_hbs_folders%) do if not defined _hbs_failed call :copy_folder %%f
if defined _hbs_failed goto :copy_failed
echo [build-app] OK: target\app\ is laid out; start target\app\hbstudio.exe
exit /b 0

:argument
echo [build-app] REFUSED: ops\build-app.cmd takes no argument.
exit /b 2

:no_root
setlocal EnableDelayedExpansion
echo [build-app] REFUSED: cannot change to the tree's root folder !_hbs_root!; nothing was built.
exit /b 1

:refused
echo [build-app] REFUSED: ops\env.cmd refused (the line above says why); nothing was built.
exit /b 1

:build_failed
echo [build-app] FAILED: the build failed (tools\cargo.cmd exit %_hbs_code%); target\app\ was not changed.
exit /b 1

:not_built
echo [build-app] FAILED: the build left no target\release\%_hbs_missing%; target\app\ was not changed.
exit /b 1

:no_folder
echo [build-app] FAILED: this tree has no folder %_hbs_missing%\; target\app\ was not changed.
exit /b 1

:app_is_file
echo [build-app] FAILED: target\app is a file, not a folder; remove it, then run again.
exit /b 1

:remove_failed
echo [build-app] FAILED: could not remove the old target\app\ (is a program in it still running?); target\app\ is incomplete.
exit /b 1

:mkdir_failed
echo [build-app] FAILED: could not create target\app\.
exit /b 1

:copy_failed
echo [build-app] FAILED: copying %_hbs_failed% into target\app\ failed (the lines above say why); target\app\ is incomplete.
exit /b 1

rem ---- subroutines ---------------------------------------------------------------------------

:append
rem Appends the arguments %1 %2 to _hbs_args.
set "_hbs_args=%_hbs_args% %~1 %~2"
exit /b 0

:check_built
rem Sets _hbs_missing to %1.exe when the build left no such file in target\release\.
if defined _hbs_missing exit /b 0
if exist "%_hbs_release%\%~1.exe\" (set "_hbs_missing=%~1.exe" & exit /b 0)
if not exist "%_hbs_release%\%~1.exe" set "_hbs_missing=%~1.exe"
exit /b 0

:check_folder
rem Sets _hbs_missing to %1 when the tree has no such folder.
if defined _hbs_missing exit /b 0
if not exist "%_hbs_root%\%~1\" set "_hbs_missing=%~1"
exit /b 0

:copy_exe
rem Copies target\release\%1.exe into target\app\; sets _hbs_failed when that fails.
copy /b /y "%_hbs_release%\%~1.exe" "%_hbs_app%\%~1.exe" >nul
if errorlevel 1 (set "_hbs_failed=target\release\%~1.exe" & exit /b 0)
echo [build-app] target\app\%~1.exe
exit /b 0

:copy_folder
rem Copies the folder %1 of the tree, with every file and folder in it (hidden ones too), into
rem target\app\; sets _hbs_failed when that fails.
"%SystemRoot%\System32\xcopy.exe" "%_hbs_root%\%~1" "%_hbs_app%\%~1\" /e /i /h /k /q /y >nul
if errorlevel 1 (set "_hbs_failed=%~1\" & exit /b 0)
echo [build-app] target\app\%~1\ (a copy of %~1\)
exit /b 0
