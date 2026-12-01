# Build the product executables in release and lay out the app folder target\app\ of this tree,
# the way the programs find one another. There is no installer (docs\architecture\runtime.md 6.2, 6.3).
#
#   .\ops\build-app.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File ops\build-app.ps1
#
# Then start target\app\hbstudio.exe. ops\build-app.cmd does the same from cmd.exe.
#
# It builds the tree it lies in, whatever the current folder, and in this order:
#   1. Runs the checks of ops\env.ps1 in the tree's root folder; it stops when one fails.
#   2. tools\cargo.ps1 build --release --locked, with -p and --bin for each executable below, under
#      the rules of tools\cargo.ps1 for the tree: in the multi-worktree arrangement a shared slot,
#      two jobs and the 30 GB disk check; in any other tree (a clone, or a source bundle without
#      .git, which needs no git at all) cargo as given.
#   3. Checks that the build left each executable in target\release\, and that the tree has each
#      folder and each notice below and the folder third-party\.
#   4. Removes target\app\ when it is there (that folder only) and lays it out anew:
#        hbstudio.exe            the app
#        hbs.exe                 beside hbstudio.exe (hbs_files::engine_path)
#        hbs-sim.exe             beside hbs.exe (hbs_cli Install::sim_host)
#        hbs-driver-std.exe      beside hbs.exe (Install::driver_std)
#        hbs_knowledge_mcp.exe   beside hbs.exe (hbstudio AppInputs::conversation_places)
#        hbs_control_mcp.exe     beside hbs.exe (the same)
#        packs\                  a copy of packs\ of this tree (hbs_files::PRODUCT_PACKS)
#        templates\              a copy of templates\ of this tree (the place Install::templates
#                                forms; the manual says the driver template packs are there)
#        notices\                the licenses of the repository and the notices of the
#                                third-party code, values and files the executables carry, each
#                                at its path in the tree, and a copy of third-party\: the license
#                                texts of the packages the executables link (policy
#                                appFolder.notices; no program reads them, they are for the
#                                people the folder goes to)
# Not laid out: the test executables (hbs-sim-faults.exe, hbs-adapter-rig.exe, hbs-peer.exe), and
# the debugger drivers hbs-driver-gdb.exe and hbs-driver-t32.exe: they run only as a file listed by
# a debugger pack, from that pack's folder, never from beside hbs.exe.
# The gate (layers stage, policy appFolder) checks that this layout is the one the code forms,
# that the notices are those of the policy, that third-party\ holds what tools\third-party.ps1
# writes and that ops\build-app.cmd names the same; tools\test-gate.ps1 runs both and checks
# that they lay out the same files.
#
# No option, no setting, no environment variable of its own; no other output folder.
# Exit code: 0 when target\app\ is laid out; 1 when the shell check, the build or the layout fails,
# with a last line "[build-app] REFUSED: ..." or "[build-app] FAILED: ..." that says why (target\app\
# is not touched before the build has succeeded); 2 when it is given an argument (it takes none,
# an empty one ("") among them).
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

if ($args.Count -gt 0) {
    Write-Host '[build-app] REFUSED: ops\build-app.ps1 takes no argument.'
    exit 2
}

$root = Split-Path -Parent $PSScriptRoot
$release = Join-Path $root 'target\release'
$app = Join-Path $root 'target\app'
$code = 1
Push-Location -LiteralPath $root
try {
    try {
        & (Join-Path $root 'ops\env.ps1')
    } catch {
        throw "[build-app] REFUSED: $($_.Exception.Message); nothing was built."
    }

    $arguments = @('build', '--release', '--locked')
    foreach ($executable in $executables) { $arguments += @('-p', $executable.Package) }
    foreach ($executable in $executables) { $arguments += @('--bin', $executable.Bin) }
    & (Join-Path $root 'tools\cargo.ps1') @arguments
    $built = $LASTEXITCODE
    if ($built -ne 0) {
        throw "[build-app] FAILED: the build failed (tools\cargo.ps1 exit $built); target\app\ was not changed."
    }
    foreach ($executable in $executables) {
        $file = Join-Path $release ($executable.Bin + '.exe')
        if (-not (Test-Path -LiteralPath $file -PathType Leaf)) {
            throw "[build-app] FAILED: the build left no target\release\$($executable.Bin).exe; target\app\ was not changed."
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
            [IO.File]::Copy((Join-Path $release $name), (Join-Path $app $name))
        } catch {
            throw "[build-app] FAILED: copying target\release\$name into target\app\ failed: $(Get-Reason $_); target\app\ is incomplete."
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
    Write-Host '[build-app] OK: target\app\ is laid out; start target\app\hbstudio.exe'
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
