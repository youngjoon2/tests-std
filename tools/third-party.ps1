# Write the folder third-party\ of this tree anew: the external packages the product executables
# link, with the license texts their sources hold (tools\README.md, "Third-party licenses").
# People run it when Cargo.lock changes which packages the executables link or at which version
# (a contract package that changes a dependency), and the gate's layers stage fails on the list.
#
#   .\tools\third-party.ps1
#   powershell -NoProfile -ExecutionPolicy Bypass -File tools\third-party.ps1
#
# It writes the tree it lies in, whatever the current folder, and in this order:
#   1. Runs the checks of ops\env.ps1 in the tree's root folder; it stops when one fails.
#   2. cargo metadata --offline --locked (the packages, their license expressions and the
#      folders where cargo reads their sources: below vendor\, .cargo\config.toml), and the app
#      folder's executables with the packages that build them, as the gate reads them from the
#      code (Get-AppLayout).
#   3. cargo tree --offline --locked for those packages (Get-ThirdPartyCommand): what their build
#      compiles for x86_64-pc-windows-msvc, normal dependencies, the features that build turns on.
#   4. Reads each external package's license files from its folder below vendor\ (a file that is
#      a symbolic link in a git source holds there the bytes of the file it names, and the
#      folder's .cargo-checksum.json says which file that is; tools\vendor.ps1) and the borrowed
#      texts the policy declares (tools\policy\layers.json, appFolder.notices.thirdParty;
#      Get-ThirdParty). A problem stops it before it writes anything.
#   5. Makes third-party\ hold exactly README.md and texts\*.txt (Write-ThirdParty below): writes
#      each file whose bytes differ and removes every other file there. The same Cargo.lock and
#      sources give the same bytes. A link there, or a name that differs only in letter case from
#      one it writes (README.MD, Texts\, Third-Party\), stops it before it changes anything.
# It uses no network: cargo runs offline and reads the sources from vendor\. The rules are the
# gate's own: it defines their functions from their text in
# tools\gate.ps1, so the layers stage accepts what it writes. tools\test-gate.ps1 defines
# Write-ThirdParty from its text here.
#
# No option, no setting, no environment variable of its own. Exit code: 0 when third-party\ holds
# what it should (written or already so); 1 when the shell check or a step fails, with a last line
# "[third-party] REFUSED: ..." or "[third-party] FAILED: ..." that says why (third-party\ is not
# touched before every step has succeeded); 2 when it is given an argument (it takes none).
#
# Keep this file ASCII only: Windows PowerShell 5.1 reads a UTF-8 file without BOM as ANSI.

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Write-ThirdParty([string]$Root, [string]$Folder, $Files) {
    # Makes the folder $Folder of the tree $Root hold exactly $Files (repository path -> bytes,
    # each below $Folder/): writes each file whose bytes differ, removes every other file below
    # it, then the folders left empty. A link (junction or symbolic link) below it is refused
    # before anything changes, never followed. So is a file or folder whose name differs only in
    # letter case from one it writes ($Folder itself among them): Windows opens the two names as
    # one, so the file would be taken for the one it writes and then removed as a file more, or
    # the files would land under the other name, which git and the gate keep apart. Returns
    # Written and Removed.
    $ordinal = [StringComparison]::Ordinal
    $base = Join-Path $Root $Folder
    if (Test-Path -LiteralPath $base -PathType Leaf) { throw "$Folder is a file, not a folder; remove it, then run again" }
    # The names it writes, the folders below $Folder that hold them, without letter case.
    $wanted = New-Object 'Collections.Generic.Dictionary[string,string]' ([StringComparer]::OrdinalIgnoreCase)
    foreach ($path in $Files.Keys) {
        if (-not $path.StartsWith($Folder + '/', $ordinal)) { throw "$path is not below $Folder/" }
        if ($wanted.ContainsKey($path)) { throw "$($wanted[$path]) and $path differ only in letter case, which Windows takes for one file" }
        $wanted[$path] = $path
        for ($at = $path.IndexOf('/', $Folder.Length + 1); $at -ge 0; $at = $path.IndexOf('/', $at + 1)) {
            $parent = $path.Substring(0, $at)
            if (-not $wanted.ContainsKey($parent)) { $wanted[$parent] = $parent }
        }
    }
    $existing = New-Object 'Collections.Generic.List[string]'
    $folders = New-Object 'Collections.Generic.List[string]'
    $clashes = New-Object 'Collections.Generic.List[string]'
    if (Test-Path -LiteralPath $base) {
        foreach ($held in (New-Object IO.DirectoryInfo $Root).GetDirectories()) {
            if ([string]::Equals($held.Name, $Folder, [StringComparison]::OrdinalIgnoreCase) -and -not [string]::Equals($held.Name, $Folder, $ordinal)) {
                $clashes.Add("$($held.Name)\ differs only in letter case from $Folder\, the folder it writes")
            }
        }
        $pending = New-Object 'Collections.Generic.Stack[IO.DirectoryInfo]'
        $pending.Push((New-Object IO.DirectoryInfo $base))
        while ($pending.Count -gt 0) {
            $dir = $pending.Pop()
            if (($dir.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { throw "$($dir.FullName.Substring($Root.Length + 1)) is a link; the folder $Folder\ holds no link" }
            if ($dir.FullName.Length -gt $base.Length) { $folders.Add($dir.FullName) }
            foreach ($entry in $dir.GetFileSystemInfos()) {
                $relative = $entry.FullName.Substring($Root.Length + 1).Replace('\', '/')
                if ($wanted.ContainsKey($relative) -and -not [string]::Equals($wanted[$relative], $relative, $ordinal)) {
                    $clashes.Add("$relative differs only in letter case from $($wanted[$relative]), a name it writes")
                }
                if ($entry -is [IO.DirectoryInfo]) { $pending.Push($entry); continue }
                if (($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) { throw "$($entry.FullName.Substring($Root.Length + 1)) is a link; the folder $Folder\ holds no link" }
                $existing.Add($relative)
            }
        }
    }
    if ($clashes.Count -gt 0) {
        $what = 'it'
        if ($clashes.Count -gt 1) { $what = 'them' }
        throw "$($clashes -join '; ') (Windows opens the two names as one): rename or remove $what, then run again"
    }
    $written = 0
    foreach ($path in $Files.Keys) {
        $target = Join-Path $Root $path.Replace('/', '\')
        $bytes = [byte[]]$Files[$path]
        if ([IO.File]::Exists($target) -and [Convert]::ToBase64String([IO.File]::ReadAllBytes($target)) -ceq [Convert]::ToBase64String($bytes)) { continue }
        [void][IO.Directory]::CreateDirectory((Split-Path -Parent $target))
        [IO.File]::WriteAllBytes($target, $bytes)
        $written++
    }
    $removed = 0
    foreach ($path in $existing) {
        if ($Files.ContainsKey($path)) { continue }
        $file = New-Object IO.FileInfo (Join-Path $Root $path.Replace('/', '\'))
        if (($file.Attributes -band [IO.FileAttributes]::ReadOnly) -ne 0) { $file.Attributes = $file.Attributes -bxor [IO.FileAttributes]::ReadOnly }
        $file.Delete()
        $removed++
    }
    # The folders left empty, deepest first.
    $sorted = $folders.ToArray()
    [Array]::Sort($sorted, [StringComparer]::Ordinal)
    [Array]::Reverse($sorted)
    foreach ($dir in $sorted) {
        if ([IO.Directory]::Exists($dir) -and @([IO.Directory]::GetFileSystemEntries($dir)).Count -eq 0) { [IO.Directory]::Delete($dir) }
    }
    return [pscustomobject]@{ Written = $written; Removed = $removed }
}

if ($args.Count -gt 0) {
    Write-Host '[third-party] REFUSED: tools\third-party.ps1 takes no argument.'
    exit 2
}

$root = Split-Path -Parent $PSScriptRoot
$code = 1
$previousEncoding = [Console]::OutputEncoding
Push-Location -LiteralPath $root
try {
    try {
        & (Join-Path $root 'ops\env.ps1')
    } catch {
        throw "[third-party] REFUSED: $($_.Exception.Message); nothing was read."
    }
    # cargo's JSON and git's -z paths are UTF-8.
    [Console]::OutputEncoding = New-Object Text.UTF8Encoding($false)
    . (Join-Path $PSScriptRoot 'lib\tokens.ps1')

    # The gate's rules, from their one text in tools\gate.ps1.
    $gateTokens = $null
    $gateErrors = $null
    $gateAst = [Management.Automation.Language.Parser]::ParseFile((Join-Path $PSScriptRoot 'gate.ps1'), [ref]$gateTokens, [ref]$gateErrors)
    if (@($gateErrors).Count -gt 0) { throw "tools\gate.ps1 does not parse: $(@($gateErrors)[0].Message)" }
    foreach ($gateFunction in @('Find-SourceName', 'Get-AppLayout', 'Resolve-RepoPath', 'Read-ThirdPartySpec', 'Get-ThirdPartyRoots', 'Get-ThirdPartyCommand',
            'Read-LinkedPackages', 'Get-ThirdPartySource', 'Format-VendorJsonString', 'Format-VendorChecksum', 'Read-VendorChecksum', 'Get-LicenseFiles',
            'Get-LicenseIds', 'Get-ThirdParty', 'Format-ThirdPartyIndex')) {
        $definitions = @($gateAst.FindAll({ param($node) $node -is [Management.Automation.Language.FunctionDefinitionAst] -and $node.Name -ceq $gateFunction }, $true))
        if ($definitions.Count -ne 1) { throw "tools\gate.ps1 defines $gateFunction $($definitions.Count) time(s); this script uses its one definition" }
        . ([scriptblock]::Create($definitions[0].Extent.Text))
    }

    $lockDir = Get-HbsTokenDir $root
    $metadataText = @(Invoke-HbsCargo -Arguments @('metadata', '--format-version', '1', '--all-features', '--locked', '--offline') -LockDir $lockDir -Worktree $root -Capture) -join "`n"
    $metadata = $metadataText | ConvertFrom-Json
    $memberIds = [string[]]@($metadata.workspace_members)
    $members = @($metadata.packages | Where-Object { [Array]::IndexOf($memberIds, [string]$_.id) -ge 0 })

    # The tree's files, for the layout's sweep of executable names (as the gate lists them).
    $previous = $ErrorActionPreference
    try {
        $ErrorActionPreference = 'Continue'
        $listed = @(& git -C $root ls-files -z --cached --others --exclude-standard)
        $listedCode = $LASTEXITCODE
    } finally { $ErrorActionPreference = $previous }
    if ($listedCode -ne 0) { throw "git ls-files failed (exit $listedCode)" }
    $files = @(($listed -join "`n").Split([char]0) | Where-Object { $_.Length -gt 0 -and (Test-Path -LiteralPath (Join-Path $root $_) -PathType Leaf) })
    $layout = Get-AppLayout $root $members $files
    if (@($layout.Problems).Count -gt 0) {
        foreach ($problem in $layout.Problems) { Write-Host "[third-party]   $problem" }
        throw "[third-party] FAILED: the app folder's layout has $(@($layout.Problems).Count) problem(s), listed above (the gate's layers stage reports them too); third-party\ was not changed."
    }

    $policy = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'policy\layers.json')) | ConvertFrom-Json
    $spec = $null
    if ($policy.PSObject.Properties['appFolder'] -and $policy.appFolder.PSObject.Properties['notices'] -and $policy.appFolder.notices.PSObject.Properties['thirdParty']) { $spec = $policy.appFolder.notices.thirdParty }
    $problems = New-Object 'Collections.Generic.List[string]'
    $third = Read-ThirdPartySpec $spec $problems
    $expected = $null
    if ($null -ne $third) {
        $roots = @(Get-ThirdPartyRoots $layout)
        $treeLines = @(Invoke-HbsCargo -Arguments (Get-ThirdPartyCommand $roots) -LockDir $lockDir -Worktree $root -Capture)
        $linked = @(Read-LinkedPackages $treeLines @($metadata.packages) $memberIds $problems)
        $expected = Get-ThirdParty $third $linked $roots $problems
    }
    if ($problems.Count -gt 0) {
        foreach ($problem in $problems) { Write-Host "[third-party]   $problem" }
        throw "[third-party] FAILED: $($problems.Count) problem(s), listed above; third-party\ was not changed."
    }

    try {
        $result = Write-ThirdParty $root $third.Folder $expected.Files
    } catch {
        throw "[third-party] FAILED: writing $($third.Folder)\ failed: $($_.Exception.Message)"
    }
    $from = @(foreach ($source in $expected.Sources.Keys) { "$($expected.Sources[$source]) from $source" }) -join ', '
    Write-Host "[third-party] $($third.Folder)\ lists $(@($expected.Rows).Count) package(s) ($from) with $($expected.Texts) license text(s); $($expected.Borrowed) package(s) carry borrowed texts"
    Write-Host "[third-party] OK: $($result.Written) file(s) written, $($result.Removed) removed; the other files were already so"
    $code = 0
} catch {
    $message = $_.Exception.Message
    if (-not $message.StartsWith('[third-party] ', [StringComparison]::Ordinal)) {
        $message = "[third-party] FAILED: $message"
    }
    Write-Host $message
} finally {
    Pop-Location
    [Console]::OutputEncoding = $previousEncoding
}
exit $code
