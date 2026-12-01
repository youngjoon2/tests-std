@echo off
rem First preparation of a PC for building hbstudio, from cmd.exe (docs\process\setup.md, section 11).
rem
rem   ops\setup.cmd          checks only: one line per prerequisite, what is there and what to do
rem   ops\setup.cmd apply    first does what this repository can do itself (below), then checks
rem
rem Each check looks where the build looks:
rem   git           git.exe in a folder of PATH (tools\cargo.cmd and this script run it)
rem   rustup        rustup.exe in %USERPROFILE%\.cargo\bin, the fixed place of ops\env.cmd
rem   toolchain     1.98.1-x86_64-pc-windows-msvc with rustfmt and clippy (rustup toolchain list,
rem                 rustup component list --installed)
rem   MSVC linker   rustc of that toolchain links a test program: rustc finds link.exe and the
rem                 Windows SDK libraries itself, so this asks rustc
rem   fxc.exe       as gpui_windows's build script finds it for release builds: GPUI_FXC_PATH when
rem                 it names something that exists, else where.exe fxc.exe, else bin\<newest
rem                 version>\x64\fxc.exe below the Windows 10 SDK folder that the registry names
rem   C# compiler   csc.exe of the .NET Framework 4, which tools\cargo.cmd builds its helper with
rem   override      a rustup override for the repository root with the pinned toolchain
rem   git config    core.autocrlf false, core.longpaths true, core.quotepath false,
rem                 merge.conflictstyle zdiff3 (local: all worktrees share them)
rem   hook          <git common dir>\hooks\pre-commit has the bytes of ops\hooks\pre-commit
rem   cargo-deny    reported only: the gate needs it, building does not
rem The checks write only below target\hbs-setup\ (the test program and the tools' answers).
rem
rem apply does only this, and only for what is not in place yet:
rem   - git config --local for the four settings;
rem   - copies ops\hooks\pre-commit to <git common dir>\hooks\pre-commit, as
rem     ops\worktree.ps1 -Action Hook does;
rem   - when rustup is there: rustup toolchain install 1.98.1-x86_64-pc-windows-msvc
rem     --component rustfmt --component clippy --no-self-update (rustup fetches the toolchain),
rem     then, with the toolchain in place, rustup override set 1.98.1-x86_64-pc-windows-msvc
rem     --path <repository root>.
rem It never installs git, rustup, Visual Studio or a Windows SDK, never changes the machine's
rem default toolchain, never updates rustup itself, downloads nothing itself and never runs cargo.
rem Exit code: 0 when everything is in place (cargo-deny is not counted), 1 when something is
rem missing or could not be checked, 2 when it cannot run (a wrong argument; an empty one ("")
rem is one, also after apply).
rem
rem Keep this file ASCII only, with CRLF line ends (the gate's format stage checks both).
setlocal EnableExtensions DisableDelayedExpansion
set "_hbs_mode=check"
rem An empty argument ("") is one too: the two lines below keep the quotes of each argument,
rem so "" is defined there (ops\build-app.cmd reads its arguments the same way).
set "_hbs_first=%1"
set "_hbs_second=%2"
if not defined _hbs_first goto :mode_known
if /i "%~1"=="apply" if not defined _hbs_second (set "_hbs_mode=apply" & goto :mode_known)
echo [setup] REFUSED: ops\setup.cmd takes no argument (check only) or apply.
exit /b 2

:mode_known
for %%I in ("%~dp0..") do set "_hbs_root=%%~fI"
set "_hbs_want=1.98.1-x86_64-pc-windows-msvc"
set "_hbs_bin=%USERPROFILE%\.cargo\bin"
set "_hbs_csc=%SystemRoot%\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
set "_hbs_tmp=%_hbs_root%\target\hbs-setup"
set "_hbs_git="
for %%G in (git.exe) do set "_hbs_git=%%~$PATH:G"
if not exist "%_hbs_tmp%\" mkdir "%_hbs_tmp%" 2>nul
if not exist "%_hbs_tmp%\" goto :no_tmp
set "_hbs_pass=check"
call :checks
if "%_hbs_mode%"=="check" goto :summary
echo [setup] apply:
call :fixes
echo [setup] after apply:
call :checks

:summary
if "%_hbs_open%"=="0" (echo [setup] READY: everything above is in place& exit /b 0)
echo [setup] NOT READY: %_hbs_open% item(s) above are missing or could not be checked
exit /b 1

:no_tmp
setlocal EnableDelayedExpansion
echo [setup] REFUSED: cannot create !_hbs_tmp! for the checks' files.
exit /b 2

rem ---- the passes ---------------------------------------------------------------------------

:checks
rem Prints one line per item and counts what is not in place.
set "_hbs_pass=check"
set "_hbs_open=0"
call :check_git
call :check_rustup
call :check_toolchain
call :check_linker
call :check_fxc
call :check_csc
call :check_override
call :check_config
call :check_hook
call :check_deny
exit /b 0

:fixes
rem The same checks for the items apply may change; where one is not in place, the fix runs
rem instead of the line. The toolchain comes before the override.
set "_hbs_pass=fix"
call :check_config
call :check_hook
if defined _hbs_rustup call :check_toolchain
if defined _hbs_rustup call :check_override
set "_hbs_pass=check"
exit /b 0

:say
rem One line: %1 is ok, missing, unchecked or info; the item and the text are in _hbs_item and
rem _hbs_text. The fix pass prints none.
if "%_hbs_pass%"=="fix" exit /b 0
setlocal EnableDelayedExpansion
set "_hbs_status=%~1          "
echo [setup] !_hbs_status:~0,10!!_hbs_item!: !_hbs_text!
endlocal
if /i not "%~1"=="ok" if /i not "%~1"=="info" set /a "_hbs_open+=1"
exit /b 0

:say_ok
call :say ok
exit /b 0

:say_missing
call :say missing
exit /b 0

:say_unchecked
call :say unchecked
exit /b 0

:say_info
call :say info
exit /b 0

rem ---- the items ----------------------------------------------------------------------------

:check_git
set "_hbs_item=git"
set "_hbs_text=git.exe is in no folder of PATH. To do: install Git for Windows (https://git-scm.com), open a new cmd.exe and run ops\setup.cmd again"
if not defined _hbs_git goto :say_missing
"%_hbs_git%" --version > "%_hbs_tmp%\git.txt" 2>&1
set "_hbs_text="
for /f "usebackq delims=" %%v in ("%_hbs_tmp%\git.txt") do if not defined _hbs_text set "_hbs_text=%%v"
goto :say_ok

:check_rustup
set "_hbs_item=rustup"
set "_hbs_rustup="
set "_hbs_text=no rustup.exe in %%USERPROFILE%%\.cargo\bin. To do: install rustup (rustup-init.exe from https://rustup.rs; --default-toolchain none adds no other toolchain), open a new cmd.exe and run ops\setup.cmd again"
if not exist "%_hbs_bin%\rustup.exe" goto :say_missing
set "_hbs_rustup=1"
set "_hbs_text=rustup.exe in %%USERPROFILE%%\.cargo\bin"
goto :say_ok

:check_toolchain
set "_hbs_item=toolchain"
set "_hbs_installed="
set "_hbs_text=needs rustup"
if not defined _hbs_rustup goto :say_unchecked
"%_hbs_bin%\rustup.exe" toolchain list > "%_hbs_tmp%\toolchains.txt" 2>nul
for /f "usebackq tokens=1" %%t in ("%_hbs_tmp%\toolchains.txt") do if /i "%%t"=="%_hbs_want%" set "_hbs_installed=1"
set "_hbs_text=%_hbs_want% is not installed"
if not defined _hbs_installed goto :toolchain_missing
set "_hbs_fmt="
set "_hbs_clippy="
"%_hbs_bin%\rustup.exe" component list --installed --toolchain %_hbs_want% > "%_hbs_tmp%\components.txt" 2>nul
for /f "usebackq tokens=1" %%c in ("%_hbs_tmp%\components.txt") do (
    if /i "%%c"=="rustfmt-x86_64-pc-windows-msvc" set "_hbs_fmt=1"
    if /i "%%c"=="clippy-x86_64-pc-windows-msvc" set "_hbs_clippy=1"
)
set "_hbs_text=%_hbs_want% lacks rustfmt or clippy"
if not defined _hbs_fmt goto :toolchain_missing
if not defined _hbs_clippy goto :toolchain_missing
set "_hbs_text=%_hbs_want% with rustfmt and clippy"
goto :say_ok
:toolchain_missing
if "%_hbs_pass%"=="fix" goto :fix_toolchain
set "_hbs_text=%_hbs_text%. To do: ops\setup.cmd apply (it runs: rustup toolchain install %_hbs_want% --component rustfmt --component clippy --no-self-update)"
goto :say_missing
:fix_toolchain
echo ^> rustup toolchain install %_hbs_want% --component rustfmt --component clippy --no-self-update
"%_hbs_bin%\rustup.exe" toolchain install %_hbs_want% --component rustfmt --component clippy --no-self-update
set "_hbs_code=%ERRORLEVEL%"
if not "%_hbs_code%"=="0" echo [setup] rustup toolchain install failed (exit %_hbs_code%)
exit /b 0

:check_linker
set "_hbs_item=MSVC linker"
set "_hbs_text=needs the toolchain %_hbs_want%"
if not defined _hbs_installed goto :say_unchecked
set "_hbs_text=needs rustc.exe in %%USERPROFILE%%\.cargo\bin"
if not exist "%_hbs_bin%\rustc.exe" goto :say_unchecked
> "%_hbs_tmp%\probe.rs" echo fn main() {}
if exist "%_hbs_tmp%\probe.exe" del /f /q "%_hbs_tmp%\probe.exe" >nul 2>&1
rem +toolchain: the test program is built with the pinned toolchain whatever the override says.
"%_hbs_bin%\rustc.exe" +%_hbs_want% --edition 2021 -o "%_hbs_tmp%\probe.exe" "%_hbs_tmp%\probe.rs" > "%_hbs_tmp%\probe.log" 2>&1
set "_hbs_code=%ERRORLEVEL%"
set "_hbs_text=rustc %_hbs_want% linked a test program"
if "%_hbs_code%"=="0" goto :say_ok
set "_hbs_text=rustc %_hbs_want% could not link a test program (exit %_hbs_code%; target\hbs-setup\probe.log says why). To do: install the Visual Studio 2022 Build Tools with the workload 'Desktop development with C++' (MSVC and a Windows SDK), then run ops\setup.cmd again"
goto :say_missing

:check_fxc
set "_hbs_item=fxc.exe"
if not defined GPUI_FXC_PATH goto :fxc_where
if not exist "%GPUI_FXC_PATH%" goto :fxc_where
set "_hbs_text=%GPUI_FXC_PATH% (GPUI_FXC_PATH)"
goto :say_ok
:fxc_where
set "_hbs_n=0"
set "_hbs_found="
"%SystemRoot%\System32\where.exe" fxc.exe > "%_hbs_tmp%\where.txt" 2>nul
set "_hbs_code=%ERRORLEVEL%"
if not "%_hbs_code%"=="0" goto :fxc_sdk
for /f "usebackq delims=" %%f in ("%_hbs_tmp%\where.txt") do (
    set /a "_hbs_n+=1"
    if not defined _hbs_found set "_hbs_found=%%f"
)
set "_hbs_text=%_hbs_found% (where.exe fxc.exe)"
if "%_hbs_n%"=="1" goto :say_ok
set "_hbs_text=where.exe finds %_hbs_n% fxc.exe, and gpui's build script reads its whole answer as one path. To do: keep one folder with fxc.exe on PATH"
goto :say_missing
:fxc_sdk
set "_hbs_kits="
"%SystemRoot%\System32\reg.exe" query "HKLM\SOFTWARE\WOW6432Node\Microsoft\Microsoft SDKs\Windows\v10.0" /v InstallationFolder > "%_hbs_tmp%\sdk.txt" 2>nul
for /f "usebackq tokens=1,2,*" %%a in ("%_hbs_tmp%\sdk.txt") do if /i "%%a"=="InstallationFolder" set "_hbs_kits=%%c"
set "_hbs_text=no fxc.exe on PATH and no Windows 10 SDK in the registry. To do: install a Windows 10 or 11 SDK (Visual Studio Installer, Individual components); release builds of the app need fxc.exe"
if not defined _hbs_kits goto :say_missing
if not "%_hbs_kits:~-1%"=="\" set "_hbs_kits=%_hbs_kits%\"
set "_hbs_best="
set "_hbs_bestkey="
for /d %%v in ("%_hbs_kits%bin\*") do call :sdk_version "%%~nxv"
if not defined _hbs_best goto :say_missing
set "_hbs_found=%_hbs_kits%bin\%_hbs_best%\x64\fxc.exe"
set "_hbs_text=%_hbs_found% (newest Windows SDK)"
if exist "%_hbs_found%" goto :say_ok
set "_hbs_text=%_hbs_found% does not exist, and gpui's build script looks only there. To do: add the Windows SDK for x64 (Visual Studio Installer, Individual components); release builds of the app need fxc.exe"
goto :say_missing

:sdk_version
rem Keeps in _hbs_best the folder name %1 when its numeric parts are not lower than the best so
rem far, compared as lists of numbers like gpui's build script does (parts that are not numbers do
rem not count; of equal names the later one wins, as its sort keeps the order).
setlocal EnableDelayedExpansion
set "_hbs_key="
for /f "tokens=1-8 delims=." %%a in ("%~1") do for %%p in (%%a %%b %%c %%d %%e %%f %%g %%h) do call :sdk_part %%p
if "!_hbs_key!" GEQ "!_hbs_bestkey!" (endlocal & set "_hbs_best=%~1" & set "_hbs_bestkey=%_hbs_key%" & exit /b 0)
endlocal
exit /b 0

:sdk_part
rem Appends %1 to _hbs_key as ten digits when it is a number.
for /f "delims=0123456789" %%z in ("%~1") do exit /b 0
set "_hbs_pad=0000000000%~1"
set "_hbs_key=!_hbs_key!.!_hbs_pad:~-10!"
exit /b 0

:check_csc
set "_hbs_item=C# compiler"
set "_hbs_text=csc.exe of the .NET Framework 4, which tools\cargo.cmd builds its token helper with"
if exist "%_hbs_csc%" goto :say_ok
set "_hbs_text=no csc.exe in the .NET Framework 4 folder of Windows; tools\cargo.cmd builds its token helper with it. To do: repair the .NET Framework 4.8 of Windows"
goto :say_missing

:check_override
set "_hbs_item=override"
set "_hbs_text=needs rustup"
if not defined _hbs_rustup goto :say_unchecked
set "_hbs_have="
"%_hbs_bin%\rustup.exe" override list > "%_hbs_tmp%\overrides.txt" 2>nul
rem Lines are "<folder><spaces><TAB><toolchain>".
for /f "usebackq tokens=1,2 delims=	" %%a in ("%_hbs_tmp%\overrides.txt") do (
    set "_hbs_entry=%%a"
    set "_hbs_entrytc=%%b"
    call :override_entry
)
set "_hbs_text=%_hbs_want% for %_hbs_root%"
if /i "%_hbs_have%"=="%_hbs_want%" goto :say_ok
if "%_hbs_pass%"=="fix" goto :fix_override
set "_hbs_text=no rustup override for %_hbs_root%"
if defined _hbs_have set "_hbs_text=the rustup override for %_hbs_root% is %_hbs_have%"
set "_hbs_text=%_hbs_text%. To do: ops\setup.cmd apply (it runs: rustup override set %_hbs_want% --path %_hbs_root%)"
goto :say_missing
:fix_override
rem Only with the toolchain in place, so that setting the override never installs anything.
set "_hbs_now="
"%_hbs_bin%\rustup.exe" toolchain list > "%_hbs_tmp%\toolchains.txt" 2>nul
for /f "usebackq tokens=1" %%t in ("%_hbs_tmp%\toolchains.txt") do if /i "%%t"=="%_hbs_want%" set "_hbs_now=1"
if not defined _hbs_now (echo [setup] the override is not set: %_hbs_want% is not installed& exit /b 0)
setlocal EnableDelayedExpansion
echo ^> rustup override set !_hbs_want! --path !_hbs_root!
endlocal
"%_hbs_bin%\rustup.exe" override set %_hbs_want% --path "%_hbs_root%"
set "_hbs_code=%ERRORLEVEL%"
if not "%_hbs_code%"=="0" echo [setup] rustup override set failed (exit %_hbs_code%)
exit /b 0

:override_entry
rem Sets _hbs_have to the toolchain of the entry _hbs_entry/_hbs_entrytc when the entry is the
rem repository root (compared without letter case).
setlocal EnableDelayedExpansion
if not defined _hbs_entry goto :override_entry_end
:override_entry_trim
if "!_hbs_entry:~-1!"==" " set "_hbs_entry=!_hbs_entry:~0,-1!" & goto :override_entry_trim
if "!_hbs_entry:~-1!"=="\" set "_hbs_entry=!_hbs_entry:~0,-1!"
if not defined _hbs_entrytc goto :override_entry_end
:override_entry_trim_tc
if "!_hbs_entrytc:~-1!"==" " set "_hbs_entrytc=!_hbs_entrytc:~0,-1!" & goto :override_entry_trim_tc
if /i not "!_hbs_entry!"=="!_hbs_root!" goto :override_entry_end
endlocal & set "_hbs_have=%_hbs_entrytc%"
exit /b 0
:override_entry_end
endlocal
exit /b 0

:check_config
call :config_entry core.autocrlf false
call :config_entry core.longpaths true
call :config_entry core.quotepath false
call :config_entry merge.conflictstyle zdiff3
exit /b 0

:config_entry
rem %1 is the key, %2 the value it must have in the repository's local configuration.
set "_hbs_item=git %~1"
set "_hbs_text=needs git"
if not defined _hbs_git goto :say_unchecked
set "_hbs_value="
"%_hbs_git%" -C "%_hbs_root%" config --local --get %~1 > "%_hbs_tmp%\config.txt" 2>nul
for /f "usebackq delims=" %%v in ("%_hbs_tmp%\config.txt") do set "_hbs_value=%%v"
set "_hbs_text=%~2"
if "%_hbs_value%"=="%~2" goto :say_ok
if "%_hbs_pass%"=="fix" goto :fix_config
set "_hbs_text=not set"
if defined _hbs_value set "_hbs_text=%_hbs_value%"
set "_hbs_text=%_hbs_text%, wants %~2. To do: ops\setup.cmd apply (it runs: git config --local %~1 %~2)"
goto :say_missing
:fix_config
echo ^> git config --local %~1 %~2
"%_hbs_git%" -C "%_hbs_root%" config --local %~1 %~2
set "_hbs_code=%ERRORLEVEL%"
if not "%_hbs_code%"=="0" echo [setup] git config --local %~1 %~2 failed (exit %_hbs_code%)
exit /b 0

:check_hook
set "_hbs_item=hook"
set "_hbs_text=needs git"
if not defined _hbs_git goto :say_unchecked
set "_hbs_common="
"%_hbs_git%" -C "%_hbs_root%" rev-parse --path-format=absolute --git-common-dir > "%_hbs_tmp%\common.txt" 2>nul
for /f "usebackq delims=" %%c in ("%_hbs_tmp%\common.txt") do set "_hbs_common=%%c"
set "_hbs_text=git names no git common directory that exists for %_hbs_root%"
if not defined _hbs_common goto :say_missing
set "_hbs_common=%_hbs_common:/=\%"
if not exist "%_hbs_common%\" goto :say_missing
set "_hbs_hook=%_hbs_common%\hooks\pre-commit"
set "_hbs_text=%_hbs_hook% has the bytes of ops\hooks\pre-commit"
"%SystemRoot%\System32\fc.exe" /b "%_hbs_root%\ops\hooks\pre-commit" "%_hbs_hook%" >nul 2>&1
if not errorlevel 1 goto :say_ok
if "%_hbs_pass%"=="fix" goto :fix_hook
set "_hbs_text=%_hbs_hook% is missing or differs from ops\hooks\pre-commit. To do: ops\setup.cmd apply (it copies the file there, as ops\worktree.ps1 -Action Hook does)"
goto :say_missing
:fix_hook
if not exist "%_hbs_common%\hooks\" mkdir "%_hbs_common%\hooks"
setlocal EnableDelayedExpansion
echo ^> copy !_hbs_root!\ops\hooks\pre-commit -^> !_hbs_hook!
endlocal
copy /b /y "%_hbs_root%\ops\hooks\pre-commit" "%_hbs_hook%" >nul
set "_hbs_code=%ERRORLEVEL%"
if not "%_hbs_code%"=="0" echo [setup] copying the hook failed (exit %_hbs_code%)
exit /b 0

:check_deny
set "_hbs_item=cargo-deny"
set "_hbs_text=not in %%USERPROFILE%%\.cargo\bin; building does not need it, only the gate (tools\README.md names the version, in the dependencies stage)"
if not exist "%_hbs_bin%\cargo-deny.exe" goto :say_info
"%_hbs_bin%\cargo-deny.exe" --version > "%_hbs_tmp%\deny.txt" 2>nul
set "_hbs_text="
for /f "usebackq delims=" %%v in ("%_hbs_tmp%\deny.txt") do if not defined _hbs_text set "_hbs_text=%%v"
set "_hbs_text=%_hbs_text% (only the gate needs it)"
goto :say_info
