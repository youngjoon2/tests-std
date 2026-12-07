# Build the product executables and lay out the app folder target\app\ of this tree, the way the
# programs find one another. There is no installer (docs\architecture\runtime.md 6.2, 6.3).
#
#   .\ops\build-app.ps1          a release build (cargo's release profile, target\release\)
#   .\ops\build-app.ps1 dev      a dev build (cargo's dev profile, target\debug\), for quick checks
#   powershell -NoProfile -ExecutionPolicy Bypass -File ops\build-app.ps1 [dev]
#
# Then start target\app\hbstudio.exe. ops\build-app.cmd does the same from cmd.exe, with the same
# argument. ops\package-app.ps1 and ops\package-app.cmd pack a release build into a ZIP.
#
# It builds the tree it lies in, whatever the current folder, and in this order:
#   1. Runs the checks of ops\env.ps1 in the tree's root folder; it stops when one fails.
#   2. tools\cargo.ps1 build --release --locked (dev: build --locked), with -p and --bin for each
#      executable, each debugger driver and each pack program below, under the rules of
#      tools\cargo.ps1 for the tree:
#      in the multi-worktree arrangement a shared slot, four jobs and the 30 GB disk check; in any
#      other tree (a clone, or a source bundle without .git, which needs no git at all) cargo as
#      given.
#   3. Checks that the build left each executable, each debugger driver and each pack program in
#      target\release\ (dev: target\debug\), and that the tree has each folder and each notice
#      below, the folder third-party\, the pack.toml of each debugger pack template, the
#      pack.toml of each product pack with a program and the manual docs\manual\README.md.
#   4. Removes target\app\ when it is there (that folder only) and lays it out anew:
#        hbstudio.exe            the app
#        hbs.exe                 beside hbstudio.exe (hbs_files::engine_path)
#        hbs-sim.exe             beside hbs.exe (hbs_cli Install::sim_host)
#        hbs-driver-std.exe      beside hbs.exe (Install::driver_std)
#        hbs_knowledge_mcp.exe   beside hbs.exe (hbstudio AppInputs::conversation_places)
#        hbs_control_mcp.exe     beside hbs.exe (the same)
#        packs\                  a copy of packs\ of this tree (hbs_files::PRODUCT_PACKS), and
#                                in the folder of each product pack with a program the program
#                                that pack lists: packs\calc\bin\hbs-cmd-calc.exe, the program
#                                of the calc commands (hbs_files::PRODUCT_PROGRAM_PACKS; the
#                                build makes its bytes, so the product check reads the pack's
#                                other files, and the pack digest holds the program's bytes)
#        templates\              a copy of templates\ of this tree (the place Install::templates
#                                forms; the manual says the driver template packs are there),
#                                and in the folder of each debugger pack template the debugger
#                                driver that template lists: templates\rsp_debugger\
#                                hbs-driver-gdb.exe and templates\t32_debugger\hbs-driver-t32.exe.
#                                A debugger driver runs only as a file its pack lists, from that
#                                pack's folder, never from beside hbs.exe; so the template folder
#                                is a whole debugger pack that a person copies into a project's
#                                pack place, completes for the target and allows (the manual,
#                                "Debugger packs").
#        manual\                 a copy of docs\manual\ of this tree: the manual README.md and the
#                                pictures it shows (images\); the app opens manual\README.md
#                                beside the engine (Help: Manual, hbstudio MANUAL_IN_APP_FOLDER;
#                                policy appFolder.manual)
#        notices\               the licenses of the repository and the notices of the
#                                third-party code, values and files the executables carry, each
#                                at its path in the tree, and a copy of third-party\: the license
#                                texts of the packages the executables link (policy
#                                appFolder.notices; no program reads them, they are for the
#                                people the folder goes to)
#        DEV-BUILD.txt           only in a dev build: says so, and that the folder is not for
#                                distribution
# Not laid out: the test executables (hbs-sim-faults.exe, hbs-adapter-rig.exe, hbs-peer.exe).
# The gate (layers stage, policy appFolder) checks that this layout is the one the code forms,
# that the notices are those of the policy, that third-party\ holds what tools\third-party.ps1
# writes, that the manual's folder holds every picture it shows and that ops\build-app.cmd names
# the same, the pack programs and the manual among them;
# tools\test-gate.ps1 runs both and checks that they lay out the same files, the debugger drivers
# in their templates' folders and the pack programs in their packs' folders among them.
#
# No setting and no environment variable of its own; no other output folder.
# Exit code: 0 when target\app\ is laid out; 1 when the shell check, the build or the layout fails,
# with a last line "[build-app] REFUSED: ..." or "[build-app] FAILED: ..." that says why (target\app\
# is not touched before the build has succeeded); 2 when it is given another argument than dev, an
# empty one ("") among them, or more than one.
#
# Keep this file ASCII only: Windows PowerShell 5.1 reads a UTF-8 file without BOM as ANSI.

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

