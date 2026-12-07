@echo off
rem Build the product executables and lay out the app folder target\app\ of this tree, from
rem cmd.exe: the cmd.exe entry of ops\build-app.ps1, with the same argument, layout and steps.
rem
rem   ops\build-app.cmd          a release build (cargo's release profile, target\release\)
rem   ops\build-app.cmd dev      a dev build (cargo's dev profile, target\debug\), for quick checks
rem
rem Then start target\app\hbstudio.exe. It builds the tree it lies in, whatever the current folder
rem (the calling session keeps its folder and its environment), and in this order:
rem   1. Runs ops\env.cmd in the tree's root folder; it stops when a check fails.
rem   2. tools\cargo.cmd build --release --locked (dev: build --locked), with -p and --bin for each
rem      executable, each debugger driver and each pack program below, under the rules of
rem      tools\cargo.cmd for the tree:
rem      in the multi-worktree arrangement a shared slot, four jobs and the 30 GB disk check; in any
rem      other tree (a clone, or a source bundle without .git, which needs no git at all) cargo as
rem      given.
rem   3. Checks that the build left each executable, each debugger driver and each pack program in
rem      target\release\ (dev: target\debug\), and that the tree has each folder and each notice
rem      below, the folder third-party\, the pack.toml of each debugger pack template, the
rem      pack.toml of each product pack with a program and the manual docs\manual\README.md.
rem   4. Removes target\app\ when it is there (that folder only; rd does not follow a link) and
rem      lays it out anew:
rem        hbstudio.exe            the app
rem        hbs.exe                 beside hbstudio.exe (hbs_files::engine_path)
rem        hbs-sim.exe             beside hbs.exe (hbs_cli Install::sim_host)
rem        hbs-driver-std.exe      beside hbs.exe (Install::driver_std)
rem        hbs_knowledge_mcp.exe   beside hbs.exe (hbstudio AppInputs::conversation_places)
rem        hbs_control_mcp.exe     beside hbs.exe (the same)
rem        packs\                  a copy of packs\ of this tree (hbs_files::PRODUCT_PACKS), and
rem                                in the folder of each product pack with a program the program
rem                                that pack lists: packs\calc\bin\hbs-cmd-calc.exe, the program
rem                                of the calc commands (hbs_files::PRODUCT_PROGRAM_PACKS)
rem        templates\              a copy of templates\ of this tree (the place Install::templates
rem                                forms; the manual says the driver template packs are there),
rem                                and in the folder of each debugger pack template the debugger
rem                                driver that template lists: templates\rsp_debugger\
rem                                hbs-driver-gdb.exe and templates\t32_debugger\hbs-driver-t32.exe
rem                                (a debugger driver runs only as a file its pack lists, from
rem                                that pack's folder; the manual, "Debugger packs")
rem        manual\                 a copy of docs\manual\ of this tree: the manual README.md and the
rem                                pictures it shows (images\); the app opens manual\README.md
rem                                beside the engine (Help: Manual, hbstudio MANUAL_IN_APP_FOLDER;
rem                                policy appFolder.manual)
rem        notices\                the licenses of the repository and the notices of the
rem                                third-party code, values and files the executables carry, each
rem                                at its path in the tree, and a copy of third-party\: the license
rem                                texts of the packages the executables link (policy
rem                                appFolder.notices; no program reads them, they are for the
rem                                people the folder goes to)
rem        DEV-BUILD.txt           only in a dev build: says so, and that the folder is not for
rem                                distribution (the same bytes as ops\build-app.ps1 writes)
rem Not laid out: the test executables (hbs-sim-faults.exe, hbs-adapter-rig.exe, hbs-peer.exe).
rem The gate (layers stage, policy appFolder) checks that this layout is the one the code forms,
rem that the notices are those of the policy, that third-party\ holds what tools\third-party.ps1
rem writes, that the manual's folder holds every picture it shows and that ops\build-app.ps1 names
rem the same, the pack programs and the manual among them;
rem tools\test-gate.ps1 runs both and checks that they lay out the same files, the debugger drivers
rem in their templates' folders and the pack programs in their packs' folders among them.
rem
rem No setting and no environment variable of its own; no other output folder.
rem Exit code: 0 when target\app\ is laid out; 1 when the shell check, the build or the layout fails,
rem with a last line "[build-app] REFUSED: ..." or "[build-app] FAILED: ..." that says why (target\app\
rem is not touched before the build has succeeded); 2 when it is given another argument than dev, an
rem empty one ("") among them, or more than one.
rem
rem Keep this file ASCII only, with CRLF line ends (the gate's format stage checks both).
setlocal EnableExtensions DisableDelayedExpansion
set "_hbs_dev="
if "%~1"=="dev" goto :dev_argument
if not "%~1"=="" goto :argument
rem An empty argument ("") is one too: the line above drops its quotes, the line below keeps them.
set "_hbs_argument=%1"
if defined _hbs_argument goto :argument
goto :arguments_read
:dev_argument
rem dev, and nothing after it; an empty argument ("") after it is one too.
if not "%~2"=="" goto :argument
set "_hbs_argument=%2"
if defined _hbs_argument goto :argument
set "_hbs_dev=1"
:arguments_read
for %%I in ("%~dp0..") do set "_hbs_root=%%~fI"
if "%_hbs_root:~-1%"=="\" set "_hbs_root=%_hbs_root%."
set "_hbs_built=release"
if defined _hbs_dev set "_hbs_built=debug"
set "_hbs_output=%_hbs_root%\target\%_hbs_built%"
set "_hbs_app=%_hbs_root%\target\app"
rem The executables (<bin>.exe) and the packages that build them, in the same order.
set "_hbs_bins=hbstudio hbs hbs-sim hbs-driver-std hbs_knowledge_mcp hbs_control_mcp"
set "_hbs_packages=hbstudio hbs_cli hbs_simhost hbs_driver_std hbs_knowledge_mcp hbs_control_mcp"
rem The folders copied from the tree's root.
set "_hbs_folders=packs templates"
rem The debugger drivers, each <package>:<bin>:<template>: the package and the bin target that
rem builds <bin>.exe, and the debugger pack template below templates\ whose pack.toml lists and
rem runs it; each is copied into that template's folder of the app folder (as in ops\build-app.ps1).
set "_hbs_debuggers=hbs_driver_gdb:hbs-driver-gdb:rsp_debugger hbs_driver_t32:hbs-driver-t32:t32_debugger"
rem The pack programs, each <package>:<bin>:<pack>: the package and the bin target that builds
rem <bin>.exe, and the product pack below packs\ that lists it as bin/<bin>.exe
rem (hbs_files::PRODUCT_PROGRAM_PACKS); each is copied into packs\<pack>\bin\ of the app folder (as
rem in ops\build-app.ps1; the gate compares).
set "_hbs_pack_programs=hbs_cmd_calc:hbs-cmd-calc:calc"
rem The notices: files of the tree, each copied to its path below target\app\notices\ (the policy
rem entry appFolder.notices of tools\policy\layers.json names them; the gate compares).
set "_hbs_notice_folder=notices"
set "_hbs_notices=LICENSE-MIT LICENSE-APACHE crates\hbs_ui\NOTICE.md crates\hbs_ui\assets\LICENSE-ONE-MIT crates\hbs_ui\assets\LICENSE-GPUI-APACHE crates\hbs_ui\assets\fonts\OFL-IBM.txt crates\hbs_ui\assets\fonts\OFL-D2Coding.txt crates\hbs_ui\assets\lucide\LICENSE crates\hbs_shell\NOTICE.md crates\hbs_shell\LICENSE-GPUI-APACHE"
rem The license texts of the third-party packages the executables link: the tree's folder of that
rem name, copied whole to target\app\notices\third-party\ (policy appFolder.notices.thirdParty;
rem tools\third-party.ps1 writes the folder, the gate checks it).
set "_hbs_third_party=third-party"
rem The manual: the tree's folder that holds it (paths with '\'), copied whole to
rem target\app\<folder>\, where the app opens <folder>\<file> beside the engine (hbstudio
rem MANUAL_IN_APP_FOLDER; the policy entry appFolder.manual names the tree's folder; the gate
rem compares).
set "_hbs_manual_from=docs\manual"
set "_hbs_manual_folder=manual"
set "_hbs_manual_file=README.md"
rem The file a dev build's app folder holds (its lines are in :write_dev_marker).
set "_hbs_dev_marker=DEV-BUILD.txt"

rem setlocal saved the current folder: the end of this script gives it back.
cd /d "%_hbs_root%"
if errorlevel 1 goto :no_root
call "%_hbs_root%\ops\env.cmd"
if errorlevel 1 goto :refused

set "_hbs_args=build --release --locked"
if defined _hbs_dev set "_hbs_args=build --locked"
for %%p in (%_hbs_packages%) do call :append -p %%p
for %%d in (%_hbs_debuggers% %_hbs_pack_programs%) do call :append_part -p %%d 1
for %%b in (%_hbs_bins%) do call :append --bin %%b
for %%d in (%_hbs_debuggers% %_hbs_pack_programs%) do call :append_part --bin %%d 2
call "%_hbs_root%\tools\cargo.cmd" %_hbs_args%
set "_hbs_code=%ERRORLEVEL%"
if not "%_hbs_code%"=="0" goto :build_failed
set "_hbs_missing="
for %%b in (%_hbs_bins%) do call :check_built %%b
for %%d in (%_hbs_debuggers% %_hbs_pack_programs%) do call :check_part_built %%d
if defined _hbs_missing goto :not_built
for %%f in (%_hbs_folders%) do call :check_folder %%f
if defined _hbs_missing goto :no_folder
for %%n in (%_hbs_notices%) do call :check_notice %%n
if defined _hbs_missing goto :no_notice
call :check_folder %_hbs_third_party%
if defined _hbs_missing goto :no_folder
for %%d in (%_hbs_debuggers%) do call :check_template %%d
if defined _hbs_missing goto :no_notice
for %%d in (%_hbs_pack_programs%) do call :check_pack %%d
if defined _hbs_missing goto :no_notice
call :check_notice %_hbs_manual_from%\%_hbs_manual_file%
if defined _hbs_missing goto :no_notice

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
for %%d in (%_hbs_debuggers%) do if not defined _hbs_failed call :copy_debugger %%d
if defined _hbs_failed goto :copy_failed
for %%d in (%_hbs_pack_programs%) do if not defined _hbs_failed call :copy_program %%d
if defined _hbs_failed goto :copy_failed
call :copy_manual
if defined _hbs_failed goto :copy_failed
for %%n in (%_hbs_notices%) do if not defined _hbs_failed call :copy_notice %%n
if defined _hbs_failed goto :copy_failed
call :copy_third_party
if defined _hbs_failed goto :copy_failed
echo [build-app] target\app\%_hbs_notice_folder%\ (the licenses and notices, each at its path in the tree, and a copy of %_hbs_third_party%\)
if defined _hbs_dev goto :dev_done
echo [build-app] OK: target\app\ is laid out; start target\app\hbstudio.exe
exit /b 0

:dev_done
call :write_dev_marker
if defined _hbs_failed goto :marker_failed
echo [build-app] target\app\%_hbs_dev_marker% (a dev build, not for distribution)
echo [build-app] OK: target\app\ is laid out from a dev build (not for distribution); start target\app\hbstudio.exe
exit /b 0

:argument
echo [build-app] REFUSED: ops\build-app.cmd takes no argument (a release build) or the one argument dev (a dev build).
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
echo [build-app] FAILED: the build left no target\%_hbs_built%\%_hbs_missing%; target\app\ was not changed.
exit /b 1

:no_folder
echo [build-app] FAILED: this tree has no folder %_hbs_missing%\; target\app\ was not changed.
exit /b 1

:no_notice
echo [build-app] FAILED: this tree has no file %_hbs_missing%; target\app\ was not changed.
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

:marker_failed
echo [build-app] FAILED: writing target\app\%_hbs_dev_marker% failed (the lines above say why); target\app\ is incomplete.
exit /b 1

rem ---- subroutines ---------------------------------------------------------------------------

:append
rem Appends the arguments %1 %2 to _hbs_args.
set "_hbs_args=%_hbs_args% %~1 %~2"
exit /b 0

:append_part
rem Appends %1 and the part %3 (1: the package, 2: the bin) of the debugger driver or pack program
rem %2 to _hbs_args.
for /f "tokens=1-3 delims=:" %%a in ("%~2") do (
    if "%~3"=="1" call :append %1 %%a
    if "%~3"=="2" call :append %1 %%b
)
exit /b 0

:check_built
rem Sets _hbs_missing to %1.exe when the build left no such file in its output folder.
if defined _hbs_missing exit /b 0
if exist "%_hbs_output%\%~1.exe\" (set "_hbs_missing=%~1.exe" & exit /b 0)
if not exist "%_hbs_output%\%~1.exe" set "_hbs_missing=%~1.exe"
exit /b 0

:check_part_built
rem :check_built for the bin of the debugger driver or pack program %1.
for /f "tokens=1-3 delims=:" %%a in ("%~1") do call :check_built %%b
exit /b 0

:check_folder
rem Sets _hbs_missing to %1 when the tree has no such folder.
if defined _hbs_missing exit /b 0
if not exist "%_hbs_root%\%~1\" set "_hbs_missing=%~1"
exit /b 0

:check_notice
rem Sets _hbs_missing to %1 when the tree has no such file (a folder of that name is none).
if defined _hbs_missing exit /b 0
if exist "%_hbs_root%\%~1\" (set "_hbs_missing=%~1" & exit /b 0)
if not exist "%_hbs_root%\%~1" set "_hbs_missing=%~1"
exit /b 0

:check_template
rem :check_notice for the pack.toml of the template of the debugger driver %1.
for /f "tokens=1-3 delims=:" %%a in ("%~1") do call :check_notice templates\%%c\pack.toml
exit /b 0

:check_pack
rem :check_notice for the pack.toml of the product pack of the pack program %1.
for /f "tokens=1-3 delims=:" %%a in ("%~1") do call :check_notice packs\%%c\pack.toml
exit /b 0

:copy_exe
rem Copies %1.exe of the build's output folder into target\app\; sets _hbs_failed when that fails.
copy /b /y "%_hbs_output%\%~1.exe" "%_hbs_app%\%~1.exe" >nul
if errorlevel 1 (set "_hbs_failed=target\%_hbs_built%\%~1.exe" & exit /b 0)
echo [build-app] target\app\%~1.exe
exit /b 0

:copy_debugger
rem Copies the bin of the debugger driver %1 from the build's output folder into the folder of its
rem template in target\app\templates\; sets _hbs_failed when that fails.
for /f "tokens=1-3 delims=:" %%a in ("%~1") do (
    set "_hbs_dbin=%%b"
    set "_hbs_dtemplate=%%c"
)
copy /b /y "%_hbs_output%\%_hbs_dbin%.exe" "%_hbs_app%\templates\%_hbs_dtemplate%\%_hbs_dbin%.exe" >nul
if errorlevel 1 (set "_hbs_failed=target\%_hbs_built%\%_hbs_dbin%.exe" & exit /b 0)
echo [build-app] target\app\templates\%_hbs_dtemplate%\%_hbs_dbin%.exe (the driver of the debugger pack template %_hbs_dtemplate%)
exit /b 0

:copy_program
rem Copies the bin of the pack program %1 from the build's output folder into the folder bin\ of
rem its pack in target\app\packs\, making that folder; sets _hbs_failed when that fails.
for /f "tokens=1-3 delims=:" %%a in ("%~1") do (
    set "_hbs_pbin=%%b"
    set "_hbs_ppack=%%c"
)
if not exist "%_hbs_app%\packs\%_hbs_ppack%\bin\" mkdir "%_hbs_app%\packs\%_hbs_ppack%\bin"
if not exist "%_hbs_app%\packs\%_hbs_ppack%\bin\" (set "_hbs_failed=target\%_hbs_built%\%_hbs_pbin%.exe" & exit /b 0)
copy /b /y "%_hbs_output%\%_hbs_pbin%.exe" "%_hbs_app%\packs\%_hbs_ppack%\bin\%_hbs_pbin%.exe" >nul
if errorlevel 1 (set "_hbs_failed=target\%_hbs_built%\%_hbs_pbin%.exe" & exit /b 0)
echo [build-app] target\app\packs\%_hbs_ppack%\bin\%_hbs_pbin%.exe (the program of the product pack %_hbs_ppack%)
exit /b 0

:copy_folder
rem Copies the folder %1 of the tree, with every file and folder in it (hidden ones too), into
rem target\app\; sets _hbs_failed when that fails.
"%SystemRoot%\System32\xcopy.exe" "%_hbs_root%\%~1" "%_hbs_app%\%~1\" /e /i /h /k /q /y >nul
if errorlevel 1 (set "_hbs_failed=%~1\" & exit /b 0)
echo [build-app] target\app\%~1\ (a copy of %~1\)
exit /b 0

:copy_manual
rem Copies the tree's folder of the manual, with every file and folder in it (hidden ones too), to
rem target\app\%_hbs_manual_folder%\; sets _hbs_failed when that fails.
"%SystemRoot%\System32\xcopy.exe" "%_hbs_root%\%_hbs_manual_from%" "%_hbs_app%\%_hbs_manual_folder%\" /e /i /h /k /q /y >nul
if errorlevel 1 (set "_hbs_failed=%_hbs_manual_from%\" & exit /b 0)
echo [build-app] target\app\%_hbs_manual_folder%\ (a copy of %_hbs_manual_from%\: the manual %_hbs_manual_file% and its pictures)
exit /b 0

:copy_notice
rem Copies the file %1 of the tree to the same path below target\app\notices\, making the
rem folders it needs; sets _hbs_failed when that fails.
for %%D in ("%_hbs_app%\%_hbs_notice_folder%\%~1") do set "_hbs_to=%%~dpD"
if not exist "%_hbs_to%" mkdir "%_hbs_to%"
if not exist "%_hbs_to%" (set "_hbs_failed=%~1" & exit /b 0)
copy /b /y "%_hbs_root%\%~1" "%_hbs_app%\%_hbs_notice_folder%\%~1" >nul
if errorlevel 1 (set "_hbs_failed=%~1" & exit /b 0)
exit /b 0

:copy_third_party
rem Copies the tree's folder %_hbs_third_party%, with every file and folder in it (hidden ones
rem too), to target\app\notices\%_hbs_third_party%\; sets _hbs_failed when that fails.
"%SystemRoot%\System32\xcopy.exe" "%_hbs_root%\%_hbs_third_party%" "%_hbs_app%\%_hbs_notice_folder%\%_hbs_third_party%\" /e /i /h /k /q /y >nul
if errorlevel 1 (set "_hbs_failed=%_hbs_third_party%\" & exit /b 0)
exit /b 0

:write_dev_marker
rem Writes target\app\DEV-BUILD.txt with the lines ops\build-app.ps1 writes (ASCII, CRLF); sets
rem _hbs_failed when the file is not there after.
>"%_hbs_app%\%_hbs_dev_marker%" echo dev build: this app folder was laid out from the dev profile of cargo, target\debug\
>>"%_hbs_app%\%_hbs_dev_marker%" echo for checks on this PC only, not for distribution
>>"%_hbs_app%\%_hbs_dev_marker%" echo ops\package-app.ps1 and ops\package-app.cmd pack a release build
if not exist "%_hbs_app%\%_hbs_dev_marker%" set "_hbs_failed=%_hbs_dev_marker%"
exit /b 0