# The executables: the package and the bin target that builds each one (<bin>.exe).
$executables = @(
    [pscustomobject]@{ Package = 'hbstudio'; Bin = 'hbstudio' }
    [pscustomobject]@{ Package = 'hbs_cli'; Bin = 'hbs' }
    [pscustomobject]@{ Package = 'hbs_simhost'; Bin = 'hbs-sim' }
    [pscustomobject]@{ Package = 'hbs_driver_std'; Bin = 'hbs-driver-std' }
    [pscustomobject]@{ Package = 'hbs_knowledge_mcp'; Bin = 'hbs_knowledge_mcp' }
    [pscustomobject]@{ Package = 'hbs_control_mcp'; Bin = 'hbs_control_mcp' }
)
# The folders copied from the tree's root.
$folders = @('packs', 'templates')
# The debugger drivers: the package and the bin target that builds each one, and the debugger
# pack template below templates\ whose pack.toml lists and runs <bin>.exe; each is copied into
# that template's folder of the app folder (tools\test-gate.ps1 checks that the template lists it).
$debuggerDrivers = @(
    [pscustomobject]@{ Package = 'hbs_driver_gdb'; Bin = 'hbs-driver-gdb'; Template = 'rsp_debugger' }
    [pscustomobject]@{ Package = 'hbs_driver_t32'; Bin = 'hbs-driver-t32'; Template = 't32_debugger' }
)
# The pack programs: the package and the bin target that builds each one, and the product pack
# below packs\ that lists it as bin/<bin>.exe (hbs_files::PRODUCT_PROGRAM_PACKS); each is copied
# into packs\<pack>\bin\ of the app folder (the gate compares this list with that table).
$packPrograms = @(
    [pscustomobject]@{ Package = 'hbs_cmd_calc'; Bin = 'hbs-cmd-calc'; Pack = 'calc' }
)
# The notices: files of the tree, each copied to its path below target\app\<noticeFolder>\ (the
# policy entry appFolder.notices of tools\policy\layers.json names them; the gate compares).
$noticeFolder = 'notices'
$notices = @(
    'LICENSE-MIT'
    'LICENSE-APACHE'
    'crates/hbs_ui/NOTICE.md'
    'crates/hbs_ui/assets/LICENSE-ONE-MIT'
    'crates/hbs_ui/assets/LICENSE-GPUI-APACHE'
    'crates/hbs_ui/assets/fonts/OFL-IBM.txt'
    'crates/hbs_ui/assets/fonts/OFL-D2Coding.txt'
    'crates/hbs_ui/assets/lucide/LICENSE'
    'crates/hbs_shell/NOTICE.md'
    'crates/hbs_shell/LICENSE-GPUI-APACHE'
)
# The license texts of the third-party packages the executables link: the tree's folder of that
# name, copied whole to target\app\<noticeFolder>\<thirdParty>\ (policy
# appFolder.notices.thirdParty; tools\third-party.ps1 writes the folder, the gate checks it).
$thirdParty = 'third-party'
# The manual: the tree's folder that holds it (paths with '/'), copied whole to
# target\app\<manualFolder>\, where the app opens <manualFolder>\<manualFile> beside the engine
# (hbstudio MANUAL_IN_APP_FOLDER; the policy entry appFolder.manual names the tree's folder; the
# gate compares).
$manualFrom = 'docs/manual'
$manualFolder = 'manual'
$manualFile = 'README.md'
# The file a dev build's app folder holds, and its lines (ops\build-app.cmd writes the same bytes).
$devMarker = 'DEV-BUILD.txt'
$devLines = @(
    'dev build: this app folder was laid out from the dev profile of cargo, target\debug\'
    'for checks on this PC only, not for distribution'
    'ops\package-app.ps1 and ops\package-app.cmd pack a release build'
)

function Get-Reason($Record) {
    # The message of what a .NET call threw, without PowerShell's wrapper around it.
    $exception = $Record.Exception
    while ($exception -is [Management.Automation.MethodInvocationException] -and $null -ne $exception.InnerException) {
        $exception = $exception.InnerException
    }
    return $exception.Message
}

function Remove-Tree([IO.DirectoryInfo]$Folder) {
    # Removes $Folder and everything in it. A link (junction or symbolic link) is removed as a link
    # and never followed, so nothing outside $Folder is touched. ([IO.Directory]::Delete with
    # recursion fails on a junction inside the folder, and Remove-Item may follow one.)
    $link = [IO.FileAttributes]::ReparsePoint
    $readOnly = [IO.FileAttributes]::ReadOnly
    if (($Folder.Attributes -band $link) -eq 0) {
        foreach ($entry in $Folder.GetFileSystemInfos()) {
            if ($entry -is [IO.DirectoryInfo]) {
                Remove-Tree $entry
                continue
            }
            # A copied file keeps a read-only attribute; a file link keeps its target's.
            if (($entry.Attributes -band $link) -eq 0 -and ($entry.Attributes -band $readOnly) -ne 0) {
                $entry.Attributes = $entry.Attributes -bxor $readOnly
            }
            $entry.Delete()
        }
    }
    $Folder.Delete()
}

function Copy-Folder([string]$From, [string]$To) {
    # Copies the folder $From with every folder and file in it to $To, which it creates.
    [void][IO.Directory]::CreateDirectory($To)
    foreach ($dir in [IO.Directory]::GetDirectories($From, '*', [IO.SearchOption]::AllDirectories)) {
        [void][IO.Directory]::CreateDirectory($To + $dir.Substring($From.Length))
    }
    foreach ($file in [IO.Directory]::GetFiles($From, '*', [IO.SearchOption]::AllDirectories)) {
        [IO.File]::Copy($file, $To + $file.Substring($From.Length))
    }
}

# No argument: a release build. The one argument dev (exactly, in lower case): a dev build.
if ($args.Count -gt 1 -or ($args.Count -eq 1 -and -not [string]::Equals([string]$args[0], 'dev', [StringComparison]::Ordinal))) {
    Write-Host '[build-app] REFUSED: ops\build-app.ps1 takes no argument (a release build) or the one argument dev (a dev build).'
    exit 2
}
$dev = $args.Count -eq 1

$root = Split-Path -Parent $PSScriptRoot
$built = 'release'
if ($dev) { $built = 'debug' }
$output = Join-Path $root "target\$built"
$app = Join-Path $root 'target\app'
$code = 1
Push-Location -LiteralPath $root
try {
    try {
        & (Join-Path $root 'ops\env.ps1')
    } catch {
        throw "[build-app] REFUSED: $($_.Exception.Message); nothing was built."
    }

    $arguments = @('build')
    if (-not $dev) { $arguments += '--release' }
    $arguments += '--locked'
    foreach ($executable in @($executables) + @($debuggerDrivers) + @($packPrograms)) { $arguments += @('-p', $executable.Package) }
    foreach ($executable in @($executables) + @($debuggerDrivers) + @($packPrograms)) { $arguments += @('--bin', $executable.Bin) }
    & (Join-Path $root 'tools\cargo.ps1') @arguments
    $status = $LASTEXITCODE
    if ($status -ne 0) {
        throw "[build-app] FAILED: the build failed (tools\cargo.ps1 exit $status); target\app\ was not changed."
    }
    foreach ($executable in @($executables) + @($debuggerDrivers) + @($packPrograms)) {
        $file = Join-Path $output ($executable.Bin + '.exe')
        if (-not (Test-Path -LiteralPath $file -PathType Leaf)) {
            throw "[build-app] FAILED: the build left no target\$built\$($executable.Bin).exe; target\app\ was not changed."
        }
    }
    foreach ($folder in $folders) {
        if (-not (Test-Path -LiteralPath (Join-Path $root $folder) -PathType Container)) {
            throw "[build-app] FAILED: this tree has no folder $folder\; target\app\ was not changed."
        }
    }
    foreach ($notice in $notices) {
        $relative = $notice.Replace('/', '\')
        if (-not (Test-Path -LiteralPath (Join-Path $root $relative) -PathType Leaf)) {
            throw "[build-app] FAILED: this tree has no file $relative; target\app\ was not changed."
        }
    }
    if (-not (Test-Path -LiteralPath (Join-Path $root $thirdParty) -PathType Container)) {
        throw "[build-app] FAILED: this tree has no folder $thirdParty\; target\app\ was not changed."
    }
    foreach ($driver in $debuggerDrivers) {
        $relative = "templates\$($driver.Template)\pack.toml"
        if (-not (Test-Path -LiteralPath (Join-Path $root $relative) -PathType Leaf)) {
            throw "[build-app] FAILED: this tree has no file $relative; target\app\ was not changed."
        }
    }
    foreach ($program in $packPrograms) {
        $relative = "packs\$($program.Pack)\pack.toml"
        if (-not (Test-Path -LiteralPath (Join-Path $root $relative) -PathType Leaf)) {
            throw "[build-app] FAILED: this tree has no file $relative; target\app\ was not changed."
        }
    }
    $manualSource = $manualFrom.Replace('/', '\')
    $relative = "$manualSource\$manualFile"
    if (-not (Test-Path -LiteralPath (Join-Path $root $relative) -PathType Leaf)) {
        throw "[build-app] FAILED: this tree has no file $relative; target\app\ was not changed."
    }

    if (Test-Path -LiteralPath $app -PathType Leaf) {
        throw '[build-app] FAILED: target\app is a file, not a folder; remove it, then run again.'
    }
    if (Test-Path -LiteralPath $app) {
        try {
            Remove-Tree (New-Object IO.DirectoryInfo $app)
        } catch {
            throw "[build-app] FAILED: could not remove the old target\app\ (is a program in it still running?): $(Get-Reason $_); target\app\ is incomplete."
        }
    }
    [void][IO.Directory]::CreateDirectory($app)

    foreach ($executable in $executables) {
        $name = $executable.Bin + '.exe'
        try {
            [IO.File]::Copy((Join-Path $output $name), (Join-Path $app $name))
        } catch {
            throw "[build-app] FAILED: copying target\$built\$name into target\app\ failed: $(Get-Reason $_); target\app\ is incomplete."
        }
        Write-Host "[build-app] target\app\$name"
    }
    foreach ($folder in $folders) {
        try {
            Copy-Folder (Join-Path $root $folder) (Join-Path $app $folder)
        } catch {
            throw "[build-app] FAILED: copying $folder\ into target\app\ failed: $(Get-Reason $_); target\app\ is incomplete."
        }
        Write-Host "[build-app] target\app\$folder\ (a copy of $folder\)"
    }
    foreach ($driver in $debuggerDrivers) {
        $name = $driver.Bin + '.exe'
        $to = "templates\$($driver.Template)\$name"
        try {
            [IO.File]::Copy((Join-Path $output $name), (Join-Path $app $to))
        } catch {
            throw "[build-app] FAILED: copying target\$built\$name into target\app\$to failed: $(Get-Reason $_); target\app\ is incomplete."
        }
        Write-Host "[build-app] target\app\$to (the driver of the debugger pack template $($driver.Template))"
    }
    foreach ($program in $packPrograms) {
        $name = $program.Bin + '.exe'
        $to = "packs\$($program.Pack)\bin\$name"
        try {
            [void][IO.Directory]::CreateDirectory((Join-Path $app "packs\$($program.Pack)\bin"))
            [IO.File]::Copy((Join-Path $output $name), (Join-Path $app $to))
        } catch {
            throw "[build-app] FAILED: copying target\$built\$name into target\app\$to failed: $(Get-Reason $_); target\app\ is incomplete."
        }
        Write-Host "[build-app] target\app\$to (the program of the product pack $($program.Pack))"
    }
    try {
        Copy-Folder (Join-Path $root $manualSource) (Join-Path $app $manualFolder)
    } catch {
        throw "[build-app] FAILED: copying $manualSource\ into target\app\ failed: $(Get-Reason $_); target\app\ is incomplete."
    }
    Write-Host "[build-app] target\app\$manualFolder\ (a copy of $manualSource\: the manual $manualFile and its pictures)"
    foreach ($notice in $notices) {
        $relative = $notice.Replace('/', '\')
        $to = Join-Path $app (Join-Path $noticeFolder $relative)
        try {
            [void][IO.Directory]::CreateDirectory((Split-Path -Parent $to))
            [IO.File]::Copy((Join-Path $root $relative), $to)
        } catch {
            throw "[build-app] FAILED: copying $relative into target\app\ failed: $(Get-Reason $_); target\app\ is incomplete."
        }
    }
    try {
        Copy-Folder (Join-Path $root $thirdParty) (Join-Path $app (Join-Path $noticeFolder $thirdParty))
    } catch {
        throw "[build-app] FAILED: copying $thirdParty\ into target\app\ failed: $(Get-Reason $_); target\app\ is incomplete."
    }
    Write-Host "[build-app] target\app\$noticeFolder\ (the licenses and notices, each at its path in the tree, and a copy of $thirdParty\)"
    if ($dev) {
        try {
            [IO.File]::WriteAllText((Join-Path $app $devMarker), (($devLines | ForEach-Object { $_ + "`r`n" }) -join ''), [Text.Encoding]::ASCII)
        } catch {
            throw "[build-app] FAILED: writing target\app\$devMarker failed: $(Get-Reason $_); target\app\ is incomplete."
        }
        Write-Host "[build-app] target\app\$devMarker (a dev build, not for distribution)"
        Write-Host '[build-app] OK: target\app\ is laid out from a dev build (not for distribution); start target\app\hbstudio.exe'
    } else {
        Write-Host '[build-app] OK: target\app\ is laid out; start target\app\hbstudio.exe'
    }
    $code = 0
} catch {
    $message = $_.Exception.Message
    if (-not $message.StartsWith('[build-app] ', [StringComparison]::Ordinal)) {
        $message = "[build-app] FAILED: $message"
    }
    Write-Host $message
} finally {
    Pop-Location
}
exit $code
